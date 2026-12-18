// This module contains generators

pub mod general;

use crate::module::GeneratedModule;
use ihdl_common::{
    ast::{BaseSynthTy, Expression, SynthType, VectorTypeData},
    parser::Interner,
};
use std::{collections::HashMap, hash::Hash, rc::Rc};

pub trait Generator: Default + Clone {
    type Args: Eq + Hash + Clone;
    fn generate(&mut self, arguments: Self::Args, interner: &mut Interner) -> GeneratedModule;
}

#[derive(Default)]
pub struct GeneratorCache<T: Generator> {
    pub cache: HashMap<T::Args, Rc<GeneratedModule>>,
    pub generator: T
}

impl<T: Generator> GeneratorCache<T> {
    pub fn generate(&mut self, arguments: T::Args, interner: &mut Interner) -> Rc<GeneratedModule> {
        if let Some(module) = self.cache.get(&arguments) {
            Rc::clone(module)
        } else {
            let result = Rc::new(self.generator.generate(arguments.clone(), interner));
            self.cache.insert(arguments, Rc::clone(&result));
            result
        }
    }
}

// Now lets add some decent utilities
pub fn of_width(size: u16) -> SynthType {
    if size > 1 {
        VectorTypeData::new(BaseSynthTy::Bit, Expression::range(size - 1, 0)).into()
    } else {
        BaseSynthTy::Bit.into()
    }
}

#[macro_export]
macro_rules! entity {
    (
        $interner:expr;
        ($($name:tt),* $(,)?):
        $template:ident
        $(< $($generic:ident = ($parameter:expr)),* $(,)? >)?
        ( $($connections:tt)* )
    ) => {
        {
            let mut result = ::ihdl_common::ast::EntityStatementData::new($interner.intern(&::std::format!($($name,)*)), $interner.intern(stringify!($template)));

            $(
                $(
                    result.add_generic(::ihdl_common::ast::GenericParameterData::new($interner.intern(stringify!($generic)), $parameter));
                )*
            )?

            entity!(@add_conns $interner, result, $($connections)*);
            result
        }
    };

    // TT munchers are interesting?
    (@add_conns $interner:expr, $result:ident $(,)?) => {};

    (@add_conns $interner:expr, $result:ident, $conn:ident $sep:tt ($dyn_link:expr)[$index:expr] $(, $($rest:tt)*)?) => {
        $result.add_connection(entity!(@connection $interner, $conn $sep ($dyn_link)[$index]));
        entity!(@add_conns $interner, $result $(, $($rest)*)?);
    };

    (@add_conns $interner:expr, $result:ident, $conn:ident $sep:tt ($dyn_link:expr) $(, $($rest:tt)*)?) => {
        $result.add_connection(entity!(@connection $interner, $conn $sep ($dyn_link)));
        entity!(@add_conns $interner, $result $(, $($rest)*)?);
    };

    (@add_conns $interner:expr, $result:ident, $conn:ident $sep:tt $link:ident[$index:expr] $(, $($rest:tt)*)?) => {
        $result.add_connection(entity!(@connection $interner, $conn $sep $link[$index]));
        entity!(@add_conns $interner, $result $(, $($rest)*)?);
    };

    (@add_conns $interner:expr, $result:ident, $conn:ident $sep:tt $link:ident $(, $($rest:tt)*)?) => {
        $result.add_connection(entity!(@connection $interner, $conn $sep $link));
        entity!(@add_conns $interner, $result $(, $($rest)*)?);
    };

    (@connection $interner:expr, $connection:ident = ($dyn_link:expr)) => {
        ::ihdl_common::ast::ConnectionData::new(
            ::ihdl_common::ast::ConnectionType::SingleNet,
            $interner.intern(stringify!($connection)),
            $dyn_link
        )
    };
    (@connection $interner:expr, $connection:ident => ($dyn_link:expr)) => {
        ::ihdl_common::ast::ConnectionData::new(
            ::ihdl_common::ast::ConnectionType::MultiNet,
            $interner.intern(stringify!($connection)),
            $dyn_link
        )
    };
    (@connection $interner:expr, $connection:ident = ($dyn_link:expr)[$index:expr]) => {
        ::ihdl_common::ast::ConnectionData::new(
            ::ihdl_common::ast::ConnectionType::SingleNet,
            $interner.intern(stringify!($connection)),
            ::ihdl_common::ast::Expression::index($dyn_link, $index)
        )
    };
    (@connection $interner:expr, $connection:ident => ($dyn_link:expr)[$index:expr]) => {
        ::ihdl_common::ast::ConnectionData::new(
            ::ihdl_common::ast::ConnectionType::MultiNet,
            $interner.intern(stringify!($connection)),
            ::ihdl_common::ast::Expression::index($dyn_link, $index)
        )
    };

    (@connection $interner:expr, $connection:ident = $link:ident) => {
        ::ihdl_common::ast::ConnectionData::new(
            ::ihdl_common::ast::ConnectionType::SingleNet,
            $interner.intern(stringify!($connection)),
            $interner.intern(stringify!($link))
        )
    };
    (@connection $interner:expr, $connection:ident => $link:ident) => {
        ::ihdl_common::ast::ConnectionData::new(
            ::ihdl_common::ast::ConnectionType::MultiNet,
            $interner.intern(stringify!($connection)),
            $interner.intern(stringify!($link))
        )
    };

    (@connection $interner:expr, $connection:ident = $sig:ident[$index:expr]) => {
        ::ihdl_common::ast::ConnectionData::new(
            ::ihdl_common::ast::ConnectionType::SingleNet,
            $interner.intern(stringify!($connection)),
            ::ihdl_common::ast::Expression::index($interner.intern(stringify!($sig)), $index),
        )
    };

    (@connection $interner:expr, $connection:ident => $sig:ident[$index:expr]) => {
        ::ihdl_common::ast::ConnectionData::new(
            ::ihdl_common::ast::ConnectionType::MultiNet,
            $interner.intern(stringify!($connection)),
            ::ihdl_common::ast::Expression::index($interner.intern(stringify!($sig)), $index),
        )
    };
}

