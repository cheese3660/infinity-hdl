use logos::{Lexer, Logos, Skip};
use std::{fmt, fmt::Formatter};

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
    EmptyBasedString,
    UnterminatedStringLiteral
}

impl fmt::Display for LexError {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnexpectedCharacter => write!(f, "unexpected character"),
            Self::UnterminatedComment => write!(f, "unterminated comment"),
            Self::InvalidInteger => write!(f, "invalid integer"),
            Self::InvalidBasedString => write!(f, "invalid based string"),
            Self::EmptyBasedString => write!(f, "empty based string"),
            Self::UnterminatedStringLiteral => write!(f, "unterminated string literal")
        }
    }
}

// Basically copy the sihdl lexer and upgrade it
#[derive(Logos, Clone, Debug, PartialEq, Copy)]
#[logos(error = LexError)]
#[logos(skip r"[ \t\r\n]+")]
#[logos(skip(r"/\*", skip_nested_comment))]
#[logos(skip(r"//[^\r\n]*", allow_greedy = true))]
pub enum TokenData<'src> {
    #[regex(r"[boxBOX]''", |_| LexError::EmptyBasedString)]
    #[regex(r"[boxBOX]'[^']+'", priority = 1, callback = |_| LexError::InvalidBasedString)]
    #[regex(r#""([^"\\\n]|\\.)*"#, priority = 1, callback = |_| LexError::UnterminatedStringLiteral)]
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
    #[token("const")]
    Const,
    #[token("process")]
    Process,
    #[token("not")]
    Not,
    #[token("buffer")]
    Buffer,
    #[token("and")]
    And,
    #[token("or")]
    Or,
    #[token("xor")]
    Xor,
    #[token("if")]
    If,
    #[token("else")]
    Else,
    #[token("number")]
    NumberType,
    #[token("range")]
    RangeType,
    #[token("reg")]
    Register,
    #[token("var")]
    Variable,
    #[token("match")]
    Match,
    #[token("default")]
    Default,
    #[token("for")]
    For,
    #[token(":")]
    Colon,
    #[token(":=")]
    Assign,
    #[token("=>")]
    ThickArrow,
    #[token("<-")]
    Update,
    #[token("=")]
    Set,
    #[token("[")]
    LBracket,
    #[token("]")]
    RBracket,
    #[token("(")]
    LParen,
    #[token(")")]
    RParen,
    #[token("{")]
    LBrace,
    #[token("}")]
    RBrace,
    #[token("<")]
    LTrig,
    #[token(">")]
    RTrig,
    #[token("*")]
    Star,
    #[token("+")]
    Plus,
    #[token("-")]
    Minus,
    #[token("/")]
    Slash,
    #[token("%")]
    Percent,
    #[token("..")]
    Concat,
    #[token("||")]
    Alias,
    #[token(",")]
    Comma,
    #[token(".")]
    Dot,
    #[token("==")]
    Equate,
    #[token("!=")]
    NotEquate,
    #[token("#")]
    Hash,
    #[regex(r"[0-9]+", |lex| lex.slice().parse().map_err(|_| LexError::InvalidInteger))]
    Number(u128),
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
    #[regex(r#""([^"\\\n]|\\.)*""#, |lex| {
        let s = lex.slice();
        &s[1..s.len() - 1]
    })]
    CString(&'src str),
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
            TokenData::ThickArrow => write!(f, "=>"),
            TokenData::LBracket => write!(f, "["),
            TokenData::RBracket => write!(f, "]"),
            TokenData::LParen => write!(f, "("),
            TokenData::RParen => write!(f, ")"),
            TokenData::LTrig => write!(f, "<"),
            TokenData::RTrig => write!(f, ">"),
            TokenData::Star => write!(f, "*"),
            TokenData::Concat => write!(f, ".."),
            TokenData::Alias => write!(f, "||"),
            TokenData::Comma => write!(f, ","),
            TokenData::Dot => write!(f, "."),
            TokenData::Number(n) => write!(f, "{n}"),
            TokenData::BitString(b) => write!(f, "binary<{b}>"),
            TokenData::OctString(o) => write!(f, "octal<{o}>"),
            TokenData::HexString(h) => write!(f, "hex<{h}>"),
            TokenData::Identifier(i) => write!(f, "ident<{i}>"),
            TokenData::Const => write!(f, "const"),
            TokenData::Process => write!(f, "process"),
            TokenData::Not => write!(f, "not"),
            TokenData::And => write!(f, "and"),
            TokenData::Or => write!(f, "or"),
            TokenData::Xor => write!(f, "xor"),
            TokenData::If => write!(f, "if"),
            TokenData::Else => write!(f, "else"),
            TokenData::NumberType => write!(f, "number"),
            TokenData::RangeType => write!(f, "range"),
            TokenData::Register => write!(f, "reg"),
            TokenData::Variable => write!(f, "var"),
            TokenData::Match => write!(f, "match"),
            TokenData::Default => write!(f, "default"),
            TokenData::For => write!(f, "for"),
            TokenData::Update => write!(f, "<-"),
            TokenData::Set => write!(f, "="),
            TokenData::LBrace => write!(f, "{{"),
            TokenData::RBrace => write!(f, "}}"),
            TokenData::Equate => write!(f, "=="),
            TokenData::NotEquate => write!(f, "!="),
            TokenData::Hash => write!(f, "#"),
            TokenData::Plus => write!(f, "+"),
            TokenData::Minus => write!(f, "-"),
            TokenData::Slash => write!(f, "/"),
            TokenData::Percent => write!(f, "%"),
            TokenData::Buffer => write!(f, "buffer"),
            TokenData::CString(c) => write!(f, "\"{c}\"")
        }
    }
}
