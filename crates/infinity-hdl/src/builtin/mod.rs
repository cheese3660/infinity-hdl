use crate::{comptime_elaborate::CompileTimeValue, utilities::PortInformation};
use ihdl_common::parser::Interner;
use std::{collections::HashMap, rc::Rc};

pub mod circuitry;

pub trait Builtin: 'static {
    fn path(&self) -> &'static str;

    fn get_ports(
        &self,
        generics: &HashMap<Rc<str>, CompileTimeValue>,
        interner: &mut Interner
    ) -> HashMap<Rc<str>, PortInformation>;
}

pub trait BuiltinSet: 'static {
    fn builtins() -> Vec<(&'static str, Box<dyn Builtin>)>;
}

impl BuiltinSet for () {
    fn builtins() -> Vec<(&'static str, Box<dyn Builtin>)> {
        Vec::new()
    }
}

impl<T: Builtin + Default> BuiltinSet for T {
    fn builtins() -> Vec<(&'static str, Box<dyn Builtin>)> {
        let first = T::default();
        vec![(first.path(), Box::new(first))]
    }
}

macro_rules! impl_builtin_set {
    ($O:ident, $($T:ident),+ $(,)?) => {
        impl<$O: BuiltinSet, $($T: BuiltinSet),+> BuiltinSet for ($O, $($T),+) {
            fn builtins() ->  Vec<(&'static str, Box<dyn Builtin>)> {
                $O::builtins()
                    .into_iter()
                    $(.chain($T::builtins()))+
                    .collect()
            }
        }
    };
}
impl_builtin_set!(T1, T2);
impl_builtin_set!(T1, T2, T3);
impl_builtin_set!(T1, T2, T3, T4);
impl_builtin_set!(T1, T2, T3, T4, T5);
impl_builtin_set!(T1, T2, T3, T4, T5, T6);
impl_builtin_set!(T1, T2, T3, T4, T5, T6, T7);
impl_builtin_set!(T1, T2, T3, T4, T5, T6, T7, T8);
impl_builtin_set!(T1, T2, T3, T4, T5, T6, T7, T8, T9);
impl_builtin_set!(T1, T2, T3, T4, T5, T6, T7, T8, T9, T10);
