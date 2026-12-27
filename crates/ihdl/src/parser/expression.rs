use crate::{
    ast::primary::ParsedPrimary,
    parser::{
        Extra,
        TokenStream,
        leaf::{bstring, ident, nil, number, string},
    },
};
use chumsky::prelude::*;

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
