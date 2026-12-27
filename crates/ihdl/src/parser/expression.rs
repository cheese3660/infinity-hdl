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
            binary,
            parse,
            reference,
            round_trip,
            ternary,
            unary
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

    macro_rules! assert_binary {
        ($source:expr, $op:ident) => {
            assert_ast!(
                expression(),
                $source,
                binary!($op, reference!(a), reference!(b)),
                a: (str) == "a",
                b: (str) == "b"
            )
        };
    }

    macro_rules! assert_groups {
        ($source:expr, $grouped:expr) => {{
            let alloc = Bump::new();
            let mut rodeo = Rodeo::new();
            let mut state = SimpleState(PState::new(&mut rodeo, &alloc));
            let parsed = parse(None, $source, &mut state, expression()).unwrap();
            let grouped = parse(None, $grouped, &mut state, expression()).unwrap();
            assert!(
                parsed == grouped,
                "{} did not group as {}, got {parsed:#?}",
                $source,
                $grouped
            );
        }};
    }

    #[test]
    pub fn binary_operators_parse_correctly() {
        assert_binary!("a[b]", Index);
        assert_binary!("a * b", Multiply);
        assert_binary!("a / b", Divide);
        assert_binary!("a % b", Modulo);
        assert_binary!("a + b", Add);
        assert_binary!("a - b", Subtract);
        assert_binary!("a .. b", Concatenate);
        assert_binary!("a and b", And);
        assert_binary!("a xor b", Xor);
        assert_binary!("a or b", Or);
        assert_binary!("a == b", Equate);
        assert_binary!("a != b", NotEquate);
        assert_binary!("a || b", Alias);
        assert_binary!("a : b", Range);
    }

    #[test]
    pub fn unary_operators_parse_correctly() {
        assert_ast!(
            expression(),
            "not a",
            unary!(Not, reference!(a)),
            a: (str) == "a"
        );
        assert_ast!(
            expression(),
            "buffer a",
            unary!(Buffer, reference!(a)),
            a: (str) == "a"
        );
    }

    #[test]
    pub fn ternaries_parse_correctly() {
        assert_ast!(
            expression(),
            "a if b else c",
            ternary!(reference!(a), reference!(b), reference!(c)),
            a: (str) == "a",
            b: (str) == "b",
            c: (str) == "c"
        );
        assert_ast!(
            expression(),
            "a if b",
            ternary!(reference!(a), reference!(b)),
            a: (str) == "a",
            b: (str) == "b"
        );
    }

    #[test]
    pub fn binary_operators_are_left_associative() {
        assert_ast!(
            expression(),
            "a - b - c",
            binary!(
                Subtract,
                binary!(Subtract, reference!(a), reference!(b)),
                reference!(c)
            ),
            a: (str) == "a",
            b: (str) == "b",
            c: (str) == "c"
        );

        assert_groups!("a[b][c]", "(a[b])[c]");
        assert_groups!("a / b * c % d", "((a / b) * c) % d");
        assert_groups!("a - b + c", "(a - b) + c");
        assert_groups!("a .. b .. c", "(a .. b) .. c");
        assert_groups!("a and b and c", "(a and b) and c");
        assert_groups!("a xor b xor c", "(a xor b) xor c");
        assert_groups!("a or b or c", "(a or b) or c");
        assert_groups!("a == b != c", "(a == b) != c");
        assert_groups!("a || b || c", "(a || b) || c");
        assert_groups!("a : b : c", "(a : b) : c");
    }

    #[test]
    pub fn tighter_operators_bind_first() {
        assert_groups!("not a[b]", "not (a[b])");
        assert_groups!("not a * b", "(not a) * b");
        assert_groups!("a * not b", "a * (not b)");
        assert_groups!("not buffer not a", "not (buffer (not a))");
        assert_groups!("a + b * c", "a + (b * c)");
        assert_groups!("a .. b + c", "a .. (b + c)");
        assert_groups!("a and b .. c", "a and (b .. c)");
        assert_groups!("a xor b and c", "a xor (b and c)");
        assert_groups!("a or b xor c", "a or (b xor c)");
        assert_groups!("a == b or c", "a == (b or c)");
        assert_groups!("a || b == c", "a || (b == c)");
        assert_groups!("a : b || c", "a : (b || c)");
        assert_groups!(
            "a : b if c : d else e : f",
            "(a : b) if (c : d) else (e : f)"
        );
    }

    #[test]
    pub fn ternaries_chain_through_else() {
        assert_groups!("a if b else c if d else e", "a if b else (c if d else e)");
        assert_groups!("a if b else c if d", "a if b else (c if d)");
    }

    #[test]
    pub fn signs_after_operands_are_operators() {
        assert_groups!("a-1", "a - 1");
        assert_groups!("a -1", "a - 1");
        assert_groups!("a+1", "a + 1");
        assert_groups!("a - -1", "a - (-1)");
        assert_groups!("a[n-1:0]", "a[(n - 1) : 0]");
    }

    #[test]
    pub fn stars_after_operators_are_nil() {
        assert_ast!(
            expression(),
            "* * *",
            binary!(
                Multiply,
                ParsedExpression::Primary(ParsedPrimary::Nil(_)),
                ParsedExpression::Primary(ParsedPrimary::Nil(_))
            )
        );
    }

    #[test]
    pub fn expressions_round_trip() {
        round_trip!(@rodeo expression(), "a[b]");
        round_trip!(@rodeo expression(), "a * b / c % d + e - f .. g");
        round_trip!(@rodeo expression(), "a and b xor c or d == e != f || g : h");
        round_trip!(@rodeo expression(), "not buffer a");
        round_trip!(@rodeo expression(), "a if b");
        round_trip!(@rodeo expression(), "a if b else c if d else e");
    }

    #[test]
    pub fn needed_parentheses_round_trip() {
        round_trip!(@rodeo expression(), "a - (b - c)");
        round_trip!(@rodeo expression(), "(a + b) * c");
        round_trip!(@rodeo expression(), "(a == b) and (c == d)");
        round_trip!(@rodeo expression(), "a : (b : c)");
        round_trip!(@rodeo expression(), "(not a)[b]");
        round_trip!(@rodeo expression(), "not (a and b)");
        round_trip!(@rodeo expression(), "(a .. b)[7:0]");
        round_trip!(@rodeo expression(), "(a if b else c)[d]");
        round_trip!(@rodeo expression(), "(a if b) if c else d");
        round_trip!(@rodeo expression(), "a if (b if c else d) else e");
        round_trip!(@rodeo expression(), "a if b else (c if d)");
    }

    #[test]
    pub fn expression_edge_cases_round_trip() {
        round_trip!(@rodeo expression(), "a - -1");
        round_trip!(@rodeo expression(), "-1 - 1");
        round_trip!(@rodeo expression(), "* * *");
        round_trip!(@rodeo expression(), "a[b if c else d]");
        round_trip!(@rodeo expression(), "((((a))))");
        round_trip!(
            @rodeo expression(),
            "some_very_long_name + (another_very_long_name - yet_another_very_long_name) if not \
             a_very_long_condition else the_last_very_long_name[another_very_long_name : 0]"
        );
    }

    #[test]
    pub fn incomplete_expressions_are_rejected() {
        assert_rejects!(
            expression(),
            "",
            [("found end of input expected expression", 0..0)]
        );
        assert_rejects!(
            expression(),
            "a +",
            [("found end of input expected 'not'", 3..3)]
        );
        assert_rejects!(
            expression(),
            "a == == b",
            [("found '==' expected 'not'", 5..7)]
        );
        assert_rejects!(
            expression(),
            "()",
            [("found ')' expected 'not'", 1..2)]
        );
        assert_rejects!(
            expression(),
            "a[]",
            [("found ']' expected 'not'", 2..3)]
        );
        assert_rejects!(
            expression(),
            "a if b else",
            [("found end of input expected 'not'", 11..11)]
        );
    }

    #[test]
    pub fn signs_do_not_apply_to_references() {
        assert_rejects!(
            expression(),
            "-a",
            [("found 'ident<a>' expected DECIMAL_NUMBER", 1..2)]
        );
    }

    #[test]
    pub fn misplaced_tokens_are_rejected() {
        assert_rejects!(
            expression(),
            "a b",
            [("found 'ident<b>'", 2..3)]
        );
        assert_rejects!(
            expression(),
            "(a",
            [("found end of input", 2..2)]
        );
        assert_rejects!(
            expression(),
            "a[b",
            [("found end of input", 3..3)]
        );
        assert_rejects!(
            expression(),
            "a if b if c",
            [("found 'if'", 7..9)]
        );
    }
}
