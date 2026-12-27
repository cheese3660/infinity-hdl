use crate::{
    ast::{AstNode, Doc, expression::ParsedExpression},
    clone_in::CloneIn,
    data::file::Coordinate,
    utilities::TreeBuilderExtensions,
};
use derive_where::derive_where;
use pretty::{Arena, DocAllocator, docs};
use ptree::TreeBuilder;

#[derive(Debug, Clone, Copy, CloneIn)]
#[derive_where(PartialEq, Eq, Hash)]
pub struct ParsedVarAssign<'a> {
    #[derive_where(skip)]
    pub location: Coordinate,
    pub left: ParsedExpression<'a>,
    pub right: ParsedExpression<'a>
}

impl AstNode for ParsedVarAssign<'_> {
    type Context = lasso::Rodeo;

    fn location(self) -> Coordinate {
        self.location
    }

    fn to_doc<'a>(self, alloc: &'a Arena<'a>, context: &Self::Context) -> Doc<'a> {
        docs![
            alloc,
            self.left.to_doc(alloc, context),
            " =",
            docs![alloc, alloc.line(), self.right.to_doc(alloc, context)].nest(4),
            ";"
        ]
        .group()
    }

    fn build_node(self, builder: &mut TreeBuilder, context: &Self::Context) {
        builder.begin("VariableAssignment");
        self.left.build_node(builder, context);
        self.right.build_node(builder, context);
        builder.end_child();
    }
}

#[macro_export]
macro_rules! var_assign {
    ($left:pat, $right:pat) => {
        $crate::ast::statement::process::var_assign::ParsedVarAssign {
            left: $left,
            right: $right,
            ..
        }
    }
}
pub use var_assign;
