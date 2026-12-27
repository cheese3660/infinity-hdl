use crate::{
    ast::{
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
            ParsedBinary,
            ParsedBinaryOperation,
            RANGE_PRECEDENCE,
            SUBTRACT_PRECEDENCE,
            XOR_PRECEDENCE,
        },
        expression::ParsedExpression,
        primary::ParsedPrimary,
        ternary::ParsedTernary,
        unary::{BUFFER_PRECEDENCE, NOT_PRECEDENCE, ParsedUnary, UnaryOperation},
    },
    lexer::TokenData,
    parser::{
        Extra,
        PInput,
        TokenStream,
        leaf::{bstring, ident, nil, number, string},
    },
};
use chumsky::{
    pratt::{infix, left, postfix, prefix},
    prelude::*
};

/// Parses a `Primary` in the grammar
///
/// ```no_compile
/// Primary := Ident
///         |  Number
///         |  BitString
///         |  STRING
///         |  '*'
///         ;
/// ```
pub fn primary<'src, 'ctx: 'src, 'ast: 'src>()
-> impl Parser<'src, TokenStream<'src>, ParsedPrimary<'ast>, Extra<'src, 'ctx, 'ast>> + Clone {
    choice((
        ident().map(ParsedPrimary::Reference),
        number().map(ParsedPrimary::Number),
        bstring().map(ParsedPrimary::BitString),
        string().map(ParsedPrimary::String),
        nil().map(ParsedPrimary::Nil)
    ))
    .labelled("Primary")
}

// A simple helper function for creating a binary expression
fn create_binary<'src, 'ctx: 'src, 'ast: 'src>(
    lhs: ParsedExpression<'ast>,
    operation: ParsedBinaryOperation,
    rhs: ParsedExpression<'ast>,
    extra: &mut PInput<'src, '_, 'ctx, 'ast>
) -> ParsedExpression<'ast> {
    let location = extra.span();
    ParsedExpression::Binary(extra.state().alloc(ParsedBinary {
        location,
        operation,
        lhs,
        rhs
    }))
}

// Similar for creating unary expressions
fn create_unary<'src, 'ctx: 'src, 'ast: 'src>(
    operation: UnaryOperation,
    operand: ParsedExpression<'ast>,
    extra: &mut PInput<'src, '_, 'ctx, 'ast>
) -> ParsedExpression<'ast> {
    let location = extra.span();
    ParsedExpression::Unary(extra.state().alloc(ParsedUnary {
        location,
        operation,
        operand
    }))
}

