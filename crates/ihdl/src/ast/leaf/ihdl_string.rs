use crate::{
    ast::{AstNode, Doc},
    data::{file::Coordinate, string::StringId},
    utilities::TreeBuilderExtensions,
};
use derive_where::derive_where;
use ihdl_macros::CloneIn;
use pretty::{Arena, DocAllocator};
use ptree::TreeBuilder;
use std::ops::Deref;

/// A string node
#[derive(Debug, Clone, Copy, CloneIn)]
#[derive_where(PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct IhdlString {
    /// The location of this identifier
    #[derive_where(skip(EqHashOrd))]
    pub location: Coordinate,
    /// What the actual string is as a string id
    pub value: StringId
}

impl IhdlString {
    pub fn new_from(location: Coordinate, name: impl AsRef<str>, hasher: &lasso::Rodeo) -> Self {
        Self {
            location,
            value: hasher.get(name).unwrap()
        }
    }
    pub const fn new(location: Coordinate, value: StringId) -> Self {
        Self { location, value }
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
        let str = context[self.value].escape_default();
        alloc.text(format!("\"{str}\""))
    }

    fn build_node(self, builder: &mut TreeBuilder, context: &Self::Context) {
        let str = context[self.value].escape_default();
        builder.leaf(format_args!("\"{str}\""));
    }
}

#[macro_export]
macro_rules! string {
    ($value:pat) => {
        $crate::ast::leaf::ihdl_string::IhdlString {
            value: $value,
            ..
        }
    }
}
pub use string;
