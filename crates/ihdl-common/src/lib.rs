use ariadne::{
    Cache,
    Color,
    Config,
    IndexType,
    Label,
    Report,
    ReportBuilder,
    ReportKind,
    Source,
    Span,
};
use smallbitvec::SmallBitVec;
use std::{
    collections::HashMap,
    fmt,
    fmt::{Debug, Display, Formatter},
    fs,
    io,
    ops::{Deref, Range},
    rc::Rc
};

pub mod ast;
pub mod lexer;
pub mod parser;
pub mod pretty;
pub mod ptree;
pub mod structural;
pub mod utility;

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Coordinate {
    pub filename: Rc<str>,
    pub start: usize,
    pub length: usize
}

thread_local! {
    static SYNTHETIC_FILENAME: Rc<str> = Rc::from("<synthetic>");
}

impl Default for Coordinate {
    fn default() -> Self {
        Self {
            filename: SYNTHETIC_FILENAME.with(Rc::clone),
            start: 0,
            length: 0
        }
    }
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

impl Coordinate {
    pub fn union(&self, other: &Coordinate) -> Coordinate {
        Coordinate {
            filename: self.filename.clone(),
            start: self.start.min(other.start),
            length: self.end().max(other.end()) - self.start.min(other.start)
        }
    }
    pub fn create_error(
        &self,
        message: impl Into<String>,
        addendums: impl IntoIterator<Item = Label<Coordinate>>
    ) -> Report<Coordinate> {
        let mut builder = self.start_error(message);
        for item in addendums.into_iter() {
            builder = builder.with_label(item);
        }
        builder.finish()
    }

    pub fn start_error(&self, message: impl Into<String>) -> ReportBuilder<Coordinate> {
        Report::build(ReportKind::Error, self.clone())
            .with_config(Config::new().with_index_type(IndexType::Byte))
            .with_message(message.into())
    }

    pub fn error_addendum(&self, message: impl Into<String>, order: i32) -> Label<Coordinate> {
        Label::new(self.clone())
            .with_message(message.into())
            .with_color(Color::Red)
            .with_order(order)
    }

    pub fn note_addendum(&self, message: impl Into<String>, order: i32) -> Label<Coordinate> {
        Label::new(self.clone())
            .with_message(message.into())
            .with_color(Color::Cyan)
            .with_order(order)
    }
}

// Now let's do a very simple macro
#[macro_export]
macro_rules! get_error {
    (
        $c:expr => $message:literal
        $(, $($c2:expr => $kind:ident($($args2:tt)+)),+ $(,)?)?
    ) => {
        $crate::get_error!(
            $c => ($message)
            $(, $($c2 => $kind($($args2)+)),+)?
        )
    };

    (
        $c:expr => ($($args:tt)+)
        $(, $($c2:expr => $kind:ident($($args2:tt)+)),+ $(,)?)?
    ) => {{
        let mut idx = 0i32;
        $crate::Coordinate::create_error(
            &($c),
            ::std::format!($($args)+),
            [$(
                $(
                    {
                        let current = idx;
                        idx += 1;
                        $crate::get_error!(@item current, &($c2), $kind, $($args2)+)
                    }
                ),+
            )?],
        )
    }};

    (@item $idx:expr, $c:expr, error, $($args:tt)+) => {
        $crate::Coordinate::error_addendum($c, ::std::format!($($args)+), $idx)
    };

    (@item $idx:expr, $c:expr, note, $($args:tt)+) => {
        $crate::Coordinate::note_addendum($c, ::std::format!($($args)+), $idx)
    };
}

pub struct Located<T> {
    pub coordinate: Coordinate,
    pub value: T
}

impl<T> Located<T> {
    pub fn new(coordinate: Coordinate, value: T) -> Self {
        Self { coordinate, value }
    }
}

pub trait Locatable {
    fn location(&self) -> Coordinate {
        Coordinate::default()
    }
}

impl<T> Locatable for Located<T> {
    fn location(&self) -> Coordinate {
        self.coordinate.clone()
    }
}

impl<T: Debug> Debug for Located<T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_struct("Located")
            .field("coordinate", &self.coordinate)
            .field("value", &self.value)
            .finish()
    }
}

impl<T: Display> Display for Located<T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        Display::fmt(&self.value, f)
    }
}

impl<T: Clone> Clone for Located<T> {
    fn clone(&self) -> Self {
        Self {
            coordinate: self.coordinate.clone(),
            value: self.value.clone()
        }
    }
}

