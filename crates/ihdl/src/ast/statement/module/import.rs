use crate::{
    ast::{
        AstNode,
        Doc,
        leaf::{ident::Ident, ihdl_path::IhdlPath},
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
pub struct ParsedImport<'a> {
    #[derive_where(skip(EqHashOrd))]
    pub location: Coordinate,
    pub path: IhdlPath<'a>,
    pub name: Ident
}

impl AstNode for ParsedImport<'_> {
    type Context = lasso::Rodeo;

    fn location(self) -> Coordinate {
        self.location
    }

    fn to_doc<'a>(self, alloc: &'a Arena<'a>, context: &Self::Context) -> Doc<'a> {
        docs![
            alloc,
            "import",
            alloc.space(),
            self.path.to_doc(alloc, context),
            alloc.space(),
            "as",
            alloc.space(),
            self.name.to_doc(alloc, context),
            ";"
        ]
    }

    fn build_node(self, builder: &mut TreeBuilder, context: &Self::Context) {
        builder.begin("Import");
        self.path.build_node(builder, context);
        self.name.build_node(builder, context);
        builder.end_child();
    }
}

#[macro_export]
macro_rules! import {
    ($path:pat, $name:pat) => {
        $crate::ast::statement::module::import::ParsedImport {
            path: $path,
            name: $name,
            ..
        }
    }
}
pub use import;
