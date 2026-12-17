use crate::{
    ast::PortDirection,
    builtin::{BuiltinSet, GenericResolutionError, IhdlBuiltin, PortSpec},
    project_config::ProjectConfig,
    world_builder::{BaseWorld, WorldPlacement},
};
use blotter_lib::{
    ComponentHandle,
    Pin,
    PinType,
    components::{
        circuitry::{
            AndGate,
            Buffer,
            DLatch,
            Delayer,
            FastBuffer,
            Inverter,
            Randomizer,
            Relay,
            XorGate,
        },
        miscellaneous::CircuitBoard,
    },
    fixed::{Fixed, FixedVec3},
};
use cgmath::Quaternion;
use smallvec::{SmallVec, smallvec};
use std::{collections::HashMap, rc::Rc};

const SINGLE_IN: PortSpec = PortSpec {
    name: "In",
    direction: PortDirection::In,
    width: 1
};
const A: PortSpec = PortSpec {
    name: "A",
    direction: PortDirection::In,
    width: 1
};
const B: PortSpec = PortSpec {
    name: "B",
    direction: PortDirection::In,
    width: 1
};
const SINGLE_OUT: PortSpec = PortSpec {
    name: "Out",
    direction: PortDirection::Out,
    width: 1
};

const UP: Quaternion<f32> = Quaternion::new(0., 0., 0., 1.);

const REVERSED: Quaternion<f32> = Quaternion::new(0., 1., 0., 0.);

const LEFT: Quaternion<f32> = Quaternion::new(
    0.,
    std::f32::consts::FRAC_1_SQRT_2,
    0.,
    std::f32::consts::FRAC_1_SQRT_2
);
const RIGHT: Quaternion<f32> = Quaternion::new(
    0.,
    std::f32::consts::FRAC_1_SQRT_2,
    0.,
    -std::f32::consts::FRAC_1_SQRT_2
);

const ONE_FORWARD: FixedVec3 = FixedVec3 {
    x: Fixed(0),
    y: Fixed(0),
    z: CircuitBoard::SCALE
};

#[derive(Default)]
pub struct InverterBuiltin;

impl<C: BaseWorld> IhdlBuiltin<C> for InverterBuiltin
where
    C::Item: From<Inverter>
{
    fn path(&self) -> &'static str {
        "MHG.Inverter"
    }

    fn resolve_ports(
        &self,
        generics: &HashMap<Rc<str>, u16>,
        config: &ProjectConfig
    ) -> (
        SmallVec<[PortSpec; 3]>,
        SmallVec<[GenericResolutionError; 1]>
    ) {
        let errors = generics
            .iter()
            .map(|(k, v)| GenericResolutionError::Unknown(k.clone()))
            .collect::<SmallVec<_>>();
        let ports = smallvec![SINGLE_IN, SINGLE_OUT];
        (ports, errors)
    }

    fn cells_size(&self, generics: &HashMap<Rc<str>, u16>, config: &ProjectConfig) -> (i32, i32) {
        (1, if config.compact_circuits { 1 } else { 2 })
    }

    fn instantiate_into(
        &self,
        generics: &HashMap<Rc<str>, u16>,
        config: &ProjectConfig,
        mut world_placement: WorldPlacement<C>
    ) -> SmallVec<[ComponentHandle; 2]> {
        smallvec![world_placement.resolve(Inverter, world_placement.offset, UP)]
    }

    fn address(
        &self,
        generics: &HashMap<Rc<str>, u16>,
        config: &ProjectConfig,
        port: u16,
        bit: u16
    ) -> (i32, Pin) {
        if port == 0 {
            (0, Pin::create(PinType::Input, 0))
        } else {
            (0, Pin::create(PinType::Output, 0))
        }
    }

    fn port_id(&self, generics: &HashMap<Rc<str>, u16>, config: &ProjectConfig, port: &str) -> u16 {
        if port == "In" { 0 } else { 1 }
    }
}

impl<C: BaseWorld> BuiltinSet<C> for InverterBuiltin
where
    C::Item: From<Inverter>
{
    fn create() -> Vec<Box<dyn IhdlBuiltin<C>>> {
        vec![Box::new(InverterBuiltin)]
    }
}

