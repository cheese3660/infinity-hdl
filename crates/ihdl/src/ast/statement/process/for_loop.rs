use crate::{
    ast::{
        AstNode,
        Doc,
        expression::ParsedExpression,
        leaf::ident::Ident,
        statement::process::block::ParsedBlock,
    },
    data::file::Coordinate,
    utilities::TreeBuilderExtensions,
};
use derive_where::derive_where;
use ihdl_macros::CloneIn;
use pretty::{Arena, DocAllocator, docs};
use ptree::TreeBuilder;

#[derive(Debug, Clone, Copy, CloneIn)]
#[derive_where(PartialEq, Eq, Hash)]
pub struct ParsedForLoop<'a> {
    #[derive_where(skip)]
    pub location: Coordinate,
    pub variable: Ident,
    pub range: ParsedExpression<'a>,
    pub body: ParsedBlock<'a>
}

impl AstNode for ParsedForLoop<'_> {
    type Context = lasso::Rodeo;

    fn location(self) -> Coordinate {
        self.location
    }

    fn to_doc<'a>(self, alloc: &'a Arena<'a>, context: &Self::Context) -> Doc<'a> {
        docs![
            alloc,
            "for ",
            self.variable.to_doc(alloc, context),
            " in ",
            self.range.to_doc(alloc, context),
            alloc.hardline(),
            self.body.to_doc(alloc, context)
        ]
    }

    fn build_node(self, builder: &mut TreeBuilder, context: &Self::Context) {
        builder.begin("ForLoop");
        self.variable.build_node(builder, context);
        self.range.build_node(builder, context);
        builder.begin("Body");
        self.body.build_node(builder, context);
        builder.end_child();
        builder.end_child();
    }
}

#[macro_export]
macro_rules! for_loop {
    ($variable:pat, $range:pat, $body:pat) => {
        $crate::ast::statement::process::for_loop::ParsedForLoop {
            variable: $variable,
            range: $range,
            body: $body,
            ..
        }
    }
}
pub use for_loop;
