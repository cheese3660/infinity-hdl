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
pub struct ParsedVarInit<'a> {
    #[derive_where(skip)]
    pub location: Coordinate,
    pub name: Ident,
    pub init: ParsedExpression<'a>
}

impl AstNode for ParsedVarInit<'_> {
    type Context = lasso::Rodeo;

    fn location(self) -> Coordinate {
        self.location
    }

    fn to_doc<'a>(self, alloc: &'a Arena<'a>, context: &Self::Context) -> Doc<'a> {
        docs![
            alloc,
            "var",
            alloc.space(),
            self.name.to_doc(alloc, context),
            "=",
            alloc.space(),
            self.init.to_doc(alloc, context),
            ";"
        ]
    }

    fn build_node(self, builder: &mut TreeBuilder, context: &Self::Context) {
        builder.begin("VariableInitialization");
        self.name.build_node(builder, context);
        self.init.build_node(builder, context);
        builder.end_child();
    }
}

#[macro_export]
macro_rules! var_init {
    ($name:pat, $init:pat) => {
        $crate::ast::statement::process::var_init::ParsedVarInit {
            name: $name,
            init: $init,
            ..
        }
    }
}
pub use var_init;
