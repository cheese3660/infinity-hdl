use crate::{
    ast::{
        AstNode,
        Doc,
        expression::ParsedExpression,
    },
    clone_in::CloneIn,
    data::file::Coordinate,
    utilities::TreeBuilderExtensions,
};
use bumpalo::Bump;
use derive_where::derive_where;
use pretty::{Arena, DocAllocator, docs};
use ptree::TreeBuilder;
use strum::{AsRefStr, Display, IntoStaticStr};

/// The precedence of the `[]` operator
pub const INDEX_PRECEDENCE: u16 = 90;
/// The precedence of the `*` operator
pub const MULTIPLY_PRECEDENCE: u16 = 75;
/// The precedence of the `/` operator
pub const DIVIDE_PRECEDENCE: u16 = 75;
/// The precedence of the `%` operator
pub const MODULO_PRECEDENCE: u16 = 75;
/// The precedence of the `..` operator
pub const CONCATENATE_PRECEDENCE: u16 = 65;
/// The precedence of the `+` operator
pub const ADD_PRECEDENCE: u16 = 70;
/// The precedence of the `-` operator
pub const SUBTRACT_PRECEDENCE: u16 = 70;
/// The precedence of the `and` operator
pub const AND_PRECEDENCE: u16 = 40;
/// The precedence of the `xor` operator
pub const XOR_PRECEDENCE: u16 = 30;
/// The precedence of the `or` operator
pub const OR_PRECEDENCE: u16 = 28;
/// The precedence of the `==` operator
pub const EQUATE_PRECEDENCE: u16 = 25;
/// The precedence of the `!= operator
pub const NOT_EQUATE_PRECEDENCE: u16 = 25;
/// The precedence of the `||` operator
pub const ALIAS_PRECEDENCE: u16 = 20;
/// The precedence of the `:` operator
pub const RANGE_PRECEDENCE: u16 = 15;

/// Represents a parsed binary operation
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Display, AsRefStr, IntoStaticStr)]
#[strum(serialize_all = "PascalCase")]
pub enum ParsedBinaryOperation {
    /// The `[]` operation, written as `lhs[rhs]`, that slices/indexes `rhs`
    Index,
    /// The `..` operation, written as `lhs .. rhs` that concatenates rhs into the least significant
    /// part of `lhs`
    Concatenate,
    /// The `||` operation, written as `lhs || rhs` that ties the nets of `lhs` to the nets fo `rhs`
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

impl ParsedBinaryOperation {
    pub const fn precedence(self) -> u16 {
        match self {
            ParsedBinaryOperation::Index => INDEX_PRECEDENCE,
            ParsedBinaryOperation::Range => RANGE_PRECEDENCE,
            ParsedBinaryOperation::Concatenate => CONCATENATE_PRECEDENCE,
            ParsedBinaryOperation::Equate => EQUATE_PRECEDENCE,
            ParsedBinaryOperation::NotEquate => NOT_EQUATE_PRECEDENCE,
            ParsedBinaryOperation::And => AND_PRECEDENCE,
            ParsedBinaryOperation::Xor => XOR_PRECEDENCE,
            ParsedBinaryOperation::Or => OR_PRECEDENCE,
            ParsedBinaryOperation::Add => ADD_PRECEDENCE,
            ParsedBinaryOperation::Subtract => SUBTRACT_PRECEDENCE,
            ParsedBinaryOperation::Multiply => MULTIPLY_PRECEDENCE,
            ParsedBinaryOperation::Divide => DIVIDE_PRECEDENCE,
            ParsedBinaryOperation::Modulo => MODULO_PRECEDENCE,
            ParsedBinaryOperation::Alias => ALIAS_PRECEDENCE
        }
    }

    pub const fn operator(self) -> &'static str {
        match self {
            ParsedBinaryOperation::Index => "[]",
            ParsedBinaryOperation::Concatenate => "..",
            ParsedBinaryOperation::Alias => "||",
            ParsedBinaryOperation::And => "and",
            ParsedBinaryOperation::Or => "or",
            ParsedBinaryOperation::Xor => "xor",
            ParsedBinaryOperation::Equate => "==",
            ParsedBinaryOperation::NotEquate => "!=",
            ParsedBinaryOperation::Range => ":",
            ParsedBinaryOperation::Add => "+",
            ParsedBinaryOperation::Subtract => "-",
            ParsedBinaryOperation::Multiply => "*",
            ParsedBinaryOperation::Divide => "/",
            ParsedBinaryOperation::Modulo => "%"
        }
    }
}

/// Represents a binary expression as freshly parsed
#[derive(Debug, Clone, Copy)]
#[derive_where(PartialEq, Eq, Hash)]
pub struct ParsedBinary<'a> {
    #[derive_where(skip(EqHashOrd))]
    pub location: Coordinate,
    pub operation: ParsedBinaryOperation,
    pub lhs: ParsedExpression<'a>,
    pub rhs: ParsedExpression<'a>
}

impl CloneIn for ParsedBinary<'_> {
    type Cloned<'a> = ParsedBinary<'a>;

    fn clone_in(self, alloc: &Bump) -> ParsedBinary<'_> {
        ParsedBinary {
            location: self.location,
            operation: self.operation,
            lhs: self.lhs.clone_in(alloc),
            rhs: self.rhs.clone_in(alloc)
        }
    }
}

impl AstNode for ParsedBinary<'_> {
    type Context = lasso::Rodeo;

    fn location(self) -> Coordinate {
        self.location
    }

    fn to_doc<'a>(self, alloc: &'a Arena<'a>, context: &Self::Context) -> Doc<'a> {
        let prec = self.operation.precedence();
        if self.operation == ParsedBinaryOperation::Index {
            docs![
                alloc,
                self.lhs.to_doc_with_prec(alloc, prec, context),
                "[",
                self.rhs.to_doc(alloc, context),
                "]"
            ]
        } else if self.operation == ParsedBinaryOperation::Range {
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
        builder.begin(self.operation);
        self.lhs.build_node(builder, context);
        self.rhs.build_node(builder, context);
        builder.end_child();
    }
}
