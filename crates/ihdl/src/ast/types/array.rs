use crate::{
    ast::{AstNode, Doc, expression::ParsedExpression, types::ParsedType},
    clone_in::CloneIn,
    data::file::Coordinate,
    utilities::TreeBuilderExtensions,
};
use derive_where::derive_where;
use pretty::{Arena, DocAllocator, docs};
use ptree::TreeBuilder;

#[derive(Debug, Clone, Copy, CloneIn)]
#[derive_where(PartialEq, Eq, Hash)]
pub struct ParsedArrayType<'a> {
    #[derive_where(skip(EqHashOrd))]
    pub location: Coordinate,
    pub base: ParsedType<'a>,
    pub length: ParsedExpression<'a>
}

impl AstNode for ParsedArrayType<'_> {
    type Context = lasso::Rodeo;

    fn location(self) -> Coordinate {
        self.location
    }

    fn to_doc<'a>(self, alloc: &'a Arena<'a>, context: &Self::Context) -> Doc<'a> {
        docs![
            alloc,
            "[",
            docs![
                alloc,
                alloc.line_(),
                self.base.to_doc(alloc, context),
                ";",
                alloc.line(),
                self.length.to_doc(alloc, context),
                alloc.line_()
            ]
            .nest(4),
            "]"
        ]
        .group()
    }

    fn build_node(self, builder: &mut TreeBuilder, context: &Self::Context) {
        builder.begin("Array");
        self.base.build_node(builder, context);
        self.length.build_node(builder, context);
        builder.end_child();
    }
}

#[macro_export]
macro_rules! array_type {
    ($base:pat, $length:pat) => {
        $crate::ast::types::ParsedType::Array(&$crate::ast::types::array::ParsedArrayType {
            base: $base,
            length: $length,
            ..
        })
    }
}
pub use array_type;
