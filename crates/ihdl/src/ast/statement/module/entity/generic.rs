use crate::{
    ast::{AstNode, Doc, expression::ParsedExpression, leaf::ident::Ident},
    data::file::Coordinate,
    utilities::TreeBuilderExtensions,
};
use derive_where::derive_where;
use ihdl_macros::CloneIn;
use pretty::{Arena, docs};
use ptree::TreeBuilder;

#[derive(Debug, Clone, Copy, CloneIn)]
#[derive_where(PartialEq, Eq, Hash)]
pub struct ParsedGeneric<'a> {
    #[derive_where(skip)]
    pub location: Coordinate,
    pub name: Ident,
    pub value: ParsedExpression<'a>
}

impl AstNode for ParsedGeneric<'_> {
    type Context = lasso::Rodeo;

    fn location(self) -> Coordinate {
        self.location
    }

    fn to_doc<'a>(self, alloc: &'a Arena<'a>, context: &Self::Context) -> Doc<'a> {
        docs![
            alloc,
            self.name.to_doc(alloc, context),
            " := ",
            self.value.to_doc(alloc, context).align()
        ]
        .group()
    }

    fn build_node(self, builder: &mut TreeBuilder, context: &Self::Context) {
        builder.begin("GenericParameter");
        self.name.build_node(builder, context);
        self.value.build_node(builder, context);
        builder.end_child();
    }
}

#[macro_export]
macro_rules! generic {
    ($name:pat, $value:pat) => {
        $crate::ast::statement::module::entity::generic::ParsedGeneric {
            name: $name,
            value: $value,
            ..
        }
    }
}
pub use generic;
