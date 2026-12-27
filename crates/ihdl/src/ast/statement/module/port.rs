use crate::{
    ast::{
        AstNode,
        Doc,
        leaf::{direction::Direction, ident::Ident},
        types::ParsedType,
    },
    clone_in::CloneIn,
    data::file::Coordinate,
    utilities::TreeBuilderExtensions,
};
use derive_where::derive_where;
use pretty::{Arena, DocAllocator, docs};
use ptree::TreeBuilder;

#[derive(Debug, Clone, Copy, CloneIn)]
#[derive_where(PartialEq, Eq, Hash)]
pub struct ParsedPort<'a> {
    #[derive_where(skip)]
    pub location: Coordinate,
    pub direction: Direction,
    pub name: Ident,
    pub ty: ParsedType<'a>
}

impl AstNode for ParsedPort<'_> {
    type Context = lasso::Rodeo;

    fn location(self) -> Coordinate {
        self.location
    }

    fn to_doc<'a>(self, alloc: &'a Arena<'a>, context: &Self::Context) -> Doc<'a> {
        docs![
            alloc,
            "port",
            alloc.space(),
            self.direction.to_doc(alloc, &()),
            alloc.space(),
            self.name.to_doc(alloc, context),
            alloc.space(),
            ":",
            alloc.space(),
            self.ty.to_doc(alloc, context),
            ";"
        ]
    }

    fn build_node(self, builder: &mut TreeBuilder, context: &Self::Context) {
        builder.begin("Port");
        self.direction.build_node(builder, &());
        self.name.build_node(builder, context);
        self.ty.build_node(builder, context);
        builder.end_child();
    }
}

#[macro_export]
macro_rules! port {
    ($direction:pat, $name:pat, $ty:pat) => {
        $crate::ast::statement::module::port::ParsedPort {
            direction: $direction,
            name: $name,
            ty: $ty,
            ..
        }
    }
}
pub use port;
