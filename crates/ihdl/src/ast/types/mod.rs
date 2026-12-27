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
            Self::Base(b) => b.location,
            Self::Vector(v) => v.location,
            Self::Array(a) => a.location
        }
    }

    fn to_doc<'a>(self, alloc: &'a Arena<'a>, context: &Self::Context) -> Doc<'a> {
        match self {
            Self::Base(b) => b.to_doc(alloc, context),
            Self::Vector(v) => v.to_doc(alloc, context),
            Self::Array(a) => a.to_doc(alloc, context)
        }
    }

    fn build_node(self, builder: &mut TreeBuilder, context: &Self::Context) {
        match self {
            Self::Base(b) => b.build_node(builder, context),
            Self::Vector(v) => v.build_node(builder, context),
            Self::Array(a) => a.build_node(builder, context)
        }
    }
}

#[macro_export]
macro_rules! scalar_type {
    ($base:pat) => {
        $crate::ast::types::ParsedType::Base($base)
    }
}
pub use scalar_type;
