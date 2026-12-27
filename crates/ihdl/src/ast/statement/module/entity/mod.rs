pub mod connection;
pub mod generic;

use crate::{
    ast::{
        AstNode,
        Doc,
        leaf::ident::Ident,
        statement::module::entity::{connection::ParsedConnection, generic::ParsedGeneric},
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
pub struct ParsedEntity<'a> {
    #[derive_where(skip)]
    pub location: Coordinate,
    pub name: Ident,
    pub template: Ident,
    pub generics: &'a [ParsedGeneric<'a>],
    pub connections: &'a [ParsedConnection<'a>]
}

impl AstNode for ParsedEntity<'_> {
    type Context = lasso::Rodeo;

    fn location(self) -> Coordinate {
        self.location
    }

    fn to_doc<'a>(self, alloc: &'a Arena<'a>, context: &Self::Context) -> Doc<'a> {
        let header = docs![
            alloc,
            self.name.to_doc(alloc, context),
            ": ",
            self.template.to_doc(alloc, context),
        ];
        let with_generic = if self.generics.len() > 0 {
            let generics = alloc.intersperse(
                self.generics.iter().map(|x| x.to_doc(alloc, context)),
                docs![alloc, ",", alloc.line()]
            );
            docs![
                alloc,
                header,
                "<",
                docs![alloc, alloc.line_(), generics, alloc.line_()].nest(4),
                ">"
            ]
            .group()
        } else {
            header
        };

        let connections = alloc.intersperse(
            self.connections.iter().map(|x| x.to_doc(alloc, context)),
            docs![alloc, ",", alloc.line()]
        );

        docs![
            alloc,
            with_generic,
            "(",
            docs![alloc, alloc.line_(), connections, alloc.line_()].nest(4),
            ");"
        ]
        .group()
    }

    fn build_node(self, builder: &mut TreeBuilder, context: &Self::Context) {
        builder.begin("EntityStatement");
        self.name.build_node(builder, context);
        self.template.build_node(builder, context);
        if self.generics.len() > 0 {
            builder.begin("Generics");
            for generic in self.generics.iter() {
                generic.build_node(builder, context);
            }
            builder.end_child();
        }
        if self.connections.len() > 0 {
            builder.begin("Connections");
            for connection in self.connections.iter() {
                connection.build_node(builder, context);
            }
            builder.end_child();
        }
        builder.end_child();
    }
}
