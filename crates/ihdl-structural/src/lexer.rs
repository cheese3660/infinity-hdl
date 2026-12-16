use ariadne::Span;
use logos::{Lexer, Logos, Skip};
use std::{
    fmt,
    fmt::{Display, Formatter},
    ops::Range,
    rc::Rc
};

fn skip_nested_comment<'src>(lex: &mut Lexer<'src, TokenData<'src>>) -> Result<Skip, LexError> {
    let mut depth = 1;
    let rem = lex.remainder();
    let bytes = rem.as_bytes();
    let mut i = 0;
    while i + 1 < bytes.len() {
        if &bytes[i..i + 2] == b"/*" {
            depth += 1;
            i += 2;
        } else if &bytes[i..i + 2] == b"*/" {
            depth -= 1;
            i += 2;
            if depth == 0 {
                lex.bump(i);
                return Ok(Skip);
            }
        } else {
            i += 1;
        }
    }
    lex.bump(rem.len());
    Err(LexError::UnterminatedComment)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LexError {
    #[default]
    UnexpectedCharacter,
    UnterminatedComment,
    InvalidInteger,
    InvalidBasedString,
    EmptyBasedString
}

impl fmt::Display for LexError {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            LexError::UnexpectedCharacter => write!(f, "unexpected character"),
            LexError::UnterminatedComment => write!(f, "unterminated comment"),
            LexError::InvalidInteger => write!(f, "invalid integer"),
            LexError::InvalidBasedString => write!(f, "invalid based string"),
            LexError::EmptyBasedString => write!(f, "empty based string")
        }
    }
}

#[derive(Logos, Clone, Debug, PartialEq, Copy)]
#[logos(error = LexError)]
#[logos(skip r"[ \t\r\n]+")]
#[logos(skip(r"/\*", skip_nested_comment))]
#[logos(skip(r"//[^\r\n]*", allow_greedy = true))]
pub enum TokenData<'src> {
    #[regex(r"[boxBOX]''", |_| LexError::EmptyBasedString)]
    #[regex(r"[boxBOX]'[^']+'", priority = 1, callback = |_| LexError::InvalidBasedString)]
    Error(LexError),
    #[token("module")]
    Module,
    #[token(";")]
    Semicolon,
    #[token("import")]
    Import,
    #[token("as")]
    As,
    #[token("port")]
    Port,
    #[token("signal")]
    Signal,
    #[token("bit")]
    Bit,
    #[token("in")]
    In,
    #[token("out")]
    Out,
    #[token("inout")]
    InOut,
    #[token(":")]
    Colon,
    #[token(":=")]
    Assign,
    #[token("=>")]
    Drive,
    #[token("[")]
    LBracket,
    #[token("]")]
    RBracket,
    #[token("(")]
    LParen,
    #[token(")")]
    RParen,
    #[token("<")]
    LTrig,
    #[token(">")]
    RTrig,
    #[token("*")]
    NoConnection,
    #[token("..")]
    Concat,
    #[token("||")]
    Alias,
    #[token(",")]
    Comma,
    #[token(".")]
    Dot,
    #[regex(r"[0-9]+", |lex| lex.slice().parse().map_err(|_| LexError::InvalidInteger))]
    Number(u16),
    #[regex(r"b'[01xX_]+'", |lex| {
        let s = lex.slice();
        &s[2..s.len() - 1]
    })]
    BitString(&'src str),
    #[regex(r"o'[0-7xX_]+'", |lex| {
        let s = lex.slice();
        &s[2..s.len() - 1]
    })]
    OctString(&'src str),
    #[regex(r"x'[0-9a-fA-FxX_]+'", |lex| {
        let s = lex.slice();
        &s[2..s.len() - 1]
    })]
    HexString(&'src str),
    #[regex(r"[a-zA-Z_][a-zA-Z0-9_]*")]
    Identifier(&'src str)
}

impl<'src> fmt::Display for TokenData<'src> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TokenData::Error(e) => write!(f, "{e}"),
            TokenData::Module => write!(f, "module"),
            TokenData::Semicolon => write!(f, ";"),
            TokenData::Import => write!(f, "import"),
            TokenData::As => write!(f, "as"),
            TokenData::Port => write!(f, "port"),
            TokenData::Signal => write!(f, "signal"),
            TokenData::Bit => write!(f, "bit"),
            TokenData::In => write!(f, "in"),
            TokenData::Out => write!(f, "out"),
            TokenData::InOut => write!(f, "inout"),
            TokenData::Colon => write!(f, ":"),
            TokenData::Assign => write!(f, ":="),
            TokenData::Drive => write!(f, "=>"),
            TokenData::LBracket => write!(f, "["),
            TokenData::RBracket => write!(f, "]"),
            TokenData::LParen => write!(f, "("),
            TokenData::RParen => write!(f, ")"),
            TokenData::LTrig => write!(f, "<"),
            TokenData::RTrig => write!(f, ">"),
            TokenData::NoConnection => write!(f, "*"),
            TokenData::Concat => write!(f, ".."),
            TokenData::Alias => write!(f, "||"),
            TokenData::Comma => write!(f, ","),
            TokenData::Dot => write!(f, "."),
            TokenData::Number(n) => write!(f, "{n}"),
            TokenData::BitString(b) => write!(f, "binary<{b}>"),
            TokenData::OctString(o) => write!(f, "octal<{o}>"),
            TokenData::HexString(h) => write!(f, "hex<{h}>"),
            TokenData::Identifier(i) => write!(f, "ident<{i}>")
        }
    }
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Coordinate {
    pub filename: Rc<str>,
    pub start: usize,
    pub length: usize
}

impl Display for Coordinate {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}", self.filename, self.start)
    }
}

impl Span for Coordinate {
    type SourceId = Rc<str>;

    fn source(&self) -> &Self::SourceId {
        &self.filename
    }

    fn start(&self) -> usize {
        self.start
    }

    fn end(&self) -> usize {
        self.length + self.start
    }
}

impl chumsky::span::Span for Coordinate {
    type Context = Rc<str>;
    type Offset = usize;

    fn new(context: Self::Context, range: Range<Self::Offset>) -> Self {
        Self {
            filename: context,
            start: range.start,
            length: range.end.saturating_sub(range.start)
        }
    }

    fn context(&self) -> Self::Context {
        self.filename.clone()
    }

    fn start(&self) -> Self::Offset {
        self.start
    }

    fn end(&self) -> Self::Offset {
        self.length + self.start
    }
}

#[derive(Debug, PartialEq, Clone)]
pub struct Token<'src> {
    pub coordinate: Coordinate,
    pub data: TokenData<'src>
}
