pub mod expression;
pub mod leaf;
pub mod types;

use crate::{
    data::{
        file::{Coordinate, FileId},
        string::StringId,
    },
    lexer::TokenData,
};
use bumpalo::Bump;
use chumsky::{
    Parser,
    error::Rich,
    extra,
    extra::SimpleState,
    input::{BoxedStream, Input, MapExtra, MappedInput, Stream},
};
use lasso::Rodeo;
use logos::Logos;

pub struct PState<'ctx, 'ast> {
    pub rodeo: &'ctx mut Rodeo,
    pub alloc: &'ast Bump
}

impl<'ctx, 'ast> PState<'ctx, 'ast> {
    pub const fn new(rodeo: &'ctx mut Rodeo, alloc: &'ast Bump) -> Self {
        Self { rodeo, alloc }
    }

    pub fn intern(&mut self, s: impl AsRef<str>) -> StringId {
        self.rodeo.get_or_intern(s)
    }

    pub fn alloc<T: Copy>(&self, value: T) -> &'ast T {
        self.alloc.alloc(value)
    }

    pub fn alloc_slice<T: Copy>(&self, values: &[T]) -> &'ast [T] {
        self.alloc.alloc_slice_copy(values)
    }

    pub fn alloc_slice_iter<I>(&self, values: I) -> &'ast [I::Item]
    where
        I: IntoIterator<Item: Copy>,
        I::IntoIter: ExactSizeIterator
    {
        self.alloc.alloc_slice_fill_iter(values)
    }
}

pub type ParserState<'ctx, 'ast> = SimpleState<PState<'ctx, 'ast>>;

type SpannedToken<'src> = (TokenData<'src>, Coordinate);
pub type TokenStream<'src> = MappedInput<
    TokenData<'src>,
    Coordinate,
    BoxedStream<'src, SpannedToken<'src>>,
    fn(SpannedToken<'src>) -> SpannedToken<'src>
>;

pub type Extra<'src, 'ctx, 'ast> =
    extra::Full<Rich<'src, TokenData<'src>, Coordinate>, ParserState<'ctx, 'ast>, ()>;

pub type PInput<'src, 'b, 'ctx, 'ast> =
    MapExtra<'src, 'b, TokenStream<'src>, Extra<'src, 'ctx, 'ast>>;

pub fn parse<'src, 'ctx: 'src, 'ast: 'src, T>(
    file: Option<FileId>,
    src: &'src str,
    state: &mut ParserState<'ctx, 'ast>,
    parser: impl Parser<'src, TokenStream<'src>, T, Extra<'src, 'ctx, 'ast>>
) -> Result<T, Vec<Rich<'static, String, Coordinate>>> {
    let len = src.len() as u32;
    let eoi = Coordinate {
        file,
        start: len,
        end: len
    };

    let tokens = TokenData::lexer(src).spanned().map(move |(token, range)| {
        (
            token.unwrap_or_else(TokenData::Error),
            Coordinate {
                file,
                start: range.start as u32,
                end: range.end as u32
            }
        )
    });

    let stream: TokenStream<'src> = Stream::from_iter(tokens)
        .boxed()
        .map(eoi, (|token| token) as fn(_) -> _);

    parser
        .parse_with_state(stream, state)
        .into_result()
        .map_err(|errors| {
            errors
                .into_iter()
                .map(|e| e.map_token(|token| token.to_string()).into_owned())
                .collect()
        })
}

