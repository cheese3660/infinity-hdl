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
pub enum ConnType {
    SingleNet,
    MultiNet
}

#[derive(Debug, Clone, Copy, CloneIn)]
#[derive_where(PartialEq, Eq, Hash)]
pub struct ConnectionType {
    #[derive_where(skip(EqHashOrd))]
    pub location: Coordinate,
    pub value: ConnType
}

impl ConnectionType {
    pub const fn new(location: Coordinate, value: ConnType) -> Self {
        Self { location, value }
    }

    /// Create a "free" connection type, i.e. one without a location
    pub fn free(value: ConnType) -> Self {
        Self {
            location: Default::default(),
            value
        }
    }
}

impl Deref for ConnectionType {
    type Target = ConnType;
    fn deref(&self) -> &ConnType {
        &self.value
    }
}

impl AstNode for ConnectionType {
    type Context = ();

    fn location(self) -> Coordinate {
        self.location
    }

    fn to_doc<'a>(self, alloc: &'a Arena<'a>, _context: &Self::Context) -> Doc<'a> {
        match self.value {
            ConnType::SingleNet => alloc.text(":="),
            ConnType::MultiNet => alloc.text("=>")
        }
    }

    fn build_node(self, builder: &mut TreeBuilder, _context: &Self::Context) {
        builder.leaf(self.value);
    }
}

#[macro_export]
macro_rules! connection_type {
    ($($value:ident)|+) => {
        $crate::ast::leaf::conn_type::ConnectionType {
            value: $($crate::ast::leaf::conn_type::ConnType::$value)|+,
            ..
        }
    };

    ($value:pat) => {
        $crate::ast::leaf::conn_type::ConnectionType {
            value: $value,
            ..
        }
    }
}
pub use connection_type;
