use crate::{
    ast::{
        expression::ParsedExpression,
        types::{
            base::{BaseParsedTy, ParsedBaseTypeTy},
            vector::ParsedVectorType,
        },
    },
    lexer::TokenData,
    parser::{Extra, PInput, TokenStream, expression::expression, leaf::ident},
};
use chumsky::prelude::*;

pub fn base_type<'src, 'ctx: 'src, 'ast: 'src>()
-> impl Parser<'src, TokenStream<'src>, BaseParsedTy, Extra<'src, 'ctx, 'ast>> + Clone {
    choice((
        ident().map(ParsedBaseTypeTy::Named),
        just(TokenData::Bit).to(ParsedBaseTypeTy::Bit),
        just(TokenData::RangeType).to(ParsedBaseTypeTy::Range),
        just(TokenData::NumberType).to(ParsedBaseTypeTy::Number)
    ))
    .map_with(|t, e: &mut PInput| BaseParsedTy::new(e.span(), t))
    .labelled("BaseType")
}

pub fn vector_type_impl<'src, 'ctx: 'src, 'ast: 'src>(
    expr: impl Parser<'src, TokenStream<'src>, ParsedExpression<'ast>, Extra<'src, 'ctx, 'ast>> + Clone
) -> impl Parser<'src, TokenStream<'src>, ParsedVectorType<'ast>, Extra<'src, 'ctx, 'ast>> + Clone {
    base_type()
        .then(
            expr.delimited_by(just(TokenData::LBracket), just(TokenData::RBracket))
                .labelled("Bounds")
        )
        .map_with(|(base, bounds), e: &mut PInput| ParsedVectorType {
            location: e.span(),
            base,
            bounds
        })
        .labelled("VectorType")
}

pub fn vector_type<'src, 'ctx: 'src, 'ast: 'src>()
-> impl Parser<'src, TokenStream<'src>, ParsedVectorType<'ast>, Extra<'src, 'ctx, 'ast>> + Clone {
    vector_type_impl(expression())
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::{
        ast::types::ParsedType,
        base_type,
        binary,
        number_literal,
        parser::{assert_ast, assert_rejects, round_trip},
        vector_type,
    };

    #[test]
    pub fn base_type_parses() {
        assert_ast!(
            base_type(),
            "e",
            base_type!(Named, e),
            e: (str) == "e"
        );
        assert_ast!(base_type(), "bit", base_type!(Bit));
        assert_ast!(base_type(), "range", base_type!(Range));
        assert_ast!(base_type(), "number", base_type!(Number));
    }

    #[test]
    pub fn base_type_round_trips() {
        round_trip!(@rodeo base_type(), "e");
        round_trip!(@rodeo base_type(), "bit");
        round_trip!(@rodeo base_type(), "range");
        round_trip!(@rodeo base_type(), "number");
    }

    #[test]
    pub fn vector_type_parses() {
        assert_ast!(
            vector_type().map(
                ParsedType::Vector // Map such that we can pattern match
            ),
            "bit[7:0]",
            vector_type!(
                base_type!(Bit),
                binary!(Range, number_literal!(7), number_literal!(0))
            ),
        );
    }

    #[test]
    pub fn vector_type_round_trips() {
        round_trip!(@rodeo vector_type(), "bit[7:0]");
    }

    #[test]
    pub fn unterminated_vectors_are_rejected() {
        assert_rejects!(
            vector_type(),
            "bit[7:0",
            [("found end of input expected", 7..7)]
        );
    }

    #[test]
    pub fn multidimensional_vectors_are_rejected() {
        assert_rejects!(
            vector_type(),
            "bit[7:0][31:0]",
            [("found '[' expected end of input", 8..9)]
        );
    }
}