#[cfg(test)]
macro_rules! round_trip {
    (@rodeo $parser:expr, $source:expr) => {
        $crate::parser::round_trip!(@impl $parser, $source, state => state.rodeo)
    };

    (@none $parser:expr, $source:expr) => {
        $crate::parser::round_trip!(@impl $parser, $source, state => &())
    };

    (@impl $parser:expr, $source:expr, $state:ident => $context:expr) => {{
        let alloc = ::bumpalo::Bump::new();
        let mut rodeo = ::lasso::Rodeo::new();
        let mut $state = ::chumsky::extra::SimpleState($crate::parser::PState::new(&mut rodeo, &alloc));
        let parsed = $crate::parser::parse(None, $source, &mut $state, $parser);
        let parsed = match parsed {
            Ok(parsed) => parsed,
            Err(e) => {
                eprintln!("Parsing failed, reasons:");
                for e in e {
                    eprintln!("{}", e);
                }
                eprintln!("\nOriginal source:\n{}\n", $source);
                panic!("Parsing failed");
            }
        };
        let rendered = &$crate::ast::AstNode::render(parsed, $context);
        let rted = $crate::parser::parse(None, rendered, &mut $state, $parser);
        let rted = match rted {
            Ok(rted) => rted,
            Err(e) => {
                eprintln!("Round trip parsing failed, reasons:");
                for e in e {
                    eprintln!("{}", e);
                }
                eprintln!("\nOriginal source:\n{}\n", $source);
                eprintln!("Round tripped source:\n{rendered}\n");
                panic!("Round trip parsing failed");
            }
        };
        if parsed != rted {
            eprintln!("Round trip does not match original");
            eprintln!("Original source:\n{}\n", $source);
            eprintln!("Round tripped source:\n{}\n", rendered);
            eprintln!("Original parse: {parsed:?}");
            eprintln!("Round tripped parse: {rted:?}");
            panic!("Round trip failed");
        }
    }};
}

#[cfg(test)]
macro_rules! assert_ast {
    ($parser:expr, $source:expr, $pattern:pat $(, $name:ident $(: ($conv:tt))? == $text:expr)* $(,)?) => {
        {
            let alloc = ::bumpalo::Bump::new();
            let mut rodeo = ::lasso::Rodeo::new();
            let mut state = ::chumsky::extra::SimpleState($crate::parser::PState::new(&mut rodeo, &alloc));
            let parsed = $crate::parser::parse(None, $source, &mut state, $parser);
            let parsed = match parsed {
                Ok(parsed) => parsed,
                Err(e) => {
                    eprintln!("Parsing failed, reasons:");
                    for e in e {
                        eprintln!("{}", e);
                    }
                    eprintln!("Original source:\n{}\n", $source);
                    panic!("Parsing failed");
                }
            };

            match parsed {
                $pattern => { $(
                    $crate::parser::assert_ast!(@assert $($conv,)? $name, $text, state.rodeo);

                )* }
                #[allow(unreachable_patterns, reason="Allows us to assert any possible AST")]
                other => panic!("expected {}, got {other:#?}", stringify!($pattern))
            }
        }
    };

    (@assert str, $name:ident, $val:expr, $rodeo:expr) => {
        {
            use $crate::parser::AssertText as _;
            assert_eq!($name.assert_text($rodeo), $val);
        }
    };

    (@assert $name:ident, $val:expr, $rodeo:expr) => {
        assert_eq!($name, $val)
    };
}

#[cfg(test)]
macro_rules! assert_rejects {
    ($parser:expr, $source:expr, [$(($message:expr $(, $start:literal.. $end:literal)?)),+ $(,)?]) => {{
        let alloc = ::bumpalo::Bump::new();
        let mut rodeo = ::lasso::Rodeo::new();
        let mut state = ::chumsky::extra::SimpleState($crate::parser::PState::new(&mut rodeo, &alloc));
        let parsed = $crate::parser::parse(None, $source, &mut state, $parser);
        let errs = match parsed {
            Err(errs) => errs,
            Ok(res) => {
                eprintln!("Parsing did not give error:\n");
                eprintln!("Original source:\n{}\n", $source);
                eprintln!("Parsed value {res:?}");
                panic!("Did not get error when expected");
            }
        };
        let mut errors: Vec<String> = Vec::new();
        let checks: Vec<(_, Option<u32>,Option<u32>)> = vec![$(
            $crate::parser::assert_rejects!(@tuple $message $(, $start..$end)?),
        )+];

        for (i,(err, (msg, start, end))) in errs.iter().cloned().zip(checks.iter().cloned()).enumerate() {
            let reason = err.reason().to_string();
            if !reason.starts_with(msg) {
                errors.push(format!("Error {i} reason: \"{reason}\" does not start with expected reason: \"{msg}\""))
            }
            if let (Some(start), Some(end)) = (start, end) {
                let span = err.span();
                if span.start != start {
                    errors.push(format!("Error {i} start: {} does not match expected start: {start}", span.start))
                }

                if span.end != end {
                    errors.push(format!("Error {i} end: {} does not match expected end: {end}", span.end))
                }
            }
        }
        if errs.len() != checks.len()
        {
            errors.push(format!("Got {} errors when expecting {}", errs.len(), checks.len()))
        }
        if !errors.is_empty() {

            eprintln!("Rejection failure, dumping errors:");
            for (i, err) in errs.iter().enumerate() {
                eprintln!("{i}: {err}");
            }
            eprintln!("\nOriginal source:\n{}\n", $source);
            eprintln!("\nReasons for failure:");
            for error in errors.into_iter() {
                eprintln!("{error}");
            }
            eprintln!("\n");

            panic!("assert_rejects did not pass!");
        }
    }};
    (@tuple $message:expr) => {
        ($message, None, None)
    };
    (@tuple $message:expr, $start:literal..$end:literal) => {
        ($message, Some($start), Some($end))
    }
}

