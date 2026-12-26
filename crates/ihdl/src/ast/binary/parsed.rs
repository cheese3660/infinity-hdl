use crate::{
    ast::{
        AstNode,
        Doc,
        binary::{
            ADD_PRECEDENCE,
            ALIAS_PRECEDENCE,
            AND_PRECEDENCE,
            CONCATENATE_PRECEDENCE,
            DIVIDE_PRECEDENCE,
            EQUATE_PRECEDENCE,
            INDEX_PRECEDENCE,
            MODULO_PRECEDENCE,
            MULTIPLY_PRECEDENCE,
            NOT_EQUATE_PRECEDENCE,
            OR_PRECEDENCE,
            RANGE_PRECEDENCE,
            SUBTRACT_PRECEDENCE,
            XOR_PRECEDENCE
        },
        expression::parsed::ParsedExpression
    },
    data::file::Coordinate
};
use bumpalo::Bump;
use pretty::{Arena, DocAllocator, docs};
use ptree::TreeBuilder;
use std::hash::{Hash, Hasher};
use strum::{AsRefStr, Display, IntoStaticStr};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Display, AsRefStr, IntoStaticStr)]
#[strum(serialize_all = "PascalCase")]
pub enum BinaryOperation {
    Index,
    Concatenate,
    Alias,
    And,
    Or,
    Xor,
    Equate,
    NotEquate,
    Range,
    Add,
    Subtract,
    Multiply,
    Divide,
    Modulo
}

impl BinaryOperation {
    pub const fn precedence(self) -> u16 {
        match self {
            BinaryOperation::Index => INDEX_PRECEDENCE,
            BinaryOperation::Range => RANGE_PRECEDENCE,
            BinaryOperation::Concatenate => CONCATENATE_PRECEDENCE,
            BinaryOperation::Equate => EQUATE_PRECEDENCE,
            BinaryOperation::NotEquate => NOT_EQUATE_PRECEDENCE,
            BinaryOperation::And => AND_PRECEDENCE,
            BinaryOperation::Xor => XOR_PRECEDENCE,
            BinaryOperation::Or => OR_PRECEDENCE,
            BinaryOperation::Add => ADD_PRECEDENCE,
            BinaryOperation::Subtract => SUBTRACT_PRECEDENCE,
            BinaryOperation::Multiply => MULTIPLY_PRECEDENCE,
            BinaryOperation::Divide => DIVIDE_PRECEDENCE,
            BinaryOperation::Modulo => MODULO_PRECEDENCE,
            BinaryOperation::Alias => ALIAS_PRECEDENCE
        }
    }

    pub const fn operator(self) -> &'static str {
        match self {
            BinaryOperation::Index => "[]",
            BinaryOperation::Concatenate => "..",
            BinaryOperation::Alias => "||",
            BinaryOperation::And => "and",
            BinaryOperation::Or => "or",
            BinaryOperation::Xor => "xor",
            BinaryOperation::Equate => "==",
            BinaryOperation::NotEquate => "!=",
            BinaryOperation::Range => ":",
            BinaryOperation::Add => "+",
            BinaryOperation::Subtract => "-",
            BinaryOperation::Multiply => "*",
            BinaryOperation::Divide => "/",
            BinaryOperation::Modulo => "%"
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ParsedBinary<'a> {
    pub location: Coordinate,
    pub operation: BinaryOperation,
    pub lhs: ParsedExpression<'a>,
    pub rhs: ParsedExpression<'a>
}

impl ParsedBinary<'_> {
    pub fn clone_in(self, alloc: &Bump) -> ParsedBinary<'_> {
        ParsedBinary {
            location: self.location,
            operation: self.operation,
            lhs: self.lhs.clone_in(alloc),
            rhs: self.rhs.clone_in(alloc)
        }
    }
}

impl PartialEq for ParsedBinary<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.operation == other.operation && self.lhs == other.lhs && self.rhs == other.rhs
    }
}

impl Eq for ParsedBinary<'_> {}

impl Hash for ParsedBinary<'_> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.operation.hash(state);
        self.lhs.hash(state);
        self.rhs.hash(state);
    }
}

impl AstNode for ParsedBinary<'_> {
    type Context = lasso::Rodeo;

    fn location(self) -> Coordinate {
        self.location
    }

    fn to_doc<'a>(self, alloc: &'a Arena<'a>, context: &Self::Context) -> Doc<'a> {
        let prec = self.operation.precedence();
        if self.operation == BinaryOperation::Index {
            docs![
                alloc,
                self.lhs.to_doc_with_prec(alloc, prec, context),
                "[",
                self.rhs.to_doc(alloc, context),
                "]"
            ]
        } else if self.operation == BinaryOperation::Range {
            docs![
                alloc,
                self.lhs.to_doc_with_prec(alloc, prec, context),
                ":",
                self.rhs.to_doc_with_prec(alloc, prec + 1, context),
            ]
        } else {
            let o: &'static str = self.operation.operator();
            docs![
                alloc,
                self.lhs.to_doc_with_prec(alloc, prec, context),
                alloc.line(),
                o,
                " ",
                self.rhs.to_doc_with_prec(alloc, prec + 1, context),
            ]
            .group()
            .align()
        }
    }

    fn build_node(self, builder: &mut TreeBuilder, context: &Self::Context) {
        builder.begin_child(self.operation.to_string());
        self.lhs.build_node(builder, context);
        self.rhs.build_node(builder, context);
        builder.end_child();
    }
}
