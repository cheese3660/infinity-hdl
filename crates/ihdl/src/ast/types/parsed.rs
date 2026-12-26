use crate::ast::types::{
    array::parsed::ParsedArrayType,
    base::parsed::BaseParsedTy,
    vector::parsed::ParsedVectorType,
};
use bumpalo::Bump;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ParsedType<'a> {
    Base(BaseParsedTy),
    Vector(ParsedVectorType<'a>),
    Array(&'a ParsedArrayType<'a>)
}

impl ParsedType<'_> {
    pub fn clone_in(self, alloc: &Bump) -> ParsedType<'_> {
        match self {
            ParsedType::Base(b) => ParsedType::Base(b),
            ParsedType::Vector(v) => ParsedType::Vector(v.clone_in(alloc)),
            ParsedType::Array(a) => ParsedType::Array(alloc.alloc_with(|| a.clone_in(alloc)))
        }
    }
}
