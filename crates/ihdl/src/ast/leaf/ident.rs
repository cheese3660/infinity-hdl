use crate::{
    ast::{AstNode, Doc},
    data::{file::Coordinate, string::StringId},
};
use pretty::{Arena, DocAllocator};
use ptree::TreeBuilder;
use std::{
    cmp::Ordering,
    hash::{Hash, Hasher},
    ops::Deref
};

/// An identifier node
#[derive(Debug, Clone, Copy)]
pub struct Ident {
    /// The location of this identifier
    pub location: Coordinate,
    /// What the actual identifier is as a string id
    pub name: StringId
}

impl Ident {
    pub fn new_from(location: Coordinate, name: impl AsRef<str>, hasher: &lasso::Rodeo) -> Ident {
        Ident {
            location,
            name: hasher.get(name).unwrap()
        }
    }
    pub fn new(location: Coordinate, name: StringId) -> Ident {
        Ident { location, name }
    }
}

impl From<StringId> for Ident {
    fn from(value: StringId) -> Self {
        Self::new(Default::default(), value)
    }
}

impl From<Ident> for StringId {
    fn from(value: Ident) -> Self {
        value.name
    }
}

impl PartialEq for Ident {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name
    }
}

impl Eq for Ident {}

impl PartialOrd for Ident {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        self.name.partial_cmp(&other.name)
    }
}

impl Ord for Ident {
    fn cmp(&self, other: &Self) -> Ordering {
        self.name.cmp(&other.name)
    }
}

impl Hash for Ident {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.name.hash(state);
    }
}

impl Deref for Ident {
    type Target = StringId;
    fn deref(&self) -> &Self::Target {
        &self.name
    }
}

impl AstNode for Ident {
    type Context = lasso::Rodeo;
    fn location(self) -> Coordinate {
        self.location
    }

    fn to_doc<'a>(self, alloc: &'a Arena<'a>, context: &Self::Context) -> Doc<'a> {
        alloc.text(context[self.name].to_owned())
    }

    fn build_node(self, builder: &mut TreeBuilder, context: &Self::Context) {
        builder.add_empty_child(context[self.name].to_owned());
    }
}