/// Parses a `PrattExpression` in the grammar
///
/// ```no_compile
/// (* Alternatives are listed from tightest to loosest binding. Operators in the same alternative share a precedence. *)
/// (* Infix operators are left-associative. *)
/// PrattExpression := Primary
///                 |  '(' Expression ')'
///                 |  PrattExpression '[' Expression ']'                     (* index, postfix *)
///                 |  PrattExpression 'as' Type                              (* cast, postfix *)
///                 |  ('not' | 'buffer') PrattExpression
///                 |  PrattExpression ('*' | '/' | '%') PrattExpression
///                 |  PrattExpression ('+' | '-') PrattExpression
///                 |  PrattExpression '..' PrattExpression                   (* concat *)
///                 |  PrattExpression 'and' PrattExpression
///                 |  PrattExpression 'xor' PrattExpression
///                 |  PrattExpression 'or' PrattExpression
///                 |  PrattExpression ('==' | '!=') PrattExpression
///                 |  PrattExpression '||' PrattExpression                   (* alias *)
///                 |  PrattExpression ':' PrattExpression                    (* range *)
///                 ;
/// ```
pub fn expression<'src, 'ctx: 'src, 'ast: 'src>()
-> impl Parser<'src, TokenStream<'src>, ParsedExpression<'ast>, Extra<'src, 'ctx, 'ast>> + Clone {
    recursive(|expr| {
        let atom = choice((
            primary().map(ParsedExpression::Primary),
            expr.clone()
                .delimited_by(just(TokenData::LParen), just(TokenData::RParen))
        ));

        let pratt_expr = atom.pratt((
            postfix(
                INDEX_PRECEDENCE,
                expr.clone()
                    .delimited_by(just(TokenData::LBracket), just(TokenData::RBracket)),
                |lhs, rhs, extra: &mut PInput| {
                    let location = extra.span();
                    ParsedExpression::Binary(extra.state().alloc(ParsedBinary {
                        location,
                        operation: ParsedBinaryOperation::Index,
                        lhs,
                        rhs
                    }))
                }
            ),
            prefix(
                NOT_PRECEDENCE,
                just(TokenData::Not).to(UnaryOperation::Not),
                create_unary
            ),
            prefix(
                BUFFER_PRECEDENCE,
                just(TokenData::Buffer).to(UnaryOperation::Buffer),
                create_unary
            ),
            infix(
                left(CONCATENATE_PRECEDENCE),
                just(TokenData::Concat).to(ParsedBinaryOperation::Concatenate),
                create_binary
            ),
            infix(
                left(ALIAS_PRECEDENCE),
                just(TokenData::Alias).to(ParsedBinaryOperation::Alias),
                create_binary
            ),
            infix(
                left(AND_PRECEDENCE),
                just(TokenData::And).to(ParsedBinaryOperation::And),
                create_binary
            ),
            infix(
                left(OR_PRECEDENCE),
                just(TokenData::Or).to(ParsedBinaryOperation::Or),
                create_binary
            ),
            infix(
                left(XOR_PRECEDENCE),
                just(TokenData::Xor).to(ParsedBinaryOperation::Xor),
                create_binary
            ),
            infix(
                left(EQUATE_PRECEDENCE),
                just(TokenData::Equate).to(ParsedBinaryOperation::Equate),
                create_binary
            ),
            infix(
                left(NOT_EQUATE_PRECEDENCE),
                just(TokenData::NotEquate).to(ParsedBinaryOperation::NotEquate),
                create_binary
            ),
            infix(
                left(RANGE_PRECEDENCE),
                just(TokenData::Concat).to(ParsedBinaryOperation::Range),
                create_binary
            ),
            infix(
                left(ADD_PRECEDENCE),
                just(TokenData::Plus).to(ParsedBinaryOperation::Add),
                create_binary
            ),
            infix(
                left(SUBTRACT_PRECEDENCE),
                just(TokenData::Minus).to(ParsedBinaryOperation::Subtract),
                create_binary
            ),
            infix(
                left(MULTIPLY_PRECEDENCE),
                just(TokenData::Star).to(ParsedBinaryOperation::Multiply),
                create_binary
            ),
            infix(
                left(DIVIDE_PRECEDENCE),
                just(TokenData::Slash).to(ParsedBinaryOperation::Divide),
                create_binary
            ),
            infix(
                left(MODULO_PRECEDENCE),
                just(TokenData::Percent).to(ParsedBinaryOperation::Modulo),
                create_binary
            ) // TODO: Casts
        ));

        pratt_expr
            .clone()
            .then(
                just(TokenData::If)
                    .ignore_then(pratt_expr)
                    .then(just(TokenData::Else).ignore_then(expr.clone()).or_not())
                    .or_not()
            )
            .map_with(|(on_true, tail), extra| match tail {
                Some((condition, on_false)) => {
                    let location = extra.span();
                    ParsedExpression::Ternary(extra.state().alloc(ParsedTernary {
                        location,
                        on_true,
                        condition,
                        on_false
                    }))
                }
                None => on_true
            })
    })
    .labelled("expression")
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::{
        ast::{AstNode, leaf::number::Number},
        parser::{
            AssertText,
            Bump,
            PState,
            Rodeo,
            SimpleState,
            assert_ast,
            assert_rejects,
            parse,
            round_trip
}
};

    #[test]
    pub fn primaries_parse_as_they_are() {
        assert_ast!(primary(), "hi", ParsedPrimary::Reference(a), a: (str) == "hi");
        assert_ast!(
            primary(),
            "69",
            ParsedPrimary::Number(Number { value: 69, .. })
        );
        assert_ast!(primary(), "b'10x'", ParsedPrimary::BitString(bs), bs: (str) == "10x");
        assert_ast!(primary(), "\"hi\"", ParsedPrimary::String(s), s: (str) == "hi");
        assert_ast!(primary(), "*", ParsedPrimary::Nil(_));
    }

    #[test]
    pub fn primaries_round_trip() {
        round_trip!(@rodeo primary(), "hi");
        round_trip!(@rodeo primary(), "69");
        round_trip!(@rodeo primary(), "b'10x'");
        round_trip!(@rodeo primary(), "\"hi\"");
        round_trip!(@rodeo primary(), "*");
    }

    #[test]
    pub fn non_primaries_are_rejected() {
        assert_rejects!(primary(), "", [("found end of input expected Primary")]);
        assert_rejects!(
            primary(),
            "module",
            [("found 'module' expected Primary", 0..6)]
        );
    }
}
