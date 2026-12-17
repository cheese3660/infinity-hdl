pub mod circuitry;

use crate::{
    module::{GenericResolutionError, PortSpec},
    project_config::ProjectConfig,
    world_builder::{BaseWorld, WorldPlacement},
};
use blotter_lib::{ComponentHandle, Pin};
use smallvec::SmallVec;
use std::{collections::HashMap, rc::Rc};

pub trait IhdlBuiltin<C>: 'static
where
    C: BaseWorld
{
    fn path(&self) -> &'static str;
    fn resolve_ports(
        &self,
        generics: &HashMap<Rc<str>, u16>,
        config: &ProjectConfig
    ) -> (
        SmallVec<[PortSpec; 3]>,               // Most components have up to 3 ports
        SmallVec<[GenericResolutionError; 1]>  // And up to 1 generic
    ); // We return both here such that diagnostics can be as helpful as possible
    fn cells_size(&self, generics: &HashMap<Rc<str>, u16>, config: &ProjectConfig) -> (i32, i32);

    // Returns a list of components that make up this builtin for later net connections
    fn instantiate_into(
        &self,
        generics: &HashMap<Rc<str>, u16>,
        config: &ProjectConfig,
        world_placement: WorldPlacement<C>
    ) -> SmallVec<[ComponentHandle; 2]>;

    // Returns the Component and Pin of a given address
    fn address(
        &self,
        generics: &HashMap<Rc<str>, u16>,
        config: &ProjectConfig,
        port: u16,
        bit: u16
    ) -> (i32, Pin);
    fn port_id(&self, generics: &HashMap<Rc<str>, u16>, config: &ProjectConfig, port: &str) -> u16;

    // Whether this component should block "=>" driving
    fn disable_multiout(&self) -> bool {
        false
    }
}

pub trait BuiltinSet<C: BaseWorld>: 'static {
    fn create() -> Vec<Box<dyn IhdlBuiltin<C>>>;
}

impl<C: BaseWorld, T1: BuiltinSet<C>, T2: BuiltinSet<C>> BuiltinSet<C> for (T1, T2) {
    fn create() -> Vec<Box<dyn IhdlBuiltin<C>>> {
        let mut a = T1::create();
        a.append(&mut T2::create());
        a
    }
}

impl<C: BaseWorld, T1: BuiltinSet<C>, T2: BuiltinSet<C>, T3: BuiltinSet<C>> BuiltinSet<C>
    for (T1, T2, T3)
{
    fn create() -> Vec<Box<dyn IhdlBuiltin<C>>> {
        let mut a = T1::create();
        a.append(&mut T2::create());
        a.append(&mut T3::create());
        a
    }
}

impl<C: BaseWorld, T1: BuiltinSet<C>, T2: BuiltinSet<C>, T3: BuiltinSet<C>, T4: BuiltinSet<C>>
    BuiltinSet<C> for (T1, T2, T3, T4)
{
    fn create() -> Vec<Box<dyn IhdlBuiltin<C>>> {
        let mut a = T1::create();
        a.append(&mut T2::create());
        a.append(&mut T3::create());
        a.append(&mut T4::create());
        a
    }
}

impl<
    C: BaseWorld,
    T1: BuiltinSet<C>,
    T2: BuiltinSet<C>,
    T3: BuiltinSet<C>,
    T4: BuiltinSet<C>,
    T5: BuiltinSet<C>
> BuiltinSet<C> for (T1, T2, T3, T4, T5)
{
    fn create() -> Vec<Box<dyn IhdlBuiltin<C>>> {
        let mut a = T1::create();
        a.append(&mut T2::create());
        a.append(&mut T3::create());
        a.append(&mut T4::create());
        a.append(&mut T5::create());
        a
    }
}

impl<
    C: BaseWorld,
    T1: BuiltinSet<C>,
    T2: BuiltinSet<C>,
    T3: BuiltinSet<C>,
    T4: BuiltinSet<C>,
    T5: BuiltinSet<C>,
    T6: BuiltinSet<C>
