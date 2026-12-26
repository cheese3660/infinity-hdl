use crate::{
    ast::{expression::parsed::ParsedExpression, types::parsed::ParsedType},
    data::file::Coordinate,
};
use bumpalo::Bump;
use std::hash::{Hash, Hasher};

#[derive(Debug, Clone, Copy)]
pub struct ParsedArrayType<'a> {
    pub location: Coordinate,
    pub base: ParsedType<'a>,
    pub length: ParsedExpression<'a>
}

impl ParsedArrayType<'_> {
    pub fn clone_in(self, alloc: &Bump) -> ParsedArrayType<'_> {
        ParsedArrayType {
            location: self.location,
            base: self.base.clone_in(alloc),
            length: self.length.clone_in(alloc)
        }
    }
}

impl PartialEq for ParsedArrayType<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.base == other.base && self.length == other.length
    }
}

impl Eq for ParsedArrayType<'_> {}

impl Hash for ParsedArrayType<'_> {
    fn hash<H: Hasher>(&self, hasher: &mut H) {
        self.base.hash(hasher);
        self.length.hash(hasher);
    }
}
