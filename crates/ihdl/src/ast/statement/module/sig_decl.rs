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
pub struct ParsedSigDecl<'a> {
    #[derive_where(skip)]
    pub location: Coordinate,
    pub name: Ident,
    pub ty: ParsedType<'a>
}

impl AstNode for ParsedSigDecl<'_> {
    type Context = lasso::Rodeo;

    fn location(self) -> Coordinate {
        self.location
    }

    fn to_doc<'a>(self, alloc: &'a Arena<'a>, context: &Self::Context) -> Doc<'a> {
        docs![
            alloc,
            "signal",
            alloc.space(),
            self.name.to_doc(alloc, context),
            ":",
            alloc.space(),
            self.ty.to_doc(alloc, context),
            ";"
        ]
    }

    fn build_node(self, builder: &mut TreeBuilder, context: &Self::Context) {
        builder.begin("Signal");
        self.name.build_node(builder, context);
        self.ty.build_node(builder, context);
        builder.end_child();
    }
}

#[macro_export]
macro_rules! sig_decl {
    ($name:pat, $ty:pat) => {
        $crate::ast::statement::module::sig_decl::ParsedSigDecl {
            name: $name,
            ty: $ty,
            ..
        }
    }
}
pub use sig_decl;
