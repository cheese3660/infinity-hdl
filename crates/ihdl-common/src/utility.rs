use crate::ast::{BaseSynthTy, Expression, SynthType, VectorTypeData};

// Now lets add some decent utilities
pub fn of_width(size: u16) -> SynthType {
    if size > 1 {
        VectorTypeData::new(BaseSynthTy::Bit, Expression::range(size - 1, 0)).into()
    } else {
        BaseSynthTy::Bit.into()
    }
}

#[macro_export]
macro_rules! expression {
    ($interner:expr; $v:ident) => {
        $interner.intern(stringify!($v))
    };
    ($interner:expr; ($v:expr)) => {
        $v
    };
    ($interner:expr; $v:ident[$i:expr]) => {
        $crate::ast::Expression::index($interner.intern(stringify!($v)), $i)
    };
    ($interner:expr; $v:ident[$i1:expr, $i2:expr]) => {
        $crate::ast::Expression::index(
            $interner.intern(stringify!($v)),
            $interner.intern(v, $crate::ast::Expression::range($i1, $i2))
        );
    };
    ($interner:expr; ($v:expr)[$i:expr]) => {
        $crate::ast::Expression::index($interner.intern(v, $i))
    };
    ($interner:expr; ($v:expr)[$i1:expr, $i2:expr]) => {
        $crate::ast::Expression::index(
            $interner.intern($v, $crate::ast::Expression::range($i1, $i2))
        );
    };
}

#[macro_export]
macro_rules! connection {
    ($interner:expr; $conn:ident = $($rhs:tt)+) => {
        $crate::ast::ConnectionData::new(
                $crate::ast::ConnectionType::SingleNet,
                $interner.intern(stringify!($conn)),
                $crate::expression!($interner; $($rhs)+),
            )
    };

    ($interner:expr; $conn:ident => $($rhs:tt)+) => {
        $crate::ast::ConnectionData::new(
                $crate::ast::ConnectionType::MultiNet,
                $interner.intern(stringify!($conn)),
                $crate::expression!($interner; $($rhs)+),
        )
    };
}

#[macro_export]
macro_rules! attribute_set {
    ($interner:expr; $($v:ident$($($arg:expr),+ $(,)?)?),* $(,)?) => {
        vec![
            $(
                $crate::ast::AttributeData {
                    name: $interner.intern(stringify!($v)).into(),
                    args: vec![$($($arg.into()),*)?],
                }.into(),
            )*
        ]
    };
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
            let mut result = $crate::ast::EntityStatementData::new($interner.intern(&::std::format!($($name,)*)), $interner.intern(stringify!($template)));

            $(
                $(
                    result.add_generic($crate::ast::GenericParameterData::new($interner.intern(stringify!($generic)), $parameter));
                )*
            )?

            $crate::entity!(@add_conns $interner, result, $($connections)*);
            result
        }
    };

    // TT munchers are interesting, this one supposedly accumulates stuff...

    // We have nothing left
    (@add_conns $interner:expr, $result:ident $(,)?) => {};

    // We want to start accumulating stuff
    (@add_conns $interner:expr, $result:ident, $conn:ident $sep:tt $($rest:tt)+) => {
        $crate::entity!(@accum $interner, $result, $conn, $sep, [/* accumulator */], $($rest)+);
    };

    // We hit a comma
    (@accum $interner:expr, $result:ident, $conn:ident, $sep:tt, [$($rhs:tt)+], , $($rest:tt)*) => {
        // $crate::entity!(@connection $interner, $result, $conn, $sep, $($rhs)+);
        $result.add_connection($crate::connection!($interner; $conn $sep $($rhs)+));
        // Go back to the start accumulating stuff case
        $crate::entity!(@add_conns $interner, $result, $($rest)*);
    };

    // We hit the end of input
    (@accum $interner:expr, $result:ident, $conn:ident, $sep:tt, [$($rhs:tt)+] $(,)?) => {
        // Just add a connection
        $result.add_connection($crate::connection!($interner; $conn $sep $($rhs)+));
    };

    // We hit a regular $tt, push t into the accumulator
    (@accum $interner:expr, $result:ident, $conn:ident, $sep:tt, [$($acc:tt)*], $next:tt $($rest:tt)*) => {
        $crate::entity!(@accum $interner, $result, $conn, $sep, [$($acc)* $next /* accumulator */], $($rest)*);
    };

}

