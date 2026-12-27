use crate::{
    ast::{AstNode, Doc, expression::ParsedExpression, types::base::BaseParsedTy},
    clone_in::CloneIn,
    data::file::Coordinate,
    utilities::TreeBuilderExtensions,
};
use derive_where::derive_where;
use pretty::{Arena, docs};
use ptree::TreeBuilder;

#[derive(Debug, Clone, Copy, CloneIn)]
#[derive_where(PartialEq, Eq, Hash)]
pub struct ParsedVectorType<'a> {
    #[derive_where(skip(EqHashOrd))]
    pub location: Coordinate,
    pub base: BaseParsedTy,
    pub bounds: ParsedExpression<'a>
}

impl AstNode for ParsedVectorType<'_> {
    type Context = lasso::Rodeo;

    fn location(self) -> Coordinate {
        self.location
    }

    fn to_doc<'a>(self, alloc: &'a Arena<'a>, context: &Self::Context) -> Doc<'a> {
        docs![
            alloc,
            self.base.to_doc(alloc, context),
            "[",
            self.bounds.to_doc(alloc, context),
            "]"
        ]
    }

    fn build_node(self, builder: &mut TreeBuilder, context: &Self::Context) {
        builder.begin("Vector");
        self.base.build_node(builder, context);
        self.bounds.build_node(builder, context);
        builder.end_child();
    }
}

#[macro_export]
macro_rules! vector_type {
    ($base:pat, $bounds:pat) => {
        $crate::ast::types::ParsedType::Vector($crate::ast::types::vector::ParsedVectorType {
            base: $base,
            bounds: $bounds,
            ..
        })
    }
}
pub use vector_type;
