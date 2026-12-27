use crate::{
    ast::{AstNode, Doc, leaf::ident::Ident},
    data::file::Coordinate,
    utilities::TreeBuilderExtensions,
};
use derive_where::derive_where;
use ihdl_macros::CloneIn;
use pretty::{Arena, DocAllocator};
use ptree::TreeBuilder;
use std::ops::Deref;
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
#[derive(Debug, Clone, Copy, CloneIn)]
#[derive_where(PartialEq, Eq, Hash)]
pub struct BaseParsedTy {
    #[derive_where(skip(EqHashOrd))]
    pub location: Coordinate,
    pub ty: ParsedBaseTypeTy
}

impl BaseParsedTy {
    pub fn new(location: Coordinate, ty: ParsedBaseTypeTy) -> Self {
        Self { location, ty }
    }

    pub fn free(ty: ParsedBaseTypeTy) -> Self {
        Self {
            location: Coordinate::default(),
            ty
        }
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
                builder.leaf("Bit");
            }
            ParsedBaseTypeTy::Number => {
                builder.leaf("Number");
            }
            ParsedBaseTypeTy::Range => {
                builder.leaf("Range");
            }
            ParsedBaseTypeTy::Named(n) => n.build_node(builder, context)
        }
    }
}

#[macro_export]
macro_rules! base_type {
    (Named, $name:pat) => {
        $crate::ast::types::base::BaseParsedTy {
            ty: $crate::ast::types::base::ParsedBaseTypeTy::Named($name),
            ..
        }
    };

    ($($ty:ident)|+) => {
        $crate::ast::types::base::BaseParsedTy {
            ty: $($crate::ast::types::base::ParsedBaseTypeTy::$ty)|+,
            ..
        }
    };

    ($ty:pat) => {
        $crate::ast::types::base::BaseParsedTy {
            ty: $ty,
            ..
        }
    }
}
pub use base_type;