#[derive(Default)]
pub struct XorGateBuiltin;
impl<C: BaseWorld> IhdlBuiltin<C> for XorGateBuiltin
where
    C::Item: From<XorGate>
{
    fn path(&self) -> &'static str {
        "MHG.XorGate"
    }

    fn resolve_ports(
        &self,
        generics: &HashMap<Rc<str>, u16>,
        config: &ProjectConfig
    ) -> (
        SmallVec<[PortSpec; 3]>,
        SmallVec<[GenericResolutionError; 1]>
    ) {
        let errors = generics
            .iter()
            .map(|(k, v)| GenericResolutionError::Unknown(k.clone()))
            .collect::<SmallVec<_>>();
        let ports = smallvec![A, B, SINGLE_OUT];
        (ports, errors)
    }

    fn cells_size(&self, generics: &HashMap<Rc<str>, u16>, config: &ProjectConfig) -> (i32, i32) {
        (2, if config.compact_circuits { 1 } else { 3 })
    }

    fn instantiate_into(
        &self,
        generics: &HashMap<Rc<str>, u16>,
        config: &ProjectConfig,
        mut world_placement: WorldPlacement<C>
    ) -> SmallVec<[ComponentHandle; 2]> {
        if config.compact_circuits {
            smallvec![world_placement.resolve(XorGate, world_placement.offset, UP)]
        } else {
            smallvec![world_placement.resolve(XorGate, world_placement.offset + ONE_FORWARD, UP)]
        }
    }

    fn address(
        &self,
        generics: &HashMap<Rc<str>, u16>,
        config: &ProjectConfig,
        port: u16,
        bit: u16
    ) -> (i32, Pin) {
        if port == 0 {
            (0, Pin::create(PinType::Input, 0))
        } else if port == 1 {
            (0, Pin::create(PinType::Input, 1))
        } else {
            (0, Pin::create(PinType::Output, 0))
        }
    }

    fn port_id(&self, generics: &HashMap<Rc<str>, u16>, config: &ProjectConfig, port: &str) -> u16 {
        if port == "A" {
            0
        } else if port == "B" {
            1
        } else {
            2
        }
    }
}

impl<C: BaseWorld> BuiltinSet<C> for XorGateBuiltin
where
    C::Item: From<XorGate>
{
    fn create() -> Vec<Box<dyn IhdlBuiltin<C>>> {
        vec![Box::new(XorGateBuiltin)]
    }
}

#[derive(Default)]
pub struct AndGateBuiltin;

impl AndGateBuiltin {
    fn port_size(generics: &HashMap<Rc<str>, u16>) -> u16 {
        generics.get("InputCount").map(|v| *v).unwrap_or(2)
    }
}
impl<C: BaseWorld> IhdlBuiltin<C> for AndGateBuiltin
where
    C::Item: From<AndGate>
{
    fn path(&self) -> &'static str {
        "MHG.AndGate"
    }

    fn resolve_ports(
        &self,
        generics: &HashMap<Rc<str>, u16>,
        config: &ProjectConfig
    ) -> (
        SmallVec<[PortSpec; 3]>,
        SmallVec<[GenericResolutionError; 1]>
    ) {
        // If we don't have generics, we default to 2
        let size = Self::port_size(generics);
        let mut errors = SmallVec::new();
        if !config.and_anarchy && (size < 2 || size > 4) {
            errors.push(GenericResolutionError::OutOfBounds {
                which: "InputCount",
                lower_bound: 2,
                upper_bound: 4
            });
        }
        for k in generics.keys().filter(|x| x.as_ref() != "InputCount") {
            errors.push(GenericResolutionError::Unknown(k.clone()));
        }

        (
            smallvec![
                PortSpec {
                    name: "In",
                    direction: PortDirection::In,
                    width: size
                },
                SINGLE_OUT,
            ],
            errors
        )
    }

    fn cells_size(&self, generics: &HashMap<Rc<str>, u16>, config: &ProjectConfig) -> (i32, i32) {
        let size = Self::port_size(generics);
        (
            size.div_ceil(2) as i32,
            if config.compact_circuits { 1 } else { 3 }
        )
    }

    fn instantiate_into(
        &self,
        generics: &HashMap<Rc<str>, u16>,
        config: &ProjectConfig,
        mut world_placement: WorldPlacement<C>
    ) -> SmallVec<[ComponentHandle; 2]> {
        let size = Self::port_size(generics);
        let comp = AndGate::new(size);
        if config.compact_circuits {
            smallvec![world_placement.resolve(comp, world_placement.offset, UP)]
        } else {
            smallvec![world_placement.resolve(comp, world_placement.offset + ONE_FORWARD, UP)]
        }
    }

    fn address(
        &self,
        generics: &HashMap<Rc<str>, u16>,
        config: &ProjectConfig,
        port: u16,
        bit: u16
    ) -> (i32, Pin) {
        if port == 0 {
            (0, Pin::create(PinType::Input, bit))
        } else {
            (0, Pin::create(PinType::Output, 0))
        }
    }

    fn port_id(&self, generics: &HashMap<Rc<str>, u16>, config: &ProjectConfig, port: &str) -> u16 {
        if port == "In" { 0 } else { 1 }
    }
}

