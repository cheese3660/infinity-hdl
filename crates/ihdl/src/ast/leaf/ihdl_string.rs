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
/// An string node
#[derive(Debug, Clone, Copy)]
pub struct IhdlString {
    /// The location of this identifier
    pub location: Coordinate,
    /// What the actual string is as a string id
    pub value: StringId
}

impl IhdlString {
    pub fn new_from(
        location: Coordinate,
        name: impl AsRef<str>,
        hasher: &lasso::Rodeo
    ) -> IhdlString {
        IhdlString {
            location,
            value: hasher.get(name).unwrap()
        }
    }
    pub fn new(location: Coordinate, value: StringId) -> IhdlString {
        IhdlString { location, value }
    }
}

impl From<StringId> for IhdlString {
    fn from(value: StringId) -> Self {
        Self::new(Default::default(), value)
    }
}

impl From<IhdlString> for StringId {
    fn from(value: IhdlString) -> Self {
        value.value
    }
}

impl PartialEq for IhdlString {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value
    }
}

impl Eq for IhdlString {}

impl PartialOrd for IhdlString {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        self.value.partial_cmp(&other.value)
    }
}

impl Ord for IhdlString {
    fn cmp(&self, other: &Self) -> Ordering {
        self.value.cmp(&other.value)
    }
}

impl Hash for IhdlString {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.value.hash(state);
    }
}

impl Deref for IhdlString {
    type Target = StringId;
    fn deref(&self) -> &Self::Target {
        &self.value
    }
}

impl AstNode for IhdlString {
    type Context = lasso::Rodeo;
    fn location(self) -> Coordinate {
        self.location
    }

    fn to_doc<'a>(self, alloc: &'a Arena<'a>, context: &Self::Context) -> Doc<'a> {
        let str = context[self.value].escape_debug();
        alloc.text(format!("\"{str}\""))
    }

    fn build_node(self, builder: &mut TreeBuilder, context: &Self::Context) {
        let str = context[self.value].escape_debug();
        builder.add_empty_child(format!("\"{str}\""));
    }
}
