use crate::{
    ast::{AstNode, Doc},
    clone_in::CloneIn,
    data::{bitstring::BitString, file::Coordinate},
    utilities::TreeBuilderExtensions,
};
use derive_where::derive_where;
use pretty::{Arena, DocAllocator};
use ptree::TreeBuilder;
use std::{
    fmt::{Display, Formatter},
    ops::Deref,
};

#[derive(Debug, Clone, Copy, CloneIn)]
#[derive_where(PartialEq, Eq, Hash)]
pub struct BString<'a> {
    #[derive_where(skip(EqHashOrd))]
    pub location: Coordinate,
    pub value: BitString<'a>
}

impl<'a> BString<'a> {
    pub const fn new(location: Coordinate, value: BitString<'a>) -> Self {
        Self { location, value }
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
        builder.leaf(format_args!("b'{self}'"));
    }
}

#[macro_export]
macro_rules! bstring {
    ($value:pat) => {
        $crate::ast::leaf::b_string::BString {
            value: $value,
            ..
        }
    }
}
pub use bstring;