impl<C: BaseWorld> BuiltinSet<C> for AndGateBuiltin
where
    C::Item: From<AndGate>
{
    fn create() -> Vec<Box<dyn IhdlBuiltin<C>>> {
        vec![Box::new(AndGateBuiltin)]
    }
}

pub struct DelayerBuiltin;

impl DelayerBuiltin {
    fn get_delay(generics: &HashMap<Rc<str>, u16>) -> Option<i32> {
        generics.get("Delay").map(|v| *v as i32)
    }
}

impl<C: BaseWorld> IhdlBuiltin<C> for DelayerBuiltin
where
    C::Item: From<Delayer>
{
    fn path(&self) -> &'static str {
        "MHG.Delayer"
    }

    fn resolve_ports(
        &self,
        generics: &HashMap<Rc<str>, u16>,
        config: &ProjectConfig
    ) -> (
        SmallVec<[PortSpec; 3]>,
        SmallVec<[GenericResolutionError; 1]>
    ) {
        let mut errors = SmallVec::new();
        let delay = Self::get_delay(generics);
        if let None = delay {
            errors.push(GenericResolutionError::MissingRequired("Delay"))
        };
        for k in generics.keys().filter(|x| x.as_ref() != "Delay") {
            errors.push(GenericResolutionError::Unknown(k.clone()));
        }
        (smallvec![SINGLE_IN, SINGLE_OUT], errors)
    }

    fn cells_size(&self, generics: &HashMap<Rc<str>, u16>, config: &ProjectConfig) -> (i32, i32) {
        (1, 1)
    }

    fn instantiate_into(
        &self,
        generics: &HashMap<Rc<str>, u16>,
        config: &ProjectConfig,
        mut world_placement: WorldPlacement<C>
    ) -> SmallVec<[ComponentHandle; 2]> {
        let delay = Self::get_delay(generics).unwrap_or(10);
        let comp = Delayer::new(delay);
        smallvec![world_placement.resolve(comp, world_placement.offset, UP)]
    }

    fn address(
        &self,
        generics: &HashMap<Rc<str>, u16>,
        config: &ProjectConfig,
        port: u16,
        bit: u16
    ) -> (i32, Pin) {
        if port == 0 {
            (0, Pin::create(PinType::Input, 0))
        } else {
            (0, Pin::create(PinType::Output, 0))
        }
    }

    fn port_id(&self, generics: &HashMap<Rc<str>, u16>, config: &ProjectConfig, port: &str) -> u16 {
        if port == "In" { 0 } else { 1 }
    }
}

impl<C: BaseWorld> BuiltinSet<C> for DelayerBuiltin
where
    C::Item: From<Delayer>
{
    fn create() -> Vec<Box<dyn IhdlBuiltin<C>>> {
        vec![Box::new(DelayerBuiltin)]
    }
}

