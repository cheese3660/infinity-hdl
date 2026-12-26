use crate::{
    ast::{AstNode, Doc, leaf::ident::Ident},
    data::file::Coordinate,
};
use pretty::{Arena, DocAllocator};
use ptree::TreeBuilder;
use std::{hash::Hash, ops::Deref};
use strum::{AsRefStr, Display, IntoStaticStr};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Display, AsRefStr, IntoStaticStr)]
#[strum(serialize_all = "PascalCase")]
pub enum ParsedBaseTypeTy {
    Bit,
    Number,
    Range,
    Named(Ident) // To be able to handle named types in the future.
}

/// The base type from a parse tree
/// This would be in leaves, but at some
#[derive(Debug, Clone, Copy)]
pub struct BaseParsedTy {
    pub location: Coordinate,
    pub ty: ParsedBaseTypeTy
}
impl PartialEq<BaseParsedTy> for BaseParsedTy {
    fn eq(&self, other: &BaseParsedTy) -> bool {
        self.ty == other.ty
    }
}

impl Eq for BaseParsedTy {}

impl Hash for BaseParsedTy {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.ty.hash(state);
    }
}

impl Deref for BaseParsedTy {
    type Target = ParsedBaseTypeTy;
    fn deref(&self) -> &Self::Target {
        &self.ty
    }
}

impl AstNode for BaseParsedTy {
    type Context = lasso::Rodeo;

    fn location(self) -> Coordinate {
        self.location
    }

    fn to_doc<'a>(self, alloc: &'a Arena<'a>, context: &Self::Context) -> Doc<'a> {
        match self.ty {
            ParsedBaseTypeTy::Bit => alloc.text("bit"),
            ParsedBaseTypeTy::Number => alloc.text("number"),
            ParsedBaseTypeTy::Range => alloc.text("range"),
            ParsedBaseTypeTy::Named(n) => n.to_doc(alloc, context)
        }
    }

    fn build_node(self, builder: &mut TreeBuilder, context: &Self::Context) {
        match self.ty {
            ParsedBaseTypeTy::Bit => {
                builder.add_empty_child("Bit".to_string());
            }
            ParsedBaseTypeTy::Number => {
                builder.add_empty_child("Number".to_string());
            }
            ParsedBaseTypeTy::Range => {
                builder.add_empty_child("Range".to_string());
            }
            ParsedBaseTypeTy::Named(n) => n.build_node(builder, context)
        }
    }
}
