use std::num::NonZeroU32;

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