#[cfg(test)]
macro_rules! reference {
    ($name:pat) => {
        $crate::ast::expression::ParsedExpression::Primary(
            $crate::ast::primary::ParsedPrimary::Reference($name)
        )
    };
}

#[cfg(test)]
macro_rules! unary {
    ($op:ident, $operand:pat) => {
        $crate::ast::expression::ParsedExpression::Unary($crate::ast::unary::ParsedUnary {
            operation: $crate::ast::unary::UnaryOperation::$op,
            operand: $operand,
            ..
        })
    };
}

#[cfg(test)]
macro_rules! binary {
    ($op:ident, $lhs:pat, $rhs:pat) => {
        $crate::ast::expression::ParsedExpression::Binary($crate::ast::binary::ParsedBinary {
            operation: $crate::ast::binary::ParsedBinaryOperation::$op,
            lhs: $lhs,
            rhs: $rhs,
            ..
        })
    };
}

#[cfg(test)]
macro_rules! ternary {
    ($on_true:pat, $condition:pat) => {
        $crate::parser::ternary!(@impl $on_true, $condition, None)
    };

    ($on_true:pat, $condition:pat, $on_false:pat) => {
        $crate::parser::ternary!(@impl $on_true, $condition, Some($on_false))
    };

    (@impl $on_true:pat, $condition:pat, $on_false:pat) => {
        $crate::ast::expression::ParsedExpression::Ternary($crate::ast::ternary::ParsedTernary {
            on_true: $on_true,
            condition: $condition,
            on_false: $on_false,
            ..
        })
    };
}

#[cfg(test)]
pub(crate) trait AssertText {
    fn assert_text(&self, rodeo: &Rodeo) -> String;
}

// #[cfg(test)]
// impl<T: AstNode<Context = Rodeo>> AssertText for T {
//     fn assert_text(&self, rodeo: &Rodeo) -> String {
//         self.render(rodeo)
//     }
// }

#[cfg(test)]
use crate::{ast::leaf::ihdl_string::IhdlString, data::bitstring::BitString};
#[cfg(test)]
impl AssertText for StringId {
    fn assert_text(&self, rodeo: &Rodeo) -> String {
        rodeo.resolve(self).to_owned()
    }
}

#[cfg(test)]
impl AssertText for BitString<'_> {
    fn assert_text(&self, _: &Rodeo) -> String {
        self.to_string()
    }
}

#[cfg(test)]
impl AssertText for IhdlString {
    fn assert_text(&self, rodeo: &Rodeo) -> String {
        rodeo.resolve(self).to_owned()
    }
}

#[cfg(test)]
pub(crate) use assert_ast;
#[cfg(test)]
pub(crate) use assert_rejects;
#[cfg(test)]
pub(crate) use binary;
#[cfg(test)]
pub(crate) use reference;
#[cfg(test)]
pub(crate) use round_trip;
#[cfg(test)]
pub(crate) use ternary;
#[cfg(test)]
pub(crate) use unary;
