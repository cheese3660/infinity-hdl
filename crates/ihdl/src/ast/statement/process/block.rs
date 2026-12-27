use crate::{
    ast::{AstNode, Doc, statement::process::ParsedAttributedProcessStatement},
    data::file::Coordinate,
    utilities::TreeBuilderExtensions,
};
use derive_where::derive_where;
use ihdl_macros::CloneIn;
use pretty::{Arena, DocAllocator, docs};
use ptree::TreeBuilder;

#[derive(Debug, Clone, Copy, CloneIn)]
#[derive_where(PartialEq, Eq, Hash)]
pub struct ParsedBlock<'a> {
    #[derive_where(skip)]
    pub location: Coordinate,
    pub stmts: &'a [ParsedAttributedProcessStatement<'a>]
}

impl AstNode for ParsedBlock<'_> {
    type Context = lasso::Rodeo;

    fn location(self) -> Coordinate {
        self.location
    }

    fn to_doc<'a>(self, alloc: &'a Arena<'a>, context: &Self::Context) -> Doc<'a> {
        if self.stmts.is_empty() {
            return docs![alloc, "{", alloc.hardline(), "}"];
        }

        let children = alloc.intersperse(
            self.stmts.iter().map(|x| x.to_doc(alloc, context)),
            alloc.hardline()
        );
        docs![
            alloc,
            "{",
            docs![alloc, alloc.hardline(), children].nest(4),
            alloc.hardline(),
            "}"
        ]
        .group()
    }

    fn build_node(self, builder: &mut TreeBuilder, context: &Self::Context) {
        builder.begin("Block");
        for stmt in self.stmts {
            stmt.build_node(builder, context);
        }
        builder.end_child();
    }
}

#[macro_export]
macro_rules! block {
    ($stmts:pat) => {
        $crate::ast::statement::process::block::ParsedBlock {
            stmts: $stmts,
            ..
        }
    }
}
pub use block;