// TODO: Register builtins
pub struct DLatchBuiltin;
impl DLatchBuiltin {
    fn get_value(generics: &HashMap<Rc<str>, u16>) -> u16 {
        generics.get("Value").map(|v| *v).unwrap_or(0)
    }
}
impl<C: BaseWorld> IhdlBuiltin<C> for DLatchBuiltin
where
    C::Item: From<DLatch>
{
    fn path(&self) -> &'static str {
        "MHG.DLatch"
    }

    fn resolve_ports(
        &self,
        generics: &HashMap<Rc<str>, u16>,
        config: &ProjectConfig
    ) -> (
        SmallVec<[PortSpec; 3]>,
        SmallVec<[GenericResolutionError; 1]>
    ) {
        let value = Self::get_value(generics);
        let mut errors = SmallVec::new();
        if value > 1 {
            errors.push(GenericResolutionError::OutOfBounds {
                which: "Value",
                lower_bound: 0,
                upper_bound: 1
            });
        }
        for k in generics.keys().filter(|x| x.as_ref() != "Value") {
            errors.push(GenericResolutionError::Unknown(k.clone()));
        }
        (
            smallvec![
                SINGLE_IN,
                PortSpec {
                    name: "Write",
                    direction: PortDirection::In,
                    width: 1
                },
                SINGLE_OUT
            ],
            errors
        )
    }

    fn cells_size(&self, generics: &HashMap<Rc<str>, u16>, config: &ProjectConfig) -> (i32, i32) {
        (1, if config.compact_circuits { 2 } else { 3 })
    }

    fn instantiate_into(
        &self,
        generics: &HashMap<Rc<str>, u16>,
        config: &ProjectConfig,
        mut world_placement: WorldPlacement<C>
    ) -> SmallVec<[ComponentHandle; 2]> {
        let value = Self::get_value(generics);
        let comp = DLatch(value > 0);
        if config.compact_circuits {
            smallvec![world_placement.resolve(comp, world_placement.offset, UP)]
        } else {
            smallvec![world_placement.resolve(comp, world_placement.offset + ONE_FORWARD, UP)]
        }
    }

    fn address(
        &self,
        generics: &HashMap<Rc<str>, u16>,
        config: &ProjectConfig,
        port: u16,
        bit: u16
    ) -> (i32, Pin) {
        if port == 0 {
            (0, Pin::create(PinType::Input, 0))
        } else if port == 1 {
            (0, Pin::create(PinType::Input, 1))
        } else {
            (0, Pin::create(PinType::Output, 0))
        }
    }

    fn port_id(&self, generics: &HashMap<Rc<str>, u16>, config: &ProjectConfig, port: &str) -> u16 {
        if port == "In" {
            0
        } else if port == "Write" {
            1
        } else {
            2
        }
    }
}

impl<C: BaseWorld> BuiltinSet<C> for DLatchBuiltin
where
    C::Item: From<DLatch>
{
    fn create() -> Vec<Box<dyn IhdlBuiltin<C>>> {
        vec![Box::new(DLatchBuiltin)]
    }
}

pub struct RandomizerBuiltin;
impl<C: BaseWorld> IhdlBuiltin<C> for RandomizerBuiltin
where
    C::Item: From<Randomizer>
{
    fn path(&self) -> &'static str {
        "MHG.Randomizer"
    }

    fn resolve_ports(
        &self,
        generics: &HashMap<Rc<str>, u16>,
        config: &ProjectConfig
    ) -> (
        SmallVec<[PortSpec; 3]>,
        SmallVec<[GenericResolutionError; 1]>
    ) {
        let errors = generics
            .iter()
            .map(|(k, v)| GenericResolutionError::Unknown(k.clone()))
            .collect::<SmallVec<_>>();
        let ports = smallvec![SINGLE_IN, SINGLE_OUT];
        (ports, errors)
    }

    fn cells_size(&self, generics: &HashMap<Rc<str>, u16>, config: &ProjectConfig) -> (i32, i32) {
        (1, if config.compact_circuits { 1 } else { 3 })
    }

    fn instantiate_into(
        &self,
        generics: &HashMap<Rc<str>, u16>,
        config: &ProjectConfig,
        mut world_placement: WorldPlacement<C>
    ) -> SmallVec<[ComponentHandle; 2]> {
        if config.compact_circuits {
            smallvec![world_placement.resolve(Randomizer, world_placement.offset, UP)]
        } else {
            smallvec![world_placement.resolve(Randomizer, world_placement.offset + ONE_FORWARD, UP)]
        }
    }

    fn address(
        &self,
        generics: &HashMap<Rc<str>, u16>,
        config: &ProjectConfig,
        port: u16,
        bit: u16
    ) -> (i32, Pin) {
        if port == 0 {
            (0, Pin::create(PinType::Input, 0))
        } else {
            (0, Pin::create(PinType::Output, 0))
        }
    }

    fn port_id(&self, generics: &HashMap<Rc<str>, u16>, config: &ProjectConfig, port: &str) -> u16 {
        if port == "In" { 0 } else { 1 }
    }
}

