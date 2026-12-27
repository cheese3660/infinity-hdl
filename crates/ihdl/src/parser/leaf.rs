use crate::{
    ast::leaf::{
        b_string::BString,
        conn_type::{ConnType, ConnectionType},
        direction::{Dir, Direction},
        ident::Ident,
        ihdl_path::IhdlPath,
        ihdl_string::IhdlString,
        nil::Nil,
        number::Number,
    },
    data::bitstring::BitString,
    lexer::TokenData,
    parser::{Extra, PInput, TokenStream},
};
use chumsky::{prelude::*, primitive::select};
use std::borrow::Cow;
use unescape_zero_copy::unescape_default;

/// Parses an `IDENT` leaf in the grammar, turning it into an interned string
///
///
/// ```no_compile
/// (* IDENT         := [a-zA-Z_][a-zA-Z0-9_]* *)
/// ```
pub fn ident<'src, 'ctx: 'src, 'ast: 'src>()
-> impl Parser<'src, TokenStream<'src>, Ident, Extra<'src, 'ctx, 'ast>> + Clone {
    select! { TokenData::Identifier(name) => name }
        .map_with(|name, e: &mut PInput| Ident::new(e.span(), e.state().intern(name)))
        .labelled("IDENT")
}

/// Parses a `BitString` leaf in the grammar, allocating it
///
/// ```no_compile
/// BitString := BINARY_STRING | OCTAL_STRING | HEX_STRING ;
/// (* BINARY_STRING := b'[01xX_]+' *)
/// (* OCTAL_STRING  := o'[0-7xX_]+' *)
/// (* HEX_STRING    := x'[0-9a-fA-FxX_]+' *)
/// ```
pub fn bstring<'src, 'ctx: 'src, 'ast: 'src>()
-> impl Parser<'src, TokenStream<'src>, BString<'ast>, Extra<'src, 'ctx, 'ast>> + Clone {
    select! {
        TokenData::BitString(bin) = e => {
            let e: &mut PInput = e;
            BitString::from_binary(bin, e.state().alloc)
        },
        TokenData::OctString(bin) = e => {
            let e: &mut PInput = e;
            BitString::from_octal(bin, e.state().alloc)
        },
        TokenData::HexString(bin) = e => {
            let e: &mut PInput = e;
            BitString::from_hex(bin, e.state().alloc)
        }
    }
    .validate(|x, e: &mut PInput, emitter| {
        if x.is_empty() {
            emitter.emit(Rich::custom(e.span(), "Found empty bit string"));
        }
        x
    })
    .map_with(|s, e: &mut PInput| BString::new(e.span(), s))
    .labelled("BitString")
}

/// Parses a `ConnectionType` in the grammar
///
/// ```no_compile
/// ConnectionType := (":=" | "=>");
/// ```
pub fn connty<'src, 'ctx: 'src, 'ast: 'src>()
-> impl Parser<'src, TokenStream<'src>, ConnectionType, Extra<'src, 'ctx, 'ast>> + Clone {
    select! {
        TokenData::Assign => ConnType::SingleNet,
        TokenData::ThickArrow => ConnType::MultiNet
    }
    .map_with(|t, e: &mut PInput| ConnectionType::new(e.span(), t))
    .labelled("ConnectionType")
}

/// Parses a `Direction` in the grammar
///
/// ```no_compile
/// Direction := 'in' | 'out' | 'inout' ;
/// ```
pub fn dir<'src, 'ctx: 'src, 'ast: 'src>()
-> impl Parser<'src, TokenStream<'src>, Direction, Extra<'src, 'ctx, 'ast>> + Clone {
    select! {
        TokenData::In => Dir::In,
        TokenData::Out => Dir::Out,
        TokenData::InOut => Dir::InOut,
    }
    .map_with(|t, e: &mut PInput| Direction::new(e.span(), t))
    .labelled("Direction")
}

