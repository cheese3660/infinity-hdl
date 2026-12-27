use crate::{
    ast::{AstNode, Doc, expression::ParsedExpression, types::ParsedType},
    data::file::Coordinate,
    utilities::TreeBuilderExtensions,
};
use derive_where::derive_where;
use ihdl_macros::CloneIn;
use pretty::{Arena, DocAllocator, docs};
use ptree::TreeBuilder;

pub const CAST_PRECEDENCE: u16 = 88;

#[derive(Debug, Clone, Copy, CloneIn)]
#[derive_where(PartialEq, Eq, Hash)]
pub struct ParsedCast<'a> {
    #[derive_where(skip(EqHashOrd))]
    pub location: Coordinate,
    pub value: ParsedExpression<'a>,
    pub to: ParsedType<'a>
}

impl AstNode for ParsedCast<'_> {
    type Context = lasso::Rodeo;

    fn location(self) -> Coordinate {
        self.location
    }

    fn to_doc<'a>(self, alloc: &'a Arena<'a>, context: &Self::Context) -> Doc<'a> {
        docs![
            alloc,
            self.value.to_doc_with_prec(alloc, CAST_PRECEDENCE, context),
            alloc.line(),
            "as ",
            self.to.to_doc(alloc, context)
        ]
        .group()
        .align()
    }

    fn build_node(self, builder: &mut TreeBuilder, context: &Self::Context) {
        builder.begin("Cast");
        self.value.build_node(builder, context);
        self.to.build_node(builder, context);
        builder.end_child();
    }
}

#[macro_export]
macro_rules! cast {
    ($value:pat, $to:pat) => {
        $crate::ast::expression::ParsedExpression::Cast(&$crate::ast::cast::ParsedCast {
            value: $value,
            to: $to,
            ..
        })
    }
}
pub use cast;