impl<C: BaseWorld> BuiltinSet<C> for RandomizerBuiltin
where
    C::Item: From<Randomizer>
{
    fn create() -> Vec<Box<dyn IhdlBuiltin<C>>> {
        vec![Box::new(RandomizerBuiltin)]
    }
}

pub struct RelayBuiltin;
impl<C: BaseWorld> IhdlBuiltin<C> for RelayBuiltin
where
    C::Item: From<Relay>
{
    fn path(&self) -> &'static str {
        "MHG.Relay"
    }

    fn resolve_ports(
        &self,
        generics: &HashMap<Rc<str>, u16>,
        config: &ProjectConfig
    ) -> (
        SmallVec<[PortSpec; 3]>,
        SmallVec<[GenericResolutionError; 1]>
    ) {
        let errors = generics
            .iter()
            .map(|(k, v)| GenericResolutionError::Unknown(k.clone()))
            .collect::<SmallVec<_>>();
        let ports = smallvec![
            PortSpec {
                name: "Gate",
                width: 1,
                direction: PortDirection::In
            },
            PortSpec {
                name: "A",
                width: 1,
                direction: PortDirection::Inout
            },
            PortSpec {
                name: "B",
                width: 1,
                direction: PortDirection::Inout
            }
        ];
        (ports, errors)
    }

    fn cells_size(&self, generics: &HashMap<Rc<str>, u16>, config: &ProjectConfig) -> (i32, i32) {
        (1, if config.compact_circuits { 2 } else { 4 })
    }

    fn instantiate_into(
        &self,
        generics: &HashMap<Rc<str>, u16>,
        config: &ProjectConfig,
        mut world_placement: WorldPlacement<C>
    ) -> SmallVec<[ComponentHandle; 2]> {
        if config.compact_circuits {
            smallvec![world_placement.resolve(Relay(false), world_placement.offset, UP)]
        } else {
            smallvec![world_placement.resolve(
                Relay(false),
                world_placement.offset + ONE_FORWARD,
                UP
            )]
        }
    }

    fn address(
        &self,
        generics: &HashMap<Rc<str>, u16>,
        config: &ProjectConfig,
        port: u16,
        bit: u16
    ) -> (i32, Pin) {
        if port == 0 {
            (0, Pin::create(PinType::Input, 0))
        } else if port == 1 {
            (0, Pin::create(PinType::Input, 1))
        } else {
            (0, Pin::create(PinType::Input, 2))
        }
    }

    fn port_id(&self, generics: &HashMap<Rc<str>, u16>, config: &ProjectConfig, port: &str) -> u16 {
        if port == "Gate" {
            0
        } else if port == "A" {
            1
        } else {
            2
        }
    }
}

impl<C: BaseWorld> BuiltinSet<C> for RelayBuiltin
where
    C::Item: From<Relay>
{
    fn create() -> Vec<Box<dyn IhdlBuiltin<C>>> {
        vec![Box::new(RelayBuiltin)]
    }
}

