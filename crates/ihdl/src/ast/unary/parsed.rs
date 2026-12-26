use crate::{
    ast::{
        AstNode,
        Doc,
        expression::parsed::ParsedExpression,
        unary::{BUFFER_PRECEDENCE, NOT_PRECEDENCE}
    },
    data::file::Coordinate,
};
use bumpalo::Bump;
use pretty::{Arena, DocAllocator, docs};
use ptree::TreeBuilder;
use std::hash::{Hash, Hasher};
use strum::{AsRefStr, Display, IntoStaticStr};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Display, AsRefStr, IntoStaticStr)]
#[strum(serialize_all = "PascalCase")]
pub enum UnaryOperation {
    Not,
    Buffer
}

impl UnaryOperation {
    pub const fn precedence(self) -> u16 {
        match self {
            UnaryOperation::Not => NOT_PRECEDENCE,
            UnaryOperation::Buffer => BUFFER_PRECEDENCE
        }
    }

    pub const fn operator(self) -> &'static str {
        match self {
            UnaryOperation::Not => "not",
            UnaryOperation::Buffer => "buffer"
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ParsedUnary<'a> {
    pub location: Coordinate,
    pub operation: UnaryOperation,
    pub operand: ParsedExpression<'a>
}

impl ParsedUnary<'_> {
    pub fn clone_in(self, alloc: &Bump) -> ParsedUnary<'_> {
        ParsedUnary {
            location: self.location,
            operation: self.operation,
            operand: self.operand.clone_in(alloc)
        }
    }
}

impl PartialEq for ParsedUnary<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.operation == other.operation && self.operand == other.operand
    }
}

impl Eq for ParsedUnary<'_> {}

impl Hash for ParsedUnary<'_> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.operation.hash(state);
        self.operand.hash(state);
    }
}

impl AstNode for ParsedUnary<'_> {
    type Context = lasso::Rodeo;

    fn location(self) -> Coordinate {
        self.location
    }

    fn to_doc<'a>(self, alloc: &'a Arena<'a>, context: &Self::Context) -> Doc<'a> {
        let op = self.operation.operator();
        docs![
            alloc,
            op,
            alloc.line(),
            self.operand
                .to_doc_with_prec(alloc, self.operation.precedence(), context)
                .align()
        ]
        .group()
    }

    fn build_node(self, builder: &mut TreeBuilder, context: &Self::Context) {
        builder.begin_child(self.operation.to_string());
        self.operand.build_node(builder, context);
        builder.end_child();
    }
}
