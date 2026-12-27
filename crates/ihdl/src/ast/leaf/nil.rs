use crate::{
    ast::{AstNode, Doc},
    data::file::Coordinate,
    utilities::TreeBuilderExtensions,
};
use derive_where::derive_where;
use ihdl_macros::CloneIn;
use pretty::{Arena, DocAllocator};
use ptree::TreeBuilder;
use std::ops::Deref;

/// A nil value, also known as no-connect, represented as `*`
#[derive(Default, Copy, Clone, Debug, CloneIn)]
#[derive_where(PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Nil {
    // Where the nil value is located
    #[derive_where(skip(EqHashOrd))]
    pub location: Coordinate
}

impl Nil {
    pub fn new(location: Coordinate) -> Self {
        Self { location }
    }

    pub fn free() -> Self {
        Self {
            location: Coordinate::default()
        }
    }
}

impl Deref for Nil {
    type Target = ();
    fn deref(&self) -> &() {
        &()
    }
}

impl AstNode for Nil {
    type Context = ();

    fn location(self) -> Coordinate {
        self.location
    }

    fn to_doc<'a>(self, alloc: &'a Arena<'a>, context: &Self::Context) -> Doc<'a> {
        alloc.text("*")
    }

    fn build_node(self, builder: &mut TreeBuilder, context: &Self::Context) {
        builder.leaf("nil");
    }
}

#[macro_export]
macro_rules! nil {
    () => {
        $crate::ast::leaf::nil::Nil { .. }
    }
}
pub use nil;
