use crate::{
    ast::{AstNode, Doc, expression::ParsedExpression, leaf::ident::Ident},
    clone_in::CloneIn,
    data::file::Coordinate,
    utilities::TreeBuilderExtensions,
};
use derive_where::derive_where;
use pretty::{Arena, DocAllocator, docs};
use ptree::TreeBuilder;

#[derive(Debug, Clone, Copy, CloneIn)]
#[derive_where(PartialEq, Eq, Hash)]
pub struct ParsedConstant<'a> {
    #[derive_where(skip)]
    pub location: Coordinate,
    pub name: Ident,
    pub init: ParsedExpression<'a>
}

impl AstNode for ParsedConstant<'_> {
    type Context = lasso::Rodeo;

    fn location(self) -> Coordinate {
        self.location
    }

    fn to_doc<'a>(self, alloc: &'a Arena<'a>, context: &Self::Context) -> Doc<'a> {
        docs![
            alloc,
            "const",
            alloc.space(),
            self.name.to_doc(alloc, context),
            "=",
            alloc.space(),
            self.init.to_doc(alloc, context),
            ";"
        ]
    }

    fn build_node(self, builder: &mut TreeBuilder, context: &Self::Context) {
        builder.begin("Const");
        self.name.build_node(builder, context);
        self.init.build_node(builder, context);
        builder.end_child();
    }
}

#[macro_export]
macro_rules! constant {
    ($name:pat, $init:pat) => {
        $crate::ast::statement::constant::ParsedConstant {
            name: $name,
            init: $init,
            ..
        }
    }
}
pub use constant;
