use crate::{
    ast::{AstNode, Doc},
    data::file::Coordinate,
};
use pretty::{Arena, DocAllocator};
use ptree::TreeBuilder;
use std::{
    cmp::Ordering,
    hash::{Hash, Hasher},
    ops::Deref
};

/// A nil value, also known as no-connect, represented as `*`
#[derive(Default, Copy, Clone, Debug)]
pub struct Nil {
    // Where the nil value is located
    pub location: Coordinate
}

impl PartialEq for Nil {
    fn eq(&self, other: &Self) -> bool {
        true
    }
}

impl Eq for Nil {}

impl PartialOrd for Nil {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(Ordering::Equal)
    }
}

impl Ord for Nil {
    fn cmp(&self, other: &Self) -> Ordering {
        Ordering::Equal
    }
}

impl Hash for Nil {
    fn hash<H: Hasher>(&self, state: &mut H) {}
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
        builder.add_empty_child("nil".to_string());
    }
}
