use crate::{
    ast::{AstNode, Doc},
    data::{bitstring::BitString, file::Coordinate},
};
use bumpalo::Bump;
use pretty::{Arena, DocAllocator};
use ptree::TreeBuilder;
use std::{
    fmt::{Display, Formatter},
    hash::{Hash, Hasher},
    ops::Deref
};

#[derive(Debug, Clone, Copy)]
pub struct BString<'a> {
    pub location: Coordinate,
    pub value: BitString<'a>
}

impl<'a> BString<'a> {
    pub fn new(location: Coordinate, value: BitString<'a>) -> BString<'a> {
        BString { location, value }
    }

    pub fn clone_in(self, alloc: &Bump) -> BString<'_> {
        BString {
            location: self.location,
            value: self.value.clone_in(alloc)
        }
    }
}

impl<'a> From<BitString<'a>> for BString<'a> {
    fn from(value: BitString<'a>) -> Self {
        Self::new(Default::default(), value)
    }
}

impl<'a> From<BString<'a>> for BitString<'a> {
    fn from(value: BString<'a>) -> Self {
        value.value
    }
}

impl PartialEq for BString<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value
    }
}

impl<'a> Eq for BString<'a> {}

impl<'a> Hash for BString<'a> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.value.hash(state);
    }
}
impl<'a> Deref for BString<'a> {
    type Target = BitString<'a>;
    fn deref(&self) -> &Self::Target {
        &self.value
    }
}

impl Display for BString<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        BitString::fmt(&self.value, f)
    }
}

impl AstNode for BString<'_> {
    type Context = ();
    fn location(self) -> Coordinate {
        self.location
    }

    fn to_doc<'a>(self, alloc: &'a Arena<'a>, _: &Self::Context) -> Doc<'a> {
        alloc.text(format!("b'{self}'"))
    }

    fn build_node(self, builder: &mut TreeBuilder, _: &Self::Context) {
        builder.add_empty_child(format!("b'{self}'"));
    }
}
