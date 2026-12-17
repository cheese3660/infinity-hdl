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
use std::{
    collections::HashMap,
    fmt,
    fmt::{Debug, Display, Formatter},
    fs,
    io,
    ops::Range,
    rc::Rc
};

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

impl Coordinate {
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
    ($c:expr => $message:expr) => {
        $crate::get_error!($c => $message;)
    };
    ($c:expr => $message:expr; $($c2:expr => $kind:ident $msg:expr),* $(,)?) => {
        {
            let mut idx = 0i32;
            $crate::Coordinate::create_error(&($c), $message, [$(
                {
                    let current = idx;
                    idx += 1;
                    $crate::get_error!(@item idx, &($c2), $kind, $msg)
                }
            ),*])
        }
    };

    (@item $idx:expr, $c:expr, error, $msg:expr) => {
        $crate::Coordinate::error_addendum($c, $msg, $idx)
    };

    (@item $idx:expr, $c:expr, note, $msg:expr) => {
        $crate::Coordinate::note_addendum($c, $msg, $idx)
    };
}

pub struct Located<T> {
    pub coordinate: Coordinate,
    pub value: T
}

impl<T: Debug> Debug for Located<T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_struct("Located")
            .field("coordinate", &self.coordinate)
            .field("value", &self.value)
            .finish()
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

#[derive(Default)]
pub struct HybridCache {
    files: HashMap<Rc<str>, Source<String>>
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
