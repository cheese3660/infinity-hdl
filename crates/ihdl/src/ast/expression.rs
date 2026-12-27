//! This crate implements the typical expression tree structure that exists in

use crate::{
    ast::{
        AstNode,
        Doc,
        binary::ParsedBinary,
        primary::{PRIMARY_PRECEDENCE, ParsedPrimary},
        ternary::{ParsedTernary, TERNARY_PRECEDENCE},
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
            Self::Primary(_) => PRIMARY_PRECEDENCE,
            Self::Unary(u) => u.operation.precedence(),
            Self::Binary(b) => b.operation.precedence(),
            Self::Ternary(_) => TERNARY_PRECEDENCE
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
            Self::Primary(primary) => {
                ParsedExpression::Primary(primary.clone_in(alloc))
            }
            Self::Unary(unary) => ParsedExpression::Unary(unary.clone_in(alloc)),
            Self::Binary(binary) => ParsedExpression::Binary(binary.clone_in(alloc)),
            Self::Ternary(ternary) => ParsedExpression::Ternary(ternary.clone_in(alloc))
        }
    }
}

impl AstNode for ParsedExpression<'_> {
    type Context = lasso::Rodeo;

    fn location(self) -> Coordinate {
        match self {
            Self::Primary(p) => p.location(),
            Self::Unary(u) => u.location,
            Self::Binary(b) => b.location,
            Self::Ternary(t) => t.location
        }
    }

    fn to_doc<'a>(self, alloc: &'a Arena<'a>, context: &Self::Context) -> Doc<'a> {
        match self {
            Self::Primary(p) => p.to_doc(alloc, context),
            Self::Unary(u) => u.to_doc(alloc, context),
            Self::Binary(b) => b.to_doc(alloc, context),
            Self::Ternary(t) => t.to_doc(alloc, context)
        }
    }

    fn build_node(self, builder: &mut TreeBuilder, context: &Self::Context) {
        match self {
            Self::Primary(p) => p.build_node(builder, context),
            Self::Unary(u) => u.build_node(builder, context),
            Self::Binary(b) => b.build_node(builder, context),
            Self::Ternary(t) => t.build_node(builder, context)
        }
    }
}
