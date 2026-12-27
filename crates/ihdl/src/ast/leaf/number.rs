use crate::{
    ast::{AstNode, Doc},
    data::{file::Coordinate, number::IhdlNumber},
    utilities::TreeBuilderExtensions,
};
use derive_where::derive_where;
use ihdl_macros::CloneIn;
use pretty::{Arena, DocAllocator};
use ptree::TreeBuilder;
use std::{
    fmt::{Display, Formatter},
    ops::Deref
};

#[derive(Copy, Clone, Debug, CloneIn)]
/// A number leaf node in IHDL
#[derive_where(PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Number {
    /// Where the number is located
    #[derive_where(skip(EqHashOrd))]
    pub location: Coordinate,
    /// What the actual value of the number is
    pub value: IhdlNumber
}

impl Deref for Number {
    type Target = IhdlNumber;
    fn deref(&self) -> &Self::Target {
        &self.value
    }
}

// We want conversions to and fro regular number types for the ease of use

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
    pub fn new<T>(location: Coordinate, value: T) -> Self
    where
        T: TryInto<IhdlNumber>,
        T::Error: std::fmt::Debug
    {
        Self {
            location,
            value: value.try_into().unwrap()
        }
    }

    pub fn free<T>(value: T) -> Self
    where
        T: TryInto<IhdlNumber>,
        T::Error: std::fmt::Debug
    {
        Self {
            location: Coordinate::default(),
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
        builder.leaf(self);
    }
}

#[macro_export]
macro_rules! number {
    ($value:pat) => {
        $crate::ast::leaf::number::Number {
            value: $value,
            ..
        }
    }
}
pub use number;
