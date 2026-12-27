use std::collections::BTreeMap;
use std::fmt::Debug;
use crate::byte_writer::{ByteSequence, ByteWriteable, ByteWriter};

#[derive(Default)]
pub(crate) struct CustomDataBuilder {
    btree: BTreeMap<&'static str, ByteSequence>
}

impl CustomDataBuilder {


    pub(crate) fn with(mut self, name: &'static str, value: impl Into<ByteSequence>) -> Self {
        self.btree.insert(name, value.into());
        self
    }

    pub(crate) fn build<T: ByteWriteable>(self) -> T {
        let mut result = ByteWriter::default();
        self.btree.into_iter().for_each(|(_, v)| {
            result.write(v);
        });
        result.build()
    }
}