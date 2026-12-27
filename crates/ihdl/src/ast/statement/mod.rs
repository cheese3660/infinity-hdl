use crate::{
    ast::{AstNode, Doc},
    data::file::Coordinate,
    utilities::TreeBuilderExtensions,
};
use derive_where::derive_where;
use ihdl_macros::CloneIn;
use pretty::{Arena, DocAllocator};
use ptree::TreeBuilder;

pub mod constant;
pub mod module;
pub mod process;
pub mod route;

#[derive(Debug, Copy, Clone, CloneIn)]
#[derive_where(PartialEq, Eq, Hash)]
pub struct Nop {
    #[derive_where(skip)]
    pub location: Coordinate
}

impl AstNode for Nop {
    type Context = ();

    fn location(self) -> Coordinate {
        self.location
    }

    fn to_doc<'a>(self, alloc: &'a Arena<'a>, context: &Self::Context) -> Doc<'a> {
        alloc.text(";")
    }

    fn build_node(self, builder: &mut TreeBuilder, context: &Self::Context) {
        builder.leaf("Nop");
    }
}
#[derive(Debug, Copy, Clone, CloneIn)]
#[derive_where(PartialEq, Eq, Hash)]
pub struct ParseError {
    #[derive_where(skip)]
    pub location: Coordinate
}

impl AstNode for ParseError {
    type Context = ();

    fn location(self) -> Coordinate {
        self.location
    }

    fn to_doc<'a>(self, alloc: &'a Arena<'a>, context: &Self::Context) -> Doc<'a> {
        alloc.text("/* Parse error */;")
    }

    fn build_node(self, builder: &mut TreeBuilder, context: &Self::Context) {
        builder.leaf("Error");
    }
}

#[macro_export]
macro_rules! nop {
    () => {
        $crate::ast::statement::Nop { .. }
    }
}
pub use nop;

#[macro_export]
macro_rules! parse_error {
    () => {
        $crate::ast::statement::ParseError { .. }
    }
}
pub use parse_error;
