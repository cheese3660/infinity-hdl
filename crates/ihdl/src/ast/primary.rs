//! This implements 'primaries' in this languages expression system
//! That is the nodes that are at the bottom of expressions

use crate::{
    ast::{
        AstNode,
        Doc,
        leaf::{
            b_string::BString,
            ident::Ident,
            ihdl_string::IhdlString,
            nil::Nil,
            number::Number,
        },
    },
    clone_in::CloneIn,
    data::{bitstring::BitString, file::Coordinate, number::IhdlNumber},
};
use bumpalo::Bump;
use pretty::Arena;
use ptree::TreeBuilder;

pub const PRIMARY_PRECEDENCE: u16 = 100;

/// A primary node in the parsed expression tree
///
/// There will be later forms that represent given invariants once all that information is handled
#[derive(Debug, Clone, PartialEq, Eq, Hash, Copy)]
pub enum ParsedPrimary<'a> {
    Reference(Ident),
    BitString(BString<'a>),
    Number(Number),
    String(IhdlString),
    Nil(Nil)
}

impl ParsedPrimary<'_> {
    pub const fn nil(location: Coordinate) -> ParsedPrimary<'static> {
        ParsedPrimary::Nil(Nil { location })
    }
}

impl CloneIn for ParsedPrimary<'_> {
    type Cloned<'a> = ParsedPrimary<'a>;

    fn clone_in(self, alloc: &Bump) -> ParsedPrimary<'_> {
        match self {
            ParsedPrimary::BitString(b) => ParsedPrimary::BitString(b.clone_in(alloc)),
            ParsedPrimary::Reference(r) => ParsedPrimary::Reference(r),
            ParsedPrimary::Number(n) => ParsedPrimary::Number(n),
            ParsedPrimary::String(s) => ParsedPrimary::String(s),
            ParsedPrimary::Nil(n) => ParsedPrimary::Nil(n)
        }
    }
}

impl From<Ident> for ParsedPrimary<'_> {
    fn from(id: Ident) -> ParsedPrimary<'static> {
        ParsedPrimary::Reference(id)
    }
}

impl<'a> From<BString<'a>> for ParsedPrimary<'a> {
    fn from(bstring: BString<'a>) -> ParsedPrimary<'a> {
        ParsedPrimary::BitString(bstring)
    }
}

impl<'a> From<BitString<'a>> for ParsedPrimary<'a> {
    fn from(bitstring: BitString<'a>) -> ParsedPrimary<'a> {
        ParsedPrimary::BitString(bitstring.into())
    }
}

impl From<Number> for ParsedPrimary<'_> {
    fn from(number: Number) -> ParsedPrimary<'static> {
        ParsedPrimary::Number(number)
    }
}

macro_rules! impl_number_conversions {
    ($($t:ty),* $(,)?) => {
        $(
        impl TryFrom<$t> for ParsedPrimary<'_> {
            type Error = <IhdlNumber as TryFrom<$t>>::Error;
            fn try_from(value: $t) -> Result<Self, Self::Error> {
                Ok(ParsedPrimary::Number(value.try_into()?))
            }
        }
        )*
    };
}

impl_number_conversions!(
    i128, u128, i64, u64, i32, u32, i16, u16, i8, u8, isize, usize
);

impl From<IhdlString> for ParsedPrimary<'_> {
    fn from(string: IhdlString) -> ParsedPrimary<'static> {
        ParsedPrimary::String(string)
    }
}

impl From<Nil> for ParsedPrimary<'_> {
    fn from(n: Nil) -> ParsedPrimary<'static> {
        ParsedPrimary::Nil(n)
    }
}

impl AstNode for ParsedPrimary<'_> {
    type Context = lasso::Rodeo;

    fn location(self) -> Coordinate {
        match self {
            ParsedPrimary::Reference(r) => r.location(),
            ParsedPrimary::BitString(b) => b.location(),
            ParsedPrimary::Number(n) => n.location(),
            ParsedPrimary::String(s) => s.location(),
            ParsedPrimary::Nil(n) => n.location()
        }
    }

    fn to_doc<'a>(self, alloc: &'a Arena<'a>, context: &Self::Context) -> Doc<'a> {
        match self {
            ParsedPrimary::Reference(r) => r.to_doc(alloc, context),
            ParsedPrimary::BitString(b) => b.to_doc(alloc, &()),
            ParsedPrimary::Number(n) => n.to_doc(alloc, &()),
            ParsedPrimary::String(s) => s.to_doc(alloc, context),
            ParsedPrimary::Nil(n) => n.to_doc(alloc, &())
        }
    }

    fn build_node(self, builder: &mut TreeBuilder, context: &Self::Context) {
        match self {
            ParsedPrimary::Reference(r) => r.build_node(builder, context),
            ParsedPrimary::BitString(b) => b.build_node(builder, &()),
            ParsedPrimary::Number(n) => n.build_node(builder, &()),
            ParsedPrimary::String(s) => s.build_node(builder, context),
            ParsedPrimary::Nil(n) => n.build_node(builder, &())
        }
    }
}