/// Parses a `Path` in the grammar
///
/// ```no_compile
/// Path := Ident ('.' Ident)* ;
/// ```
pub fn path<'src, 'ctx: 'src, 'ast: 'src>()
-> impl Parser<'src, TokenStream<'src>, IhdlPath<'ast>, Extra<'src, 'ctx, 'ast>> + Clone {
    ident()
        .separated_by(just(TokenData::Dot))
        .at_least(1)
        .collect::<Vec<_>>()
        .map_with(|v, e: &mut PInput| {
            let slice = e.state().alloc_slice_iter(v);
            IhdlPath::new(e.span(), slice)
        })
        .labelled("Path")
}

/// Parses a `STRING` in the grammar
///
/// ```no_compile
/// (* STRING        := "([^"\\\n]|\\.)*" *)
/// ```
pub fn string<'src, 'ctx: 'src, 'ast: 'src>()
-> impl Parser<'src, TokenStream<'src>, IhdlString, Extra<'src, 'ctx, 'ast>> + Clone {
    select!(
        TokenData::CString(c) => (c, unescape_default(c))
    )
    .validate(|(raw, res), e: &mut PInput, emitter| {
        let span = e.span();
        let text = match res {
            Ok(unescaped) => unescaped,
            Err(err) => {
                emitter.emit(Rich::custom(span, err));
                Cow::Borrowed(raw)
            }
        };
        let interned = e.state().intern(text);
        IhdlString::new(span, interned)
    })
    .labelled("STRING")
}

/// Parses a `NIL` in the grammar
///
/// ```no_compile
/// (* NIL := '*' *)
/// ```
pub fn nil<'src, 'ctx: 'src, 'ast: 'src>()
-> impl Parser<'src, TokenStream<'src>, Nil, Extra<'src, 'ctx, 'ast>> + Clone {
    just(TokenData::Star)
        .ignored()
        .map_with(|_, e: &mut PInput| Nil::new(e.span()))
        .labelled("NIL")
}

