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
    pub const fn nil(location: Coordinate) -> Self {
        Self::Nil(Nil { location })
    }
}

impl CloneIn for ParsedPrimary<'_> {
    type Cloned<'a> = ParsedPrimary<'a>;

    fn clone_in(self, alloc: &Bump) -> ParsedPrimary<'_> {
        match self {
            Self::BitString(b) => ParsedPrimary::BitString(b.clone_in(alloc)),
            Self::Reference(r) => ParsedPrimary::Reference(r),
            Self::Number(n) => ParsedPrimary::Number(n),
            Self::String(s) => ParsedPrimary::String(s),
            Self::Nil(n) => ParsedPrimary::Nil(n)
        }
    }
}

impl From<Ident> for ParsedPrimary<'_> {
    fn from(id: Ident) -> Self {
        Self::Reference(id)
    }
}

impl<'a> From<BString<'a>> for ParsedPrimary<'a> {
    fn from(bstring: BString<'a>) -> Self {
        Self::BitString(bstring)
    }
}

impl<'a> From<BitString<'a>> for ParsedPrimary<'a> {
    fn from(bitstring: BitString<'a>) -> Self {
        Self::BitString(bitstring.into())
    }
}

impl From<Number> for ParsedPrimary<'_> {
    fn from(number: Number) -> Self {
        Self::Number(number)
    }
}

macro_rules! impl_number_conversions {
    ($($t:ty),* $(,)?) => {
        $(
        impl TryFrom<$t> for ParsedPrimary<'_> {
            type Error = <IhdlNumber as TryFrom<$t>>::Error;
            fn try_from(value: $t) -> Result<Self, Self::Error> {
                Ok(Self::Number(value.try_into()?))
            }
        }
        )*
    };
}

impl_number_conversions!(
    i128, u128, i64, u64, i32, u32, i16, u16, i8, u8, isize, usize
);

impl From<IhdlString> for ParsedPrimary<'_> {
    fn from(string: IhdlString) -> Self {
        Self::String(string)
    }
}

impl From<Nil> for ParsedPrimary<'_> {
    fn from(n: Nil) -> Self {
        Self::Nil(n)
    }
}

impl AstNode for ParsedPrimary<'_> {
    type Context = lasso::Rodeo;

    fn location(self) -> Coordinate {
        match self {
            Self::Reference(r) => r.location(),
            Self::BitString(b) => b.location(),
            Self::Number(n) => n.location(),
            Self::String(s) => s.location(),
            Self::Nil(n) => n.location()
        }
    }

    fn to_doc<'a>(self, alloc: &'a Arena<'a>, context: &Self::Context) -> Doc<'a> {
        match self {
            Self::Reference(r) => r.to_doc(alloc, context),
            Self::BitString(b) => b.to_doc(alloc, &()),
            Self::Number(n) => n.to_doc(alloc, &()),
            Self::String(s) => s.to_doc(alloc, context),
            Self::Nil(n) => n.to_doc(alloc, &())
        }
    }

    fn build_node(self, builder: &mut TreeBuilder, context: &Self::Context) {
        match self {
            Self::Reference(r) => r.build_node(builder, context),
            Self::BitString(b) => b.build_node(builder, &()),
            Self::Number(n) => n.build_node(builder, &()),
            Self::String(s) => s.build_node(builder, context),
            Self::Nil(n) => n.build_node(builder, &())
        }
    }
}

#[macro_export]
macro_rules! reference {
    ($name:pat) => {
        $crate::ast::expression::ParsedExpression::Primary(
            $crate::ast::primary::ParsedPrimary::Reference($name)
        )
    };
}
pub use reference;

#[macro_export]
macro_rules! number_literal {
    ($number:pat) => {
        $crate::ast::expression::ParsedExpression::Primary(
            $crate::ast::primary::ParsedPrimary::Number($crate::ast::leaf::number::Number {
                value: $number,
                ..
            })
        )
    };
}
pub use number_literal;

#[macro_export]
macro_rules! string_literal {
    ($string:pat) => {
        $crate::ast::expression::ParsedExpression::Primary(
            $crate::ast::primary::ParsedPrimary::String($string)
        )
    };
}
pub use string_literal;

#[macro_export]
macro_rules! bstring_literal {
    ($bstring:pat) => {
        $crate::ast::expression::ParsedExpression::Primary(
            $crate::ast::primary::ParsedPrimary::BitString($bstring)
        )
    };
}
pub use bstring_literal;

#[macro_export]
macro_rules! nil_literal {
    () => {
        $crate::ast::expression::ParsedExpression::Primary(
            $crate::ast::primary::ParsedPrimary::Nil(_)
        )
    };
}
pub use nil_literal;