#[macro_export]
macro_rules! port {
    ($interner:expr; in $name:ident : $width:expr) => {
        ::ihdl_common::ast::PortStatementData::new(
            ::ihdl_common::ast::PortDir::In,
            $interner.intern(stringify!($name)),
            of_width($width)
        )
    };
    ($interner:expr; out $name:ident : $width:expr) => {
        ::ihdl_common::ast::PortStatementData::new(
            ::ihdl_common::ast::PortDir::Out,
            $interner.intern(stringify!($name)),
            of_width($width)
        )
    };
    ($interner:expr; inout $name:ident : $width:expr) => {
        ::ihdl_common::ast::PortStatementData::new(
            ::ihdl_common::ast::PortDir::Inout,
            $interner.intern(stringify!($name)),
            of_width($width)
        )
    };
}

#[macro_export]
macro_rules! signal {
    ($interner:expr; $name:ident : $width:expr) => {
        ::ihdl_common::ast::SignalDeclarationData::new(
            $interner.intern(stringify!($name)),
            of_width($width)
        )
    };
}

#[macro_export]
macro_rules! import {
    ($interner:expr; $path:literal as $name:ident) => {
        ::ihdl_common::ast::ImportStatementData::new(
            $interner.intern($path),
            $interner.intern(stringify!($name))
        )
    };
}

// Do this once again as a fun TT muncher
#[macro_export]
macro_rules! add {
    (($module:expr, $interner:expr): $($body:tt)*) => {{
        add!(@stmt $module, $interner, $($body)*);
    }};

    (@stmt $module:expr, $interner:expr, $(;)?) => {};

    (@stmt $module:expr, $interner:expr, repeat $var:ident ($count:expr) times { $($inner:tt)* } $(;)? $($rest:tt)*) => {
        for $var in 0..$count {
            add!(@stmt $module, $interner, $($inner)*);
        }
        add!(@stmt $module, $interner, $($rest)*);
    };

    (@stmt $module:expr, $interner:expr, if ($cond:expr) { $($t:tt)* } else { $($f:tt)* } $(;)? $($rest:tt)*) => {
        if $cond {
            add!(@stmt $module, $interner, $($t)*);
        } else {
            add!(@stmt $module, $interner, $($f)*);
        }
        add!(@stmt $module, $interner, $($rest)*);
    };

    (@stmt $module:expr, $interner:expr, if ($cond:expr) { $($t:tt)* } $(;)? $($rest:tt)*) => {
        if $cond {
            add!(@stmt $module, $interner, $($t)*);
        }
        add!(@stmt $module, $interner, $($rest)*);
    };

    (@stmt $module:expr, $interner:expr, let $name:ident = intern($v:expr); $($rest:tt)*) => {
        let $name = $interner.intern($v.into());
        add!(@stmt $module, $interner, $($rest)*);
    };

    (@stmt $module:expr, $interner:expr, let $name:ident = $v:expr; $($rest:tt)*) => {
        let $name = $v;
        add!(@stmt $module, $interner, $($rest)*);
    };

    (@stmt $module:expr, $interner:expr, $ty:ident($($args:tt)*) ; $($rest:tt)*) => {
        $module.add($crate::$ty!($interner; $($args)*));
        add!(@stmt $module, $interner, $($rest)*);
    };

    (@stmt $module:expr, $interner:expr, $ty:ident($($args:tt)*)) => {
        $module.add($crate::$ty!($interner; $($args)*));
    }
}