/// Parses a `Number` in the grammar
///
/// ```no_compile
/// Number := ('+' | '-')? DECIMAL_NUMBER ;
/// (* DECIMAL_NUMBER := [0-9]+ *)
/// ```
pub fn number<'src, 'ctx: 'src, 'ast: 'src>()
-> impl Parser<'src, TokenStream<'src>, Number, Extra<'src, 'ctx, 'ast>> + Clone {
    fn apply_sign(mag: u128, negative: bool) -> Result<i128, <i128 as TryFrom<u128>>::Error> {
        if negative {
            if mag == (i128::MAX as u128) + 1 {
                Ok(i128::MIN)
            } else {
                i128::try_from(mag).map(|v| -v)
            }
        } else {
            i128::try_from(mag)
        }
    }

    just(TokenData::Plus)
        .to(false)
        .or(just(TokenData::Minus).to(true))
        .labelled("Sign")
        .or_not()
        .map(|x| x.unwrap_or(false))
        .then(
            select! {
                TokenData::Number(n) => n,
            }
            .labelled("DECIMAL_NUMBER")
        )
        .map(|(sign, digits)| apply_sign(digits, sign))
        .try_map_with(|v, e: &mut PInput| {
            let v = v.map_err(|err| Rich::custom(e.span(), err))?;
            Ok(Number::new(e.span(), v))
        })
        .labelled("Number")
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::{
        ast::AstNode,
        parser::{AssertText, PState, assert_ast, assert_rejects, parse, round_trip},
    };
    use bumpalo::Bump;
    use chumsky::extra::SimpleState;
    use lasso::Rodeo;

    #[test]
    pub fn ident_parses_correctly() {
        assert_ast!(ident(), "a", name, name: (str) == "a");
        assert_ast!(
            ident(),
            "some_longId3ntiFierW1th_numsAndUnderscores",
            name,
            name: (str) == "some_longId3ntiFierW1th_numsAndUnderscores"
        );
    }
    #[test]
    pub fn ident_round_trips_correctly() {
        round_trip!(@rodeo ident(), "some_longId3ntiFierW1th_numsAndUnderscores");
        round_trip!(@rodeo ident(), "some_other_name");
        round_trip!(@rodeo ident(), "some_other_name_2");
    }

    #[test]
    pub fn ident_rejects_invalid_idents() {
        assert_rejects!(ident(), "module", [("found 'module' expected IDENT", 0..6)]);
        assert_rejects!(ident(), "6", [("found '6' expected IDENT", 0..1)]);
        assert_rejects!(ident(), "", [("found end of input expected IDENT", 0..0)]);
    }

    #[test]
    pub fn binary_bitstring_parses_correctly() {
        assert_ast!(bstring(), "b'10_x'", b, b: (str) == "10x");
        assert_ast!(bstring(), "b'1111_0000_xxxx_1010_1111_0000_xxxx_1010_1111_0000_xxxx_1010_1111_0000_xxxx_1010_1111_0000_xxxx_1010_1111_0000_xxxx_1010_1111_0000_xxxx_1010_1111_0000_xxxx_1010_1111_0000_xxxx_1010'", b, b: (str) == "11110000xxxx101011110000xxxx101011110000xxxx101011110000xxxx101011110000xxxx101011110000xxxx101011110000xxxx101011110000xxxx101011110000xxxx1010");
    }

    #[test]
    pub fn octal_bitstring_parses_correctly() {
        assert_ast!(bstring(), "o'73x_'", b, b: (str) == "111011xxx");
    }

    #[test]
    pub fn hex_bitstring_parses_correctly() {
        assert_ast!(bstring(), "x'F3_X'", b, b: (str) == "11110011xxxx");
    }

    #[test]
    pub fn bitstrings_round_trip() {
        round_trip!(@none bstring(), "b'10_x'");
        round_trip!(@none bstring(), "b'1111_0000_xxxx_1010_1111_0000_xxxx_1010_1111_0000_xxxx_1010_1111_0000_xxxx_1010_1111_0000_xxxx_1010_1111_0000_xxxx_1010_1111_0000_xxxx_1010_1111_0000_xxxx_1010_1111_0000_xxxx_1010'");
        round_trip!(@none bstring(), "o'73x_'");
        round_trip!(@none bstring(), "x'F3_X'");
    }

    #[test]
    pub fn empty_bitstrings_are_rejected() {
        assert_rejects!(
            bstring(),
            "b''",
            [("found 'empty based string' expected BitString", 0..3)]
        );
        assert_rejects!(bstring(), "b'_'", [("Found empty bit string", 0..4)]);
        assert_rejects!(bstring(), "o'_'", [("Found empty bit string", 0..4)]);
        assert_rejects!(bstring(), "x'_'", [("Found empty bit string", 0..4)]);
    }

    #[test]
    pub fn invalid_based_strings_are_rejected() {
        assert_rejects!(
            bstring(),
            "b'12'",
            [("found 'invalid based string' expected BitString", 0..5)]
        );
    }

    #[test]
    pub fn connection_type_parses_correctly() {
        assert_ast!(
            connty(),
            ":=",
            b,
            b == ConnectionType::free(ConnType::SingleNet)
        );
        assert_ast!(
            connty(),
            "=>",
            b,
            b == ConnectionType::free(ConnType::MultiNet)
        );
    }

    #[test]
    pub fn connection_type_round_trips() {
        round_trip!(@none connty(), ":=");
        round_trip!(@none connty(), "=>");
    }

    #[test]
    pub fn direction_parses_correctly() {
        assert_ast!(dir(), "in", d, d == Direction::free(Dir::In));
        assert_ast!(dir(), "out", d, d == Direction::free(Dir::Out));
        assert_ast!(dir(), "inout", d, d == Direction::free(Dir::InOut));
    }

    #[test]
    pub fn direction_round_trips() {
        round_trip!(@none dir(), "inout");
        round_trip!(@none dir(), "in");
        round_trip!(@none dir(), "out");
    }

    #[test]
    pub fn path_parses_correctly() {
        assert_ast!(
            path(),
            "a.b.c.d.e",
            IhdlPath {
                terms: [a,b,c,d,e],
                ..
            },
            a: (str) == "a",
            b: (str) == "b",
            c: (str) == "c",
            d: (str) == "d",
            e: (str) == "e",
        );
    }

    #[test]
    pub fn path_round_trips() {
        round_trip!(@rodeo path(), "a.b.c.d.e");
    }

    #[test]
    pub fn bad_paths_rejected() {
        assert_rejects!(path(), "a.", [("found end of input expected IDENT")]);
        assert_rejects!(path(), ".a", [("found '.' expected Path")]);
        assert_rejects!(
            path(),
            "a..b",
            [("found '..' expected '.', or end of input", 1..3)]
        );
    }

    #[test]
    pub fn basic_string_parses_correctly() {
        assert_ast!(
            string(),
            "\"hi\"",
            s,
            s: (str) == "hi",
        );
    }

    #[test]
    pub fn c_style_escapes_parses_correctly() {
        assert_ast!(
            string(),
            "\"hello\\nworld\"",
            s,
            s: (str) == "hello\nworld",
        );
    }

    #[test]
    pub fn string_round_trips() {
        round_trip!(@rodeo string(), "\"hello\\nworld\"");
    }

    #[test]
    pub fn bad_escape_fails_to_parse() {
        assert_rejects!(
            string(),
            "\"\\i\"",
            [("unknown escape sequence starting with `i`", 0..4)]
        );
    }

    #[test]
    pub fn unterminated_string_fails_to_parse_with_useful_reason() {
        // When I wrote the lexer, it'd fail with 'unexpected character', it should give a more
        // useful reason

        // Test with EOF
        assert_rejects!(
            string(),
            "\"hi",
            [("found 'unterminated string literal' expected STRING")]
        );

        // And raw newline
        assert_rejects!(
            string(),
            "\"a\nb\"",
            [("found 'unterminated string literal' expected STRING", 0..2)]
        );
    }

    #[test]
    pub fn null_followed_by_octal_digit_round_trips() {
        // Rusts default escape_debug prints NUL as \0, which when followed by an octal digit
        // becomes \01, which when parsed by unescape_zero_copy becomes ASCII 1 (SOH)
        round_trip!(@rodeo string(), "\"\x001\"");
    }

    #[test]
    pub fn nil_parses_correctly() {
        assert_ast!(nil(), "*", s, s == Nil::free());
    }

    #[test]
    pub fn nil_round_trips() {
        round_trip!(@none nil(), "*");
    }

    #[test]
    pub fn number_parses_correctly() {
        assert_ast!(
            number(),
            "12431253235325",
            n,
            n == Number::free(12431253235325i128)
        );

        assert_ast!(
            number(),
            "-170141183460469231731687303715884105728",
            n,
            n == Number::free(i128::MIN)
        );

        assert_ast!(
            number(),
            "170141183460469231731687303715884105727",
            n,
            n == Number::free(i128::MAX)
        );
    }

    #[test]
    pub fn number_round_trips() {
        round_trip!(@none number(), "12431253235325");
        round_trip!(@none number(), "-170141183460469231731687303715884105728");
        round_trip!(@none number(), "170141183460469231731687303715884105727");
        round_trip!(@none number(), "+170141183460469231731687303715884105727");
    }

    #[test]
    pub fn bad_numbers_reject() {
        assert_rejects!(
            number(),
            "170141183460469231731687303715884105728",
            [("number too large to fit in target type")]
        );
        assert_rejects!(
            number(),
            "-170141183460469231731687303715884105729",
            [("number too large to fit in target type")]
        );
        assert_rejects!(
            number(),
            "-",
            [("found end of input expected DECIMAL_NUMBER")]
        );
        assert_rejects!(
            number(),
            "9999999999999999999999999999999999999999",
            [("found 'invalid integer' expected Number")]
        );
    }
}
