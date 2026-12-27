use std::{fmt::Display, num::NonZeroU32, ops::Range};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FileId(NonZeroU32);

#[derive(Default, Debug)]
pub enum FileCacheValue {
    #[default]
    Unresolved,
    Resolved(String)
}

#[derive(Default, Debug)]
pub struct FileCacheEntry {
    pub path: String,
    pub value: FileCacheValue
}

#[derive(Default, Debug)]
pub struct FileCache {
    pub files: Vec<FileCacheEntry>
}

impl FileCache {
    pub fn insert(&mut self, path: impl Into<String>) -> FileId {
        self.files.push(FileCacheEntry {
            path: path.into(),
            value: FileCacheValue::Unresolved
        });
        FileId(unsafe { NonZeroU32::new_unchecked(self.files.len() as u32) })
    }

    pub fn insert_resolved(
        &mut self,
        path: impl Into<String>,
        resolved: impl Into<String>
    ) -> FileId {
        self.files.push(FileCacheEntry {
            path: path.into(),
            value: FileCacheValue::Resolved(resolved.into())
        });
        FileId(unsafe { NonZeroU32::new_unchecked(self.files.len() as u32) })
    }

    pub fn filename(&self, file_id: FileId) -> Option<&str> {
        self.files
            .get((file_id.0.get() - 1) as usize)
            .map(|entry| entry.path.as_str())
    }

    pub fn resolve(&mut self, file_id: FileId) {
        let index = (file_id.0.get() - 1) as usize;
        if let Some(FileCacheValue::Unresolved) = self.files.get(index).map(|entry| &entry.value) {
            self.files[index].value = FileCacheValue::Resolved(self.files[index].path.clone());
        }
    }

    pub fn source(&self, file_id: FileId) -> Option<&str> {
        let index = (file_id.0.get() - 1) as usize;
        match self.files.get(index).map(|entry| &entry.value) {
            Some(FileCacheValue::Resolved(resolved)) => Some(resolved.as_str()),
            _ => None
        }
    }
}

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Coordinate {
    pub file: Option<FileId>,
    pub start: u32,
    pub end: u32
}

impl Display for Coordinate {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if let Some(i) = self.file {
            write!(f, "F-{}:", i.0)?;
        }

        write!(f, "[{}..{}):", self.start, self.end)
    }
}

impl chumsky::span::Span for Coordinate {
    type Context = Option<FileId>;
    type Offset = u32;

    fn new(file: Self::Context, range: Range<u32>) -> Self {
        Self {
            file,
            start: range.start,
            end: range.end
        }
    }
    fn context(&self) -> Self::Context {
        self.file
    }
    fn start(&self) -> u32 {
        self.start
    }
    fn end(&self) -> u32 {
        self.end
    }
}
