use crate::{
    ast::{AstNode, Doc},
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
pub enum Dir {
    In,
    Out,
    InOut
}

#[derive(Debug, Clone, Copy, CloneIn)]
#[derive_where(PartialEq, Eq, Hash)]
pub struct Direction {
    #[derive_where(skip(EqHashOrd))]
    pub location: Coordinate,
    pub value: Dir
}

impl Direction {
    pub const fn new(location: Coordinate, value: Dir) -> Self {
        Self { location, value }
    }

    pub fn free(value: Dir) -> Self {
        Self {
            location: Coordinate::default(),
            value
        }
    }
}

impl Deref for Direction {
    type Target = Dir;
    fn deref(&self) -> &Dir {
        &self.value
    }
}

impl AstNode for Direction {
    type Context = ();

    fn location(self) -> Coordinate {
        self.location
    }

    fn to_doc<'a>(self, alloc: &'a Arena<'a>, _context: &Self::Context) -> Doc<'a> {
        match self.value {
            Dir::In => alloc.text("in"),
            Dir::Out => alloc.text("out"),
            Dir::InOut => alloc.text("inout")
        }
    }

    fn build_node(self, builder: &mut TreeBuilder, _context: &Self::Context) {
        builder.leaf(self.value);
    }
}

#[macro_export]
macro_rules! direction {
    ($($value:ident)|+) => {
        $crate::ast::leaf::direction::Direction {
            value: $($crate::ast::leaf::direction::Dir::$value)|+,
            ..
        }
    };

    ($value:pat) => {
        $crate::ast::leaf::direction::Direction {
            value: $value,
            ..
        }
    }
}
pub use direction;
