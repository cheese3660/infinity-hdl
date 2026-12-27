use crate::{
    ast::{AstNode, Doc, expression::ParsedExpression, statement::process::block::ParsedBlock},
    data::file::Coordinate,
    utilities::TreeBuilderExtensions,
};
use derive_where::derive_where;
use ihdl_macros::CloneIn;
use pretty::{Arena, DocAllocator, docs};
use ptree::TreeBuilder;

#[derive(Debug, Clone, Copy, CloneIn)]
#[derive_where(PartialEq, Eq, Hash)]
pub struct ParsedMatch<'a> {
    #[derive_where(skip)]
    pub location: Coordinate,
    pub condition: ParsedExpression<'a>,
    pub arms: &'a [ParsedMatchArm<'a>]
}

impl AstNode for ParsedMatch<'_> {
    type Context = lasso::Rodeo;

    fn location(self) -> Coordinate {
        self.location
    }

    fn to_doc<'a>(self, alloc: &'a Arena<'a>, context: &Self::Context) -> Doc<'a> {
        let children = alloc.intersperse(
            self.arms.iter().map(|x| x.to_doc(alloc, context)),
            alloc.hardline()
        );
        docs![
            alloc,
            "match ",
            self.condition.to_doc(alloc, context),
            alloc.hardline(),
            "{",
            docs![alloc, alloc.hardline(), children].nest(4),
            alloc.hardline(),
            "}"
        ]
    }

    fn build_node(self, builder: &mut TreeBuilder, context: &Self::Context) {
        builder.begin("Match");
        self.condition.build_node(builder, context);
        builder.begin("Arms");
        for arm in self.arms {
            arm.build_node(builder, context);
        }
        builder.end_child();
        builder.end_child();
    }
}

#[derive(Debug, Clone, Copy, CloneIn)]
#[derive_where(PartialEq, Eq, Hash)]
pub struct ParsedMatchArm<'a> {
    #[derive_where(skip)]
    pub location: Coordinate,
    pub conditions: &'a [ParsedExpression<'a>],
    pub action: ParsedBlock<'a>
}

impl AstNode for ParsedMatchArm<'_> {
    type Context = lasso::Rodeo;

    fn location(self) -> Coordinate {
        self.location
    }

    fn to_doc<'a>(self, alloc: &'a Arena<'a>, context: &Self::Context) -> Doc<'a> {
        let patterns = if self.conditions.is_empty() {
            alloc.text("default")
        } else {
            alloc
                .intersperse(
                    self.conditions.iter().map(|x| x.to_doc(alloc, context)),
                    docs![alloc, ",", alloc.line()]
                )
                .group()
        };

        docs![alloc, patterns, " => ", self.action.to_doc(alloc, context),]
    }

    fn build_node(self, builder: &mut TreeBuilder, context: &Self::Context) {
        if !self.conditions.is_empty() {
            builder.begin_child("Case".to_string());
            builder.begin_child("Conditions".to_string());
            for child in self.conditions {
                child.build_node(builder, context);
            }
            builder.end_child();
        } else {
            builder.begin_child("Default".to_string());
        }
        self.action.build_node(builder, context);
        builder.end_child();
    }
}

#[macro_export]
macro_rules! match_statement {
    ($condition:pat, $arms:pat) => {
        $crate::ast::statement::process::match_statement::ParsedMatch {
            condition: $condition,
            arms: $arms,
            ..
        }
    }
}
pub use match_statement;

#[macro_export]
macro_rules! match_arm {
    ($conditions:pat, $action:pat) => {
        $crate::ast::statement::process::match_statement::ParsedMatchArm {
            conditions: $conditions,
            action: $action,
            ..
        }
    }
}
pub use match_arm;