#[macro_export]
macro_rules! port {
    ($interner:expr; in $name:ident : $width:expr) => {
        $crate::ast::PortStatementData::new(
            $crate::ast::PortDir::In,
            $interner.intern(stringify!($name)),
            $crate::utility::of_width($width)
        )
    };
    ($interner:expr; out $name:ident : $width:expr) => {
        $crate::ast::PortStatementData::new(
            $crate::ast::PortDir::Out,
            $interner.intern(stringify!($name)),
            $crate::utility::of_width($width)
        )
    };
    ($interner:expr; inout $name:ident : $width:expr) => {
        $crate::ast::PortStatementData::new(
            $crate::ast::PortDir::Inout,
            $interner.intern(stringify!($name)),
            $crate::utility::of_width($width)
        )
    };
    ($interner:expr; in($($name:tt)*): $width:expr) => {
        $crate::ast::PortStatementData::new(
            $crate::ast::PortDir::In,
            $interner.intern(&format!($($name)*)),
            $crate::utility::of_width($width)
        )
    };
    ($interner:expr; out($($name:tt)*): $width:expr) => {
        $crate::ast::PortStatementData::new(
            $crate::ast::PortDir::Out,
            $interner.intern(&format!($($name)*)),
            $crate::utility::of_width($width)
        )
    };
    ($interner:expr; inout($($name:tt)*): $width:expr) => {
        $crate::ast::PortStatementData::new(
            $crate::ast::PortDir::Inout,
            $interner.intern(&format!($($name)*)),
            $crate::utility::of_width($width)
        )
    };
}

#[macro_export]
macro_rules! signal {
    ($interner:expr; $name:ident : $width:expr) => {
        $crate::ast::SignalDeclarationData::new(
            $interner.intern(stringify!($name)),
            $crate::utility::of_width($width)
        )
    };
    ($interner:expr; ($($name:tt)*): $width:expr) => {
        $crate::ast::SignalDeclarationData::new(
            $interner.intern(&format!($($name)*)),
            $crate::utility::of_width($width)
        )
    };
}

#[macro_export]
macro_rules! import {
    ($interner:expr; $path:literal as $name:ident) => {
        $crate::ast::ImportStatementData::new(
            $interner.intern($path),
            $interner.intern(stringify!($name))
        )
    };
}

#[macro_export]
macro_rules! route {
    // We have to do a similar accumulation
    ($interner:expr; $start:tt $($rest:tt)*) => {
        $crate::route!(@accumulate $interner, {$start}; $($rest)*)
    };

    (@accumulate $interner:expr, {$($lhs:tt)*}; = $($rhs:tt)*) => {

        $crate::ast::RoutingData::new(
            $crate::expression!($interner; $($lhs)*),
            $crate::expression!($interner; $($rhs)*)
        )
    };

    (@accumulate $interner:expr, {$($lhs:tt)*}; $next:tt $($rest:tt)*) => {
        $crate::route!(@accumulate $interner, {$($lhs)* $next}; $($rest)*)
    }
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

    (@stmt $module:expr, $interner:expr, if ($($cond:tt)*) { $($t:tt)* } else { $($f:tt)* } $(;)? $($rest:tt)*) => {
        if $($cond)* {
            add!(@stmt $module, $interner, $($t)*);
        } else {
            add!(@stmt $module, $interner, $($f)*);
        }
        add!(@stmt $module, $interner, $($rest)*);
    };

    (@stmt $module:expr, $interner:expr, if ($($cond:tt)*) { $($t:tt)* } $(;)? $($rest:tt)*) => {
        if $($cond)* {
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

    (@stmt $module:expr, $interner:expr, #[$($attrs:tt)*] $ty:ident($($args:tt)*) ; $($rest:tt)*) => {
        $module.add_with_attrs($crate::$ty!($interner; $($args)*), $crate::attribute_set!($interner; $($attrs)*));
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
