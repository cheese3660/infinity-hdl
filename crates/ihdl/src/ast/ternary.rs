use crate::{
    ast::{AstNode, Doc, expression::ParsedExpression},
    clone_in::CloneIn,
    data::file::Coordinate,
    utilities::TreeBuilderExtensions,
};
use bumpalo::Bump;
use derive_where::derive_where;
use pretty::{Arena, DocAllocator, docs};
use ptree::TreeBuilder;

pub const TERNARY_PRECEDENCE: u16 = 10;

#[derive(Debug, Clone, Copy)]
#[derive_where(PartialEq, Eq, Hash)]
pub struct ParsedTernary<'a> {
    #[derive_where(skip(EqHashOrd))]
    pub location: Coordinate,
    pub on_true: ParsedExpression<'a>,
    pub condition: ParsedExpression<'a>,
    pub on_false: Option<ParsedExpression<'a>>
}

impl CloneIn for ParsedTernary<'_> {
    type Cloned<'a> = ParsedTernary<'a>;

    fn clone_in(self, alloc: &Bump) -> ParsedTernary<'_> {
        ParsedTernary {
            location: self.location,
            on_true: self.on_true.clone_in(alloc),
            condition: self.condition.clone_in(alloc),
            on_false: self.on_false.map(|x| x.clone_in(alloc))
        }
    }
}

impl AstNode for ParsedTernary<'_> {
    type Context = lasso::Rodeo;

    fn location(self) -> Coordinate {
        self.location
    }

    fn to_doc<'a>(self, alloc: &'a Arena<'a>, context: &Self::Context) -> Doc<'a> {
        let my_prec = TERNARY_PRECEDENCE;

        let base = docs![
            alloc,
            self.on_true.to_doc_with_prec(alloc, my_prec + 1, context),
            alloc.line(),
            "if ",
            self.condition.to_doc_with_prec(alloc, my_prec + 1, context),
        ];

        match &self.on_false {
            Some(false_expr) => docs![
                alloc,
                base,
                alloc.line(),
                "else ",
                false_expr.to_doc_with_prec(alloc, my_prec, context),
            ]
            .group()
            .align(),
            None => base.group().align()
        }
    }

    fn build_node(self, builder: &mut TreeBuilder, context: &Self::Context) {
        builder.begin("Select");
        self.on_true.build_node(builder, context);
        builder.begin("If");
        self.condition.build_node(builder, context);
        builder.end_child();
        if let Some(x) = &self.on_false {
            builder.begin("Else");
            x.build_node(builder, context);
            builder.end_child();
        }
        builder.end_child();
    }
}

#[macro_export]
macro_rules! ternary {
    ($on_true:pat, $condition:pat) => {
        $crate::ternary!(@impl $on_true, $condition, None)
    };

    ($on_true:pat, $condition:pat, $on_false:pat) => {
        $crate::ternary!(@impl $on_true, $condition, Some($on_false))
    };

    (@impl $on_true:pat, $condition:pat, $on_false:pat) => {
        $crate::ast::expression::ParsedExpression::Ternary(&$crate::ast::ternary::ParsedTernary {
            on_true: $on_true,
            condition: $condition,
            on_false: $on_false,
            ..
        })
    }
}
pub use ternary;
