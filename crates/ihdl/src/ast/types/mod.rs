pub mod array;
pub mod base;
pub mod vector;

use crate::{
    ast::{
        AstNode,
        Doc,
        types::{array::ParsedArrayType, base::BaseParsedTy, vector::ParsedVectorType},
    },
    clone_in::CloneIn,
    data::file::Coordinate,
};
use pretty::Arena;
use ptree::TreeBuilder;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, CloneIn)]
pub enum ParsedType<'a> {
    Base(BaseParsedTy),
    Vector(ParsedVectorType<'a>),
    Array(&'a ParsedArrayType<'a>)
}

impl AstNode for ParsedType<'_> {
    type Context = lasso::Rodeo;

    fn location(self) -> Coordinate {
        match self {
            ParsedType::Base(b) => b.location,
            ParsedType::Vector(v) => v.location,
            ParsedType::Array(a) => a.location
        }
    }

    fn to_doc<'a>(self, alloc: &'a Arena<'a>, context: &Self::Context) -> Doc<'a> {
        match self {
            ParsedType::Base(b) => b.to_doc(alloc, context),
            ParsedType::Vector(v) => v.to_doc(alloc, context),
            ParsedType::Array(a) => a.to_doc(alloc, context)
        }
    }

    fn build_node(self, builder: &mut TreeBuilder, context: &Self::Context) {
        match self {
            ParsedType::Base(b) => b.build_node(builder, context),
            ParsedType::Vector(v) => v.build_node(builder, context),
            ParsedType::Array(a) => a.build_node(builder, context)
        }
    }
}