impl<T: PartialEq> PartialEq for Located<T> {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value
    }
}

impl<T> Deref for Located<T> {
    type Target = T;
    fn deref(&self) -> &Self::Target {
        &self.value
    }
}

pub trait Synthetic: Sized {
    fn synth(self) -> Located<Self> {
        Located::new(Coordinate::default(), self)
    }

    fn at(self, span: &Coordinate) -> Located<Self> {
        Located::new(span.clone(), self)
    }
}

impl<T> Synthetic for T {}

pub struct HybridCache {
    files: HashMap<Rc<str>, Source<String>>
}

impl Default for HybridCache {
    fn default() -> Self {
        let mut files = HashMap::new();
        files.insert(
            SYNTHETIC_FILENAME.with(Rc::clone),
            Source::from("".to_owned())
        );
        Self { files }
    }
}

impl HybridCache {
    pub fn insert(&mut self, id: Rc<str>, src: impl Into<String>) {
        self.files.insert(id, Source::from(src.into()));
    }
}

impl Cache<Rc<str>> for HybridCache {
    type Storage = String;

    fn fetch(&mut self, id: &Rc<str>) -> Result<&Source<Self::Storage>, impl Debug> {
        use std::collections::hash_map::Entry;
        match self.files.entry(Rc::clone(id)) {
            Entry::Occupied(entry) => Ok(entry.into_mut()),
            Entry::Vacant(entry) => {
                let contents = fs::read_to_string(&**id)?;
                Ok::<_, io::Error>(entry.insert(Source::from(contents)))
            }
        }
    }

    fn display<'a>(&self, id: &'a Rc<str>) -> Option<impl Display + 'a> {
        Some(id)
    }
}

#[derive(Clone, Hash, PartialEq, Eq, Debug)]
pub struct BitString {
    pub bits: SmallBitVec,
    pub dont_care: SmallBitVec
}

impl BitString {
    pub fn from_binary(bin: &str) -> BitString {
        let mut bits = SmallBitVec::new();
        let mut dont_care = SmallBitVec::new();
        for ch in bin.chars().filter(|x| *x != '_').rev() {
            bits.push(ch == '1');
            dont_care.push(ch == 'x');
        }
        BitString { bits, dont_care }
    }

    pub fn from_octal(oct: &str) -> BitString {
        let mut bits = SmallBitVec::new();
        let mut dont_care = SmallBitVec::new();
        for ch in oct.chars().filter(|x| *x != '_').rev() {
            if ch == 'x' {
                bits.push(false);
                bits.push(false);
                bits.push(false);
                dont_care.push(true);
                dont_care.push(true);
                dont_care.push(true);
            } else {
                let mut num = ch.to_digit(8).unwrap();
                for i in 0..3 {
                    dont_care.push(false);
                    bits.push(num & 1 == 1);
                    num >>= 1;
                }
            }
        }
        BitString { bits, dont_care }
    }

    pub fn from_hex(oct: &str) -> BitString {
        let mut bits = SmallBitVec::new();
        let mut dont_care = SmallBitVec::new();
        for ch in oct.chars().filter(|x| *x != '_').rev() {
            if ch == 'x' {
                bits.push(false);
                bits.push(false);
                bits.push(false);
                bits.push(false);
                dont_care.push(true);
                dont_care.push(true);
                dont_care.push(true);
                dont_care.push(true);
            } else {
                let mut num = ch.to_digit(16).unwrap();
                for i in 0..4 {
                    dont_care.push(false);
                    bits.push(num & 1 == 1);
                    num >>= 1;
                }
            }
        }
        BitString { bits, dont_care }
    }

    pub fn len(&self) -> usize {
        self.bits.len()
    }

    pub fn at(&self, index: usize) -> Option<bool> {
        if index >= self.bits.len() {
            None
        } else if self.dont_care[index] {
            None
        } else {
            Some(self.bits[index])
        }
    }
    pub fn dont_care(len: usize) -> Self {
        let bits = SmallBitVec::from_elem(len, false);
        let dont_care = SmallBitVec::from_elem(len, true);
        Self { bits, dont_care }
    }
}

impl Display for BitString {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "b'")?;
        for i in (0..self.bits.len()).rev() {
            if self.dont_care[i] {
                write!(f, "x")?;
            } else {
                write!(f, "{}", if self.bits[i] { 1 } else { 0 })?;
            }
        }
        write!(f, "'")?;
        Ok(())
    }
}

pub type IhdlNumber = i128;
