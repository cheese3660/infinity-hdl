//! This crate implements the typical expression tree structure that exists in

use crate::{
    ast::{
        AstNode,
        Doc,
        binary::ParsedBinary,
        primary::{PRIMARY_PRECEDENCE, ParsedPrimary},
        ternary::{TERNARY_PRECEDENCE, ParsedTernary},
        unary::ParsedUnary,
    },
    clone_in::CloneIn,
    data::file::Coordinate,
};
use bumpalo::Bump;
use pretty::{Arena, docs};
use ptree::TreeBuilder;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ParsedExpression<'a> {
    Primary(ParsedPrimary<'a>),
    Unary(&'a ParsedUnary<'a>),
    Binary(&'a ParsedBinary<'a>),
    Ternary(&'a ParsedTernary<'a>)
}

impl ParsedExpression<'_> {
    pub const fn precedence(self) -> u16 {
        match self {
            ParsedExpression::Primary(_) => PRIMARY_PRECEDENCE,
            ParsedExpression::Unary(u) => u.operation.precedence(),
            ParsedExpression::Binary(b) => b.operation.precedence(),
            ParsedExpression::Ternary(t) => TERNARY_PRECEDENCE
        }
    }

    pub fn to_doc_with_prec<'a>(
        self,
        alloc: &'a Arena<'a>,
        parent_prec: u16,
        context: &lasso::Rodeo
    ) -> Doc<'a> {
        let my_prec = self.precedence();
        let doc = self.to_doc(alloc, context);
        if my_prec < parent_prec {
            docs![alloc, "(", doc, ")"]
        } else {
            doc
        }
    }
}

impl CloneIn for ParsedExpression<'_> {
    type Cloned<'a> = ParsedExpression<'a>;

    fn clone_in(self, alloc: &Bump) -> ParsedExpression<'_> {
        match self {
            ParsedExpression::Primary(primary) => {
                ParsedExpression::Primary(primary.clone_in(alloc))
            }
            ParsedExpression::Unary(unary) => {
                ParsedExpression::Unary(unary.clone_in(alloc))
            }
            ParsedExpression::Binary(binary) => {
                ParsedExpression::Binary(binary.clone_in(alloc))
            }
            ParsedExpression::Ternary(ternary) => {
                ParsedExpression::Ternary(ternary.clone_in(alloc))
            }
        }
    }
}

impl AstNode for ParsedExpression<'_> {
    type Context = lasso::Rodeo;

    fn location(self) -> Coordinate {
        match self {
            ParsedExpression::Primary(p) => p.location(),
            ParsedExpression::Unary(u) => u.location,
            ParsedExpression::Binary(b) => b.location,
            ParsedExpression::Ternary(t) => t.location
        }
    }

    fn to_doc<'a>(self, alloc: &'a Arena<'a>, context: &Self::Context) -> Doc<'a> {
        match self {
            ParsedExpression::Primary(p) => p.to_doc(alloc, context),
            ParsedExpression::Unary(u) => u.to_doc(alloc, context),
            ParsedExpression::Binary(b) => b.to_doc(alloc, context),
            ParsedExpression::Ternary(t) => t.to_doc(alloc, context)
        }
    }

    fn build_node(self, builder: &mut TreeBuilder, context: &Self::Context) {
        match self {
            ParsedExpression::Primary(p) => p.build_node(builder, context),
            ParsedExpression::Unary(u) => u.build_node(builder, context),
            ParsedExpression::Binary(b) => b.build_node(builder, context),
            ParsedExpression::Ternary(t) => t.build_node(builder, context)
        }
    }
}
