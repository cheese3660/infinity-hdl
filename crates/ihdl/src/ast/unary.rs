use crate::{
    ast::{
        AstNode,
        Doc,
        expression::ParsedExpression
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

pub const NOT_PRECEDENCE: u16 = 85;
pub const BUFFER_PRECEDENCE: u16 = 85;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Display, AsRefStr, IntoStaticStr)]
#[strum(serialize_all = "PascalCase")]
pub enum UnaryOperation {
    Not,
    Buffer
}

impl UnaryOperation {
    pub const fn precedence(self) -> u16 {
        match self {
            Self::Not => NOT_PRECEDENCE,
            Self::Buffer => BUFFER_PRECEDENCE
        }
    }

    pub const fn operator(self) -> &'static str {
        match self {
            Self::Not => "not",
            Self::Buffer => "buffer"
        }
    }
}

#[derive(Debug, Clone, Copy)]
#[derive_where(PartialEq, Eq, Hash)]
pub struct ParsedUnary<'a> {
    #[derive_where(skip(EqHashOrd))]
    pub location: Coordinate,
    pub operation: UnaryOperation,
    pub operand: ParsedExpression<'a>
}

impl CloneIn for ParsedUnary<'_> {
    type Cloned<'a> = ParsedUnary<'a>;

    fn clone_in(self, alloc: &Bump) -> ParsedUnary<'_> {
        ParsedUnary {
            location: self.location,
            operation: self.operation,
            operand: self.operand.clone_in(alloc)
        }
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
        builder.begin(self.operation);
        self.operand.build_node(builder, context);
        builder.end_child();
    }
}

#[macro_export]
macro_rules! unary {
    ($($operation:ident)|+, $operand:pat) => {
        $crate::ast::expression::ParsedExpression::Unary(&$crate::ast::unary::ParsedUnary {
            operation: $($crate::ast::unary::UnaryOperation::$operation)|+,
            operand: $operand,
            ..
        })
    };

    ($operation:pat, $operand:pat) => {
        $crate::ast::expression::ParsedExpression::Unary(&$crate::ast::unary::ParsedUnary {
            operation: $operation,
            operand: $operand,
            ..
        })
    }
}
pub use unary;