pub struct BufferBuiltin;
impl<C: BaseWorld> IhdlBuiltin<C> for BufferBuiltin
where
    C::Item: From<Buffer>
{
    fn path(&self) -> &'static str {
        "MHG.Buffer"
    }

    fn resolve_ports(
        &self,
        generics: &HashMap<Rc<str>, u16>,
        config: &ProjectConfig
    ) -> (
        SmallVec<[PortSpec; 3]>,
        SmallVec<[GenericResolutionError; 1]>
    ) {
        let errors = generics
            .iter()
            .map(|(k, v)| GenericResolutionError::Unknown(k.clone()))
            .collect::<SmallVec<_>>();
        let ports = smallvec![SINGLE_IN, SINGLE_OUT];
        (ports, errors)
    }

    fn cells_size(&self, generics: &HashMap<Rc<str>, u16>, config: &ProjectConfig) -> (i32, i32) {
        (1, if config.compact_circuits { 1 } else { 3 })
    }

    fn instantiate_into(
        &self,
        generics: &HashMap<Rc<str>, u16>,
        config: &ProjectConfig,
        mut world_placement: WorldPlacement<C>
    ) -> SmallVec<[ComponentHandle; 2]> {
        if config.compact_circuits {
            smallvec![world_placement.resolve(Buffer, world_placement.offset, UP)]
        } else {
            smallvec![world_placement.resolve(Buffer, world_placement.offset + ONE_FORWARD, UP)]
        }
    }

    fn address(
        &self,
        generics: &HashMap<Rc<str>, u16>,
        config: &ProjectConfig,
        port: u16,
        bit: u16
    ) -> (i32, Pin) {
        if port == 0 {
            (0, Pin::create(PinType::Input, 0))
        } else {
            (0, Pin::create(PinType::Output, 0))
        }
    }

    fn port_id(&self, generics: &HashMap<Rc<str>, u16>, config: &ProjectConfig, port: &str) -> u16 {
        if port == "In" { 0 } else { 1 }
    }
}

impl<C: BaseWorld> BuiltinSet<C> for BufferBuiltin
where
    C::Item: From<Buffer>
{
    fn create() -> Vec<Box<dyn IhdlBuiltin<C>>> {
        vec![Box::new(BufferBuiltin)]
    }
}

pub struct FastBufferBuiltin;
impl<C: BaseWorld> IhdlBuiltin<C> for FastBufferBuiltin
where
    C::Item: From<FastBuffer>
{
    fn path(&self) -> &'static str {
        "MHG.FastBuffer"
    }

    fn resolve_ports(
        &self,
        generics: &HashMap<Rc<str>, u16>,
        config: &ProjectConfig
    ) -> (
        SmallVec<[PortSpec; 3]>,
        SmallVec<[GenericResolutionError; 1]>
    ) {
        let errors = generics
            .iter()
            .map(|(k, v)| GenericResolutionError::Unknown(k.clone()))
            .collect::<SmallVec<_>>();
        let ports = smallvec![SINGLE_IN, SINGLE_OUT];
        (ports, errors)
    }

    fn cells_size(&self, generics: &HashMap<Rc<str>, u16>, config: &ProjectConfig) -> (i32, i32) {
        (1, if config.compact_circuits { 2 } else { 4 })
    }

    fn instantiate_into(
        &self,
        generics: &HashMap<Rc<str>, u16>,
        config: &ProjectConfig,
        mut world_placement: WorldPlacement<C>
    ) -> SmallVec<[ComponentHandle; 2]> {
        if config.compact_circuits {
            smallvec![world_placement.resolve(FastBuffer, world_placement.offset, UP)]
        } else {
            smallvec![world_placement.resolve(FastBuffer, world_placement.offset + ONE_FORWARD, UP)]
        }
    }

    fn address(
        &self,
        generics: &HashMap<Rc<str>, u16>,
        config: &ProjectConfig,
        port: u16,
        bit: u16
    ) -> (i32, Pin) {
        if port == 0 {
            (0, Pin::create(PinType::Input, 0))
        } else {
            (0, Pin::create(PinType::Input, 1))
        }
    }

    fn port_id(&self, generics: &HashMap<Rc<str>, u16>, config: &ProjectConfig, port: &str) -> u16 {
        if port == "In" { 0 } else { 1 }
    }

    fn disable_multiout(&self) -> bool {
        true
    }
}

impl<C: BaseWorld> BuiltinSet<C> for FastBufferBuiltin
where
    C::Item: From<FastBuffer>
{
    fn create() -> Vec<Box<dyn IhdlBuiltin<C>>> {
        vec![Box::new(FastBufferBuiltin)]
    }
}

pub type CircuitryBuiltins = (
    InverterBuiltin,
    AndGateBuiltin,
    XorGateBuiltin,
    DelayerBuiltin,
    DLatchBuiltin,
    RandomizerBuiltin,
    RelayBuiltin,
    FastBufferBuiltin,
    BufferBuiltin
);