> BuiltinSet<C> for (T1, T2, T3, T4, T5, T6)
{
    fn create() -> Vec<Box<dyn IhdlBuiltin<C>>> {
        let mut a = T1::create();
        a.append(&mut T2::create());
        a.append(&mut T3::create());
        a.append(&mut T4::create());
        a.append(&mut T5::create());
        a.append(&mut T6::create());
        a
    }
}

impl<
    C: BaseWorld,
    T1: BuiltinSet<C>,
    T2: BuiltinSet<C>,
    T3: BuiltinSet<C>,
    T4: BuiltinSet<C>,
    T5: BuiltinSet<C>,
    T6: BuiltinSet<C>,
    T7: BuiltinSet<C>
> BuiltinSet<C> for (T1, T2, T3, T4, T5, T6, T7)
{
    fn create() -> Vec<Box<dyn IhdlBuiltin<C>>> {
        let mut a = T1::create();
        a.append(&mut T2::create());
        a.append(&mut T3::create());
        a.append(&mut T4::create());
        a.append(&mut T5::create());
        a.append(&mut T6::create());
        a.append(&mut T7::create());
        a
    }
}

impl<
    C: BaseWorld,
    T1: BuiltinSet<C>,
    T2: BuiltinSet<C>,
    T3: BuiltinSet<C>,
    T4: BuiltinSet<C>,
    T5: BuiltinSet<C>,
    T6: BuiltinSet<C>,
    T7: BuiltinSet<C>,
    T8: BuiltinSet<C>
> BuiltinSet<C> for (T1, T2, T3, T4, T5, T6, T7, T8)
{
    fn create() -> Vec<Box<dyn IhdlBuiltin<C>>> {
        let mut a = T1::create();
        a.append(&mut T2::create());
        a.append(&mut T3::create());
        a.append(&mut T4::create());
        a.append(&mut T5::create());
        a.append(&mut T6::create());
        a.append(&mut T7::create());
        a.append(&mut T8::create());
        a
    }
}

impl<
    C: BaseWorld,
    T1: BuiltinSet<C>,
    T2: BuiltinSet<C>,
    T3: BuiltinSet<C>,
    T4: BuiltinSet<C>,
    T5: BuiltinSet<C>,
    T6: BuiltinSet<C>,
    T7: BuiltinSet<C>,
    T8: BuiltinSet<C>,
    T9: BuiltinSet<C>
> BuiltinSet<C> for (T1, T2, T3, T4, T5, T6, T7, T8, T9)
{
    fn create() -> Vec<Box<dyn IhdlBuiltin<C>>> {
        let mut a = T1::create();
        a.append(&mut T2::create());
        a.append(&mut T3::create());
        a.append(&mut T4::create());
        a.append(&mut T5::create());
        a.append(&mut T6::create());
        a.append(&mut T7::create());
        a.append(&mut T8::create());
        a.append(&mut T9::create());
        a
    }
}

impl<
    C: BaseWorld,
    T1: BuiltinSet<C>,
    T2: BuiltinSet<C>,
    T3: BuiltinSet<C>,
    T4: BuiltinSet<C>,
    T5: BuiltinSet<C>,
    T6: BuiltinSet<C>,
    T7: BuiltinSet<C>,
    T8: BuiltinSet<C>,
    T9: BuiltinSet<C>,
    T10: BuiltinSet<C>
> BuiltinSet<C> for (T1, T2, T3, T4, T5, T6, T7, T8, T9, T10)
{
    fn create() -> Vec<Box<dyn IhdlBuiltin<C>>> {
        let mut a = T1::create();
        a.append(&mut T2::create());
        a.append(&mut T3::create());
        a.append(&mut T4::create());
        a.append(&mut T5::create());
        a.append(&mut T6::create());
        a.append(&mut T7::create());
        a.append(&mut T8::create());
        a.append(&mut T9::create());
        a.append(&mut T10::create());
        a
    }
}
