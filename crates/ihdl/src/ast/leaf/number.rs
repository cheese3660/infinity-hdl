use crate::{
    ast::{AstNode, Doc},
    data::{file::Coordinate, number::IhdlNumber},
};
use pretty::{Arena, DocAllocator};
use ptree::TreeBuilder;
use std::{
    cmp::Ordering,
    fmt::{Display, Formatter},
    hash::{Hash, Hasher},
    ops::Deref
};

#[derive(Copy, Clone, Debug)]
/// A number leaf node in IHDL
pub struct Number {
    /// Where the number is located
    pub location: Coordinate,
    /// What the actual value of the number is
    pub value: IhdlNumber
}

impl PartialEq for Number {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value
    }
}
impl Eq for Number {}

impl PartialOrd for Number {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        self.value.partial_cmp(&other.value)
    }
}

impl Ord for Number {
    fn cmp(&self, other: &Self) -> Ordering {
        self.value.cmp(&other.value)
    }
}

impl Hash for Number {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.value.hash(state);
    }
}

impl Deref for Number {
    type Target = IhdlNumber;
    fn deref(&self) -> &Self::Target {
        &self.value
    }
}

// We want conversions to and fro regular number types for the ease if use

macro_rules! impl_number_conversions {
    ($($t:ty),* $(,)?) => {
        $(
            impl TryFrom<$t> for Number {
                type Error = <IhdlNumber as TryFrom<$t>>::Error;
                fn try_from(value: $t) -> Result<Self, Self::Error> {
                    Ok( Self {location: Default::default(), value: IhdlNumber::try_from(value)? } )
                }
            }

            impl TryFrom<Number> for $t {
                type Error = <$t as TryFrom<IhdlNumber>>::Error;
                fn try_from(value: Number) -> Result<Self, Self::Error> {
                    Self::try_from(value.value)
                }
            }
        )*
    };
}

impl_number_conversions!(
    i128, u128, i64, u64, i32, u32, i16, u16, i8, u8, isize, usize
);

impl Number {
    pub fn new<T>(location: Coordinate, value: T) -> Number
    where
        T: TryInto<IhdlNumber>,
        T::Error: std::fmt::Debug
    {
        Number {
            location,
            value: value.try_into().unwrap()
        }
    }
}

impl Display for Number {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        <IhdlNumber as Display>::fmt(&self.value, f)
    }
}

impl AstNode for Number {
    type Context = ();
    fn location(self) -> Coordinate {
        self.location
    }

    fn to_doc<'a>(self, alloc: &'a Arena<'a>, _: &Self::Context) -> Doc<'a> {
        alloc.text(format!("{self}"))
    }

    fn build_node(self, builder: &mut TreeBuilder, _: &Self::Context) {
        builder.add_empty_child(format!("{self}"));
    }
}
