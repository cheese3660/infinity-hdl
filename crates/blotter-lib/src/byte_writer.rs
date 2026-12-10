use cgmath::Quaternion;
use smallvec::{smallvec, Array, SmallVec};
use crate::data_types::{Color24, Version};
use crate::fixed::{Fixed, FixedVec3};

pub trait ByteWriteable: Default {
    fn write_byte(&mut self, b: u8);
    fn write_bytes(&mut self, bs: &[u8]) { bs.iter().for_each(|b| self.write_byte(*b)); }
}

impl ByteWriteable for Vec<u8> {
    fn write_byte(&mut self, b: u8) { self.push(b); }
    fn write_bytes(&mut self, bs: &[u8]) { self.extend_from_slice(bs); }
}

impl<A: Array<Item=u8>> ByteWriteable for SmallVec<A> {
    fn write_byte(&mut self, b: u8) { self.push(b); }
    fn write_bytes(&mut self, bs: &[u8]) { self.extend_from_slice(bs); }
}

pub struct ByteSequence {
    pub bytes: SmallVec<[u8; 16]>,
}

impl ByteSequence {
    pub fn extend(&mut self, other: impl Into<ByteSequence>) {
        let other = other.into();
        self.bytes.extend(other.bytes);
    }
}

impl From<&[u8]> for ByteSequence {
    fn from(b: &[u8]) -> Self {
        let len = b.len() as i32;
        let mut start: ByteSequence = len.into();
        start.bytes.extend_from_slice(b);
        start
    }
}

impl From<u8> for ByteSequence {
    fn from(b: u8) -> Self {
        Self {
            bytes: smallvec! [ b ]
        }
    }
}

impl From<i8> for ByteSequence {
    fn from(b: i8) -> Self {
        Self {
            bytes: smallvec! [ b as u8 ]
        }
    }
}

macro_rules! bs_from_le_bytes {
    ( $( $T:ty ),+ ) => {
        $(
            impl From<$T> for ByteSequence {
                fn from(b: $T) -> Self {
                    Self {
                        bytes: SmallVec::from_slice(&b.to_le_bytes())
                    }
                }
            }
        )+
    }
}

bs_from_le_bytes!(i16,u16,i32,u32,i64,u64,i128,u128,f32,f64);

impl From<bool> for ByteSequence {
    fn from(b: bool) -> Self {
        Self {
            bytes: smallvec! [ if b { 1 } else { 0 } ]
        }
    }
}

impl From<&str> for ByteSequence {
    fn from(value: &str) -> Self {
        let mut start: ByteSequence = (value.as_bytes().len() as i32).into();
        start.bytes.extend_from_slice(value.as_bytes());
        start
    }
}

impl From<String> for ByteSequence {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl From<Color24> for ByteSequence {
    fn from(value: Color24) -> Self {
        ByteSequence {
            bytes: smallvec! [ value.r, value.g, value.b ]
        }
    }
}

impl From<Version> for ByteSequence {
    fn from(value: Version) -> Self {
        let mut a = ByteSequence::from(value.major);
        a.extend(ByteSequence::from(value.minor));
        a.extend(ByteSequence::from(value.patch));
        a.extend(ByteSequence::from(value.revision));
        a
    }
}

impl From<Quaternion<f32>> for ByteSequence {
    fn from(value: Quaternion<f32>) -> Self {
        let mut a = ByteSequence::from(value.s);
        a.extend(ByteSequence::from(value.v.x));
        a.extend(ByteSequence::from(value.v.y));
        a.extend(ByteSequence::from(value.v.z));
        a
    }
}

impl From<Fixed> for ByteSequence {
    fn from(value: Fixed) -> Self
    {
        ByteSequence::from(value.0)
    }
}

impl From<FixedVec3> for ByteSequence {
    fn from(value: FixedVec3) -> Self {
        let mut a = ByteSequence::from(value.x);
        a.extend(ByteSequence::from(value.y));
        a.extend(ByteSequence::from(value.z));
        a
    }
}

impl From<Vec<u8>> for ByteSequence {
    fn from(value: Vec<u8>) -> Self {
        ByteSequence::from(value.as_slice())
    }
}

#[derive(Default)]
pub(crate) struct ByteWriter<T: ByteWriteable> {
    inner_vec: T
}

impl<T: ByteWriteable> ByteWriter<T> {
    pub fn write(&mut self, v: impl Into<ByteSequence>) {
        self.inner_vec.write_bytes(&v.into().bytes);
    }
    pub fn write_raw(&mut self, v: &[u8]) {
        self.inner_vec.write_bytes(v);
    }
    pub fn build(self) -> T {
        self.inner_vec
    }
}