use crate::{
    ast::{
        AstNode,
        Doc,
        expression::ParsedExpression,
        leaf::{conn_type::ConnectionType, ident::Ident},
    },
    data::file::Coordinate,
    utilities::TreeBuilderExtensions,
};
use derive_where::derive_where;
use ihdl_macros::CloneIn;
use pretty::{Arena, DocAllocator, docs};
use ptree::TreeBuilder;

#[derive(Debug, Clone, Copy, CloneIn)]
#[derive_where(PartialEq, Eq, Hash)]
pub struct ParsedConnection<'a> {
    #[derive_where(skip)]
    pub location: Coordinate,
    pub name: Ident,
    pub ty: ConnectionType,
    pub link: ParsedExpression<'a>
}

impl AstNode for ParsedConnection<'_> {
    type Context = lasso::Rodeo;

    fn location(self) -> Coordinate {
        self.location
    }

    fn to_doc<'a>(self, alloc: &'a Arena<'a>, context: &Self::Context) -> Doc<'a> {
        docs![
            alloc,
            self.name.to_doc(alloc, context),
            alloc.space(),
            self.ty.to_doc(alloc, &()),
            alloc.space(),
            self.link.to_doc(alloc, context).align()
        ]
        .group()
    }

    fn build_node(self, builder: &mut TreeBuilder, context: &Self::Context) {
        builder.begin("Connection");
        self.ty.build_node(builder, &());
        self.name.build_node(builder, context);
        self.link.build_node(builder, context);
        builder.end_child();
    }
}

#[macro_export]
macro_rules! connection {
    ($name:pat, $ty:pat, $link:pat) => {
        $crate::ast::statement::module::entity::connection::ParsedConnection {
            name: $name,
            ty: $ty,
            link: $link,
            ..
        }
    }
}
pub use connection;
