use crate::{
    ast::{AstNode, Doc, expression::parsed::ParsedExpression, ternary::TERNARY_PRECEDENCE},
    data::file::Coordinate,
};
use bumpalo::Bump;
use pretty::{Arena, DocAllocator, docs};
use ptree::TreeBuilder;
use std::hash::{Hash, Hasher};

#[derive(Debug, Clone, Copy)]
pub struct ParsedTernary<'a> {
    pub location: Coordinate,
    pub on_true: ParsedExpression<'a>,
    pub condition: ParsedExpression<'a>,
    pub on_false: Option<ParsedExpression<'a>>
}

impl ParsedTernary<'_> {
    pub fn clone_in(self, alloc: &Bump) -> ParsedTernary<'_> {
        ParsedTernary {
            location: self.location,
            on_true: self.on_true.clone_in(alloc),
            condition: self.condition.clone_in(alloc),
            on_false: self.on_false.map(|x| x.clone_in(alloc))
        }
    }
}

impl PartialEq for ParsedTernary<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.on_true == other.on_true
            && self.condition == other.condition
            && self.on_false == other.on_false
    }
}

impl Eq for ParsedTernary<'_> {}

impl Hash for ParsedTernary<'_> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.on_true.hash(state);
        self.condition.hash(state);
        self.on_false.hash(state);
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
        builder.begin_child("Select".to_string());
        self.on_true.build_node(builder, context);
        builder.begin_child("If".to_string());
        self.condition.build_node(builder, context);
        builder.end_child();
        if let Some(x) = &self.on_false {
            builder.begin_child("Else".to_string());
            x.build_node(builder, context);
            builder.end_child();
        }
        builder.end_child();
    }
}
