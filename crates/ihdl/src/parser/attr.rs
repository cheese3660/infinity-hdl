use crate::{
    ast::{
        AstNode,
        attribute::{ParsedAttribute, ParsedAttributed},
    },
    lexer::TokenData,
    parser::{Extra, PInput, TokenStream, expression::expression, leaf::ident},
};
use chumsky::prelude::*;
use std::hash::Hash;

pub fn attribute<'src, 'ctx: 'src, 'ast: 'src>()
-> impl Parser<'src, TokenStream<'src>, ParsedAttribute<'ast>, Extra<'src, 'ctx, 'ast>> + Clone {
    ident()
        .then(
            expression()
                .separated_by(just(TokenData::Comma))
                .allow_trailing()
                .collect::<Vec<_>>()
                .delimited_by(just(TokenData::LParen), just(TokenData::RParen))
                .or_not()
                .map(Option::unwrap_or_default)
                .labelled("Attribute Arguments")
        )
        .labelled("Attribute")
        .map_with(|(name, args), e: &mut PInput| ParsedAttribute {
            location: e.span(),
            name,
            args: e.state().alloc_slice(&args)
        })
}

pub fn attributes<'src, 'ctx: 'src, 'ast: 'src>()
-> impl Parser<'src, TokenStream<'src>, &'ast [ParsedAttribute<'ast>], Extra<'src, 'ctx, 'ast>> + Clone
{
    just(TokenData::Hash)
        .ignore_then(
            attribute()
                .separated_by(just(TokenData::Comma))
                .allow_trailing()
                .collect::<Vec<_>>()
                .delimited_by(just(TokenData::LBracket), just(TokenData::RBracket))
        )
        .labelled("Attributes")
        .repeated()
        .collect::<Vec<_>>()
        .map_with(|x, e: &mut PInput| {
            e.state()
                .alloc_slice(&x.into_iter().flatten().collect::<Vec<_>>())
        })
}

pub fn attributed<'src, 'ctx: 'src, 'ast: 'src, T: PartialEq + Eq + Hash + Copy + AstNode>(
    s: impl Parser<'src, TokenStream<'src>, T, Extra<'src, 'ctx, 'ast>> + Clone + 'src
) -> impl Parser<'src, TokenStream<'src>, ParsedAttributed<'ast, T>, Extra<'src, 'ctx, 'ast>> + Clone
{
    attributes()
        .then(s)
        .map_with(|(attrs, original), e: &mut PInput| ParsedAttributed {
            location: e.span(),
            attrs,
            original
        })
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::{
        attribute,
        attributed,
        ident,
        number_literal,
        parser::{assert_ast, assert_rejects, round_trip},
        reference,
    };

    #[test]
    pub fn attribute_parses_correctly() {
        assert_ast!(attribute(), "hello", attribute!(hello, []), hello: (str) == "hello");
        assert_ast!(attribute(), "left(-1)", attribute!(left, [number_literal!(-1)]), left: (str) == "left");
        // Test a trailing comma
        assert_ast!(attribute(), "left(-1,)", attribute!(left, [number_literal!(-1)]), left: (str) == "left");
    }

    #[test]
    pub fn attribute_round_trips() {
        round_trip!(@rodeo attribute(), "hello");
        round_trip!(@rodeo attribute(), "left(-1)");
    }

    #[test]
    pub fn attribute_rejects_stray_commas() {
        assert_rejects!(attribute(), "hello(,)", [("found ','", 6..7)]);
        assert_rejects!(attribute(), "hello(a,,b)", [("found ','", 8..9)]);
    }

    #[test]
    pub fn attribute_rejects_unterminated_arguments() {
        assert_rejects!(attribute(), "hello(a", [("found end of input", 7..7)]);
    }

    #[test]
    pub fn attribute_rejects_missing_comma() {
        assert_rejects!(attribute(), "hello(a b)", [("found 'ident<b>'", 8..9)]);
    }

    #[test]
    pub fn attribute_set_parses_correctly() {
        assert_ast!(
            attributes(),
            "#[a,b(test),c(test2, test3)]",
            [attribute!(a, []), attribute!(b, [reference!(test)]), attribute!(c, [reference!(test2), reference!(test3)])],
            a: (str) == "a",
            b: (str) == "b",
            c: (str) == "c",
            test: (str) == "test",
            test2: (str) == "test2",
            test3: (str) == "test3"
        );

        // An attribute set can be split over multiple lines
        assert_ast!(
            attributes(),
            "#[a,b(test)]\n#[c(test2, test3)]",
            [attribute!(a, []), attribute!(b, [reference!(test)]), attribute!(c, [reference!(test2), reference!(test3)])],
            a: (str) == "a",
            b: (str) == "b",
            c: (str) == "c",
            test: (str) == "test",
            test2: (str) == "test2",
            test3: (str) == "test3"
        );
    }

    #[test]
    pub fn attribute_set_rejects_missing_comma() {
        assert_rejects!(attributes(), "#[a b]", [("found 'ident<b>'", 4..5)]);
    }

    #[test]
    pub fn attribute_set_rejects_missing_terminator() {
        assert_rejects!(attributes(), "#[a", [("found end of input", 3..3)]);
    }

    #[test]
    pub fn attribute_set_rejects_stray_commas() {
        assert_rejects!(attributes(), "#[,]", [("found ','", 2..3)]);
        assert_rejects!(attributes(), "#[a,,b]", [("found ','", 4..5)]);
    }

    #[test]
    pub fn attributed_parses_correctly() {
        assert_ast!(
            attributed(ident()),
            "#[a,b(test),c(test2, test3)] x",
            attributed!([attribute!(a, []), attribute!(b, [reference!(test)]), attribute!(c, [reference!(test2), reference!(test3)])], ident!(x)),
            a: (str) == "a",
            b: (str) == "b",
            c: (str) == "c",
            test: (str) == "test",
            test2: (str) == "test2",
            test3: (str) == "test3",
            x: (str) == "x",
        );

        // An attribute set can be split over multiple lines, and trailing commas
        assert_ast!(
            attributed(ident()),
            "#[a,b(test)]\n#[c(test2, test3),] x",
            attributed!([attribute!(a, []), attribute!(b, [reference!(test)]), attribute!(c, [reference!(test2), reference!(test3)])], ident!(x)),
            a: (str) == "a",
            b: (str) == "b",
            c: (str) == "c",
            test: (str) == "test",
            test2: (str) == "test2",
            test3: (str) == "test3",
            x: (str) == "x",
        );

        assert_ast!(
            attributed(ident()),
            "x",
            attributed!([], ident!(x)),
            x: (str) == "x",
        );

        assert_ast!(
            attributed(ident()),
            "#[] x",
            attributed!([], ident!(x)),
            x: (str) == "x",
        );
    }

    #[test]
    pub fn attributed_round_trips_properly() {
        round_trip!(@rodeo attributed(ident()), "#[a,b(test),c(test2, test3)] x");
        round_trip!(@rodeo attributed(ident()), "#[a,b(test)]\n#[c(test2, test3)] x");
    }

    #[test]
    pub fn long_lists_round_trip() {
        round_trip!(
            @rodeo attribute(),
            "some_attribute(a_very_long_argument_name, another_very_long_argument_name, \
             yet_another_very_long_argument_name, the_last_very_long_argument_name)"
        );
        round_trip!(
            @rodeo attributed(ident()),
            "#[a_very_long_attribute_name, another_very_long_attribute_name(some_argument), \
             yet_another_very_long_attribute_name, the_last_very_long_attribute_name] x"
        );
    }
}
