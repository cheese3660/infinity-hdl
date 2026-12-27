use crate::{
    ast::{AstNode, Doc, leaf::ident::Ident, types::ParsedType},
    clone_in::CloneIn,
    data::file::Coordinate,
    utilities::TreeBuilderExtensions,
};
use derive_where::derive_where;
use pretty::{Arena, DocAllocator, docs};
use ptree::TreeBuilder;

#[derive(Debug, Clone, Copy, CloneIn)]
#[derive_where(PartialEq, Eq, Hash)]
pub struct ParsedRegDecl<'a> {
    #[derive_where(skip)]
    pub location: Coordinate,
    pub name: Ident,
    pub ty: ParsedType<'a>
}

impl AstNode for ParsedRegDecl<'_> {
    type Context = lasso::Rodeo;

    fn location(self) -> Coordinate {
        self.location
    }

    fn to_doc<'a>(self, alloc: &'a Arena<'a>, context: &Self::Context) -> Doc<'a> {
        docs![
            alloc,
            "reg",
            alloc.space(),
            self.name.to_doc(alloc, context),
            ":",
            alloc.space(),
            self.ty.to_doc(alloc, context),
            ";"
        ]
    }

    fn build_node(self, builder: &mut TreeBuilder, context: &Self::Context) {
        builder.begin("Register");
        self.name.build_node(builder, context);
        self.ty.build_node(builder, context);
        builder.end_child();
    }
}

#[macro_export]
macro_rules! reg_decl {
    ($name:pat, $ty:pat) => {
        $crate::ast::statement::process::reg_decl::ParsedRegDecl {
            name: $name,
            ty: $ty,
            ..
        }
    }
}
pub use reg_decl;
