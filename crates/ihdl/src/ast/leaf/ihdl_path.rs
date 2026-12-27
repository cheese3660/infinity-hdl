use crate::{
    ast::{AstNode, Doc, leaf::ident::Ident},
    data::file::Coordinate,
    utilities::TreeBuilderExtensions,
};
use derive_where::derive_where;
use ihdl_macros::CloneIn;
use pretty::{Arena, DocAllocator};
use ptree::TreeBuilder;

/// The module path "leaf" node, put in the leaf directory because it is functionally one
#[derive(Debug, Clone, Copy, CloneIn)]
#[derive_where(PartialEq, Eq, Hash)]
pub struct IhdlPath<'a> {
    #[derive_where(skip(EqHashOrd))]
    pub location: Coordinate,
    pub terms: &'a [Ident]
}

impl IhdlPath<'_> {
    pub fn new(location: Coordinate, terms: &'_ [Ident]) -> IhdlPath<'_> {
        IhdlPath { location, terms }
    }

    pub fn free(terms: &'_ [Ident]) -> IhdlPath<'_> {
        IhdlPath {
            location: Coordinate::default(),
            terms
        }
    }
}

impl AstNode for IhdlPath<'_> {
    type Context = lasso::Rodeo;

    fn location(self) -> Coordinate {
        self.location
    }

    fn to_doc<'a>(self, alloc: &'a Arena<'a>, context: &Self::Context) -> Doc<'a> {
        alloc
            .intersperse(
                self.terms.iter().map(|term| term.to_doc(alloc, context)),
                alloc.text(".")
            )
            .align()
            .group()
    }

    fn build_node(self, builder: &mut TreeBuilder, context: &Self::Context) {
        builder.begin("Path");
        for child in self.terms {
            child.build_node(builder, context);
        }
        builder.end_child();
    }
}

#[macro_export]
macro_rules! ihdl_path {
    ($terms:pat) => {
        $crate::ast::leaf::ihdl_path::IhdlPath {
            terms: $terms,
            ..
        }
    }
}
pub use ihdl_path;
