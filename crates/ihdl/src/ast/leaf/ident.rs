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

/// An identifier node
#[derive(Debug, Clone, Copy, CloneIn)]
#[derive_where(PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Ident {
    /// The location of this identifier
    #[derive_where(skip(EqHashOrd))]
    pub location: Coordinate,
    /// What the actual identifier is as a string id
    pub name: StringId
}

impl Ident {
    pub fn new_from(location: Coordinate, name: impl AsRef<str>, hasher: &lasso::Rodeo) -> Self {
        Self {
            location,
            name: hasher.get(name).unwrap()
        }
    }
    pub const fn new(location: Coordinate, name: StringId) -> Self {
        Self { location, name }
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
        builder.leaf(&context[self.name]);
    }
}

#[macro_export]
macro_rules! ident {
    ($name:pat) => {
        $crate::ast::leaf::ident::Ident {
            name: $name,
            ..
        }
    }
}
pub use ident;
