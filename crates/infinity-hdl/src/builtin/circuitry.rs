use crate::{builtin::Builtin, comptime_elaborate::CompileTimeValue, utilities::PortInformation};
use ihdl_common::{IhdlNumber, parser::Interner};
use std::{collections::HashMap, rc::Rc};

#[derive(Default)]
pub struct InverterBuiltin;

fn generic_number_or_default(
    generics: &HashMap<Rc<str>, CompileTimeValue>,
    key: &'static str,
    default: IhdlNumber
) -> IhdlNumber {
    match generics.get(key).cloned() {
        Some(CompileTimeValue::Number(number)) => number,
        _ => default
    }
}

impl Builtin for InverterBuiltin {
    fn path(&self) -> &'static str {
        "MHG.Inverter"
    }

    fn get_ports(
        &self,
        generics: &HashMap<Rc<str>, CompileTimeValue>,
        interner: &mut Interner
    ) -> HashMap<Rc<str>, PortInformation> {
        HashMap::from([
            (interner.intern("In"), PortInformation::peg(1)),
            (interner.intern("Out"), PortInformation::blotter(1))
        ])
    }
}

#[derive(Default)]
pub struct XorGateBuiltin;
impl Builtin for XorGateBuiltin {
    fn path(&self) -> &'static str {
        "MHG.XorGate"
    }

    fn get_ports(
        &self,
        generics: &HashMap<Rc<str>, CompileTimeValue>,
        interner: &mut Interner
    ) -> HashMap<Rc<str>, PortInformation> {
        HashMap::from([
            (interner.intern("A"), PortInformation::peg(1)),
            (interner.intern("B"), PortInformation::peg(1)),
            (interner.intern("Out"), PortInformation::blotter(1))
        ])
    }
}

#[derive(Default)]
pub struct AndGateBuiltin;
impl Builtin for AndGateBuiltin {
    fn path(&self) -> &'static str {
        "MHG.AndGate"
    }
    fn get_ports(
        &self,
        generics: &HashMap<Rc<str>, CompileTimeValue>,
        interner: &mut Interner
    ) -> HashMap<Rc<str>, PortInformation> {
        HashMap::from([
            (
                interner.intern("In"),
                PortInformation::peg(generic_number_or_default(generics, "InputCount", 2) as u16)
            ),
            (interner.intern("Out"), PortInformation::blotter(1))
        ])
    }
}

#[derive(Default)]
pub struct OrGateBuiltin;
impl Builtin for OrGateBuiltin {
    fn path(&self) -> &'static str {
        "MHG.OrGate"
    }

    fn get_ports(
        &self,
        generics: &HashMap<Rc<str>, CompileTimeValue>,
        interner: &mut Interner
    ) -> HashMap<Rc<str>, PortInformation> {
        HashMap::from([
            (interner.intern("A"), PortInformation::peg(1)),
            (interner.intern("B"), PortInformation::peg(1)),
            (interner.intern("Out"), PortInformation::blotter(1))
        ])
    }
}

#[derive(Default)]
pub struct DelayerBuiltin;
impl Builtin for DelayerBuiltin {
    fn path(&self) -> &'static str {
        "MHG.Delayer"
    }

    fn get_ports(
        &self,
        generics: &HashMap<Rc<str>, CompileTimeValue>,
        interner: &mut Interner
    ) -> HashMap<Rc<str>, PortInformation> {
        HashMap::from([
            (interner.intern("In"), PortInformation::peg(1)),
            (interner.intern("Out"), PortInformation::blotter(1))
        ])
    }
}

#[derive(Default)]
pub struct DLatchBuiltin;
impl Builtin for DLatchBuiltin {
    fn path(&self) -> &'static str {
        "MHG.DLatch"
    }

    fn get_ports(
        &self,
        generics: &HashMap<Rc<str>, CompileTimeValue>,
        interner: &mut Interner
    ) -> HashMap<Rc<str>, PortInformation> {
        HashMap::from([
            (interner.intern("In"), PortInformation::peg(1)),
            (interner.intern("Write"), PortInformation::peg(1)),
            (interner.intern("Out"), PortInformation::blotter(1))
        ])
    }
}

#[derive(Default)]
pub struct RandomizerBuiltin;
impl Builtin for RandomizerBuiltin {
    fn path(&self) -> &'static str {
        "MHG.Randomizer"
    }

    fn get_ports(
        &self,
        generics: &HashMap<Rc<str>, CompileTimeValue>,
        interner: &mut Interner
    ) -> HashMap<Rc<str>, PortInformation> {
        HashMap::from([
            (interner.intern("In"), PortInformation::peg(1)),
            (interner.intern("Out"), PortInformation::blotter(1))
        ])
    }
}

#[derive(Default)]
pub struct RelayBuiltin;
impl Builtin for RelayBuiltin {
    fn path(&self) -> &'static str {
        "MHG.Relay"
    }

    fn get_ports(
        &self,
        generics: &HashMap<Rc<str>, CompileTimeValue>,
        interner: &mut Interner
    ) -> HashMap<Rc<str>, PortInformation> {
        HashMap::from([
            (interner.intern("A"), PortInformation::peg(1)),
            (interner.intern("Gate"), PortInformation::peg(1)),
            (interner.intern("B"), PortInformation::peg(1))
        ])
    }
}

#[derive(Default)]
pub struct BufferBuiltin;
impl Builtin for BufferBuiltin {
    fn path(&self) -> &'static str {
        "MHG.Buffer"
    }

    fn get_ports(
        &self,
        generics: &HashMap<Rc<str>, CompileTimeValue>,
        interner: &mut Interner
    ) -> HashMap<Rc<str>, PortInformation> {
        HashMap::from([
            (interner.intern("In"), PortInformation::peg(1)),
            (interner.intern("Out"), PortInformation::blotter(1))
        ])
    }
}

#[derive(Default)]
pub struct FastBufferBuiltin;
impl Builtin for FastBufferBuiltin {
    fn path(&self) -> &'static str {
        "MHG.FastBuffer"
    }

    fn get_ports(
        &self,
        generics: &HashMap<Rc<str>, CompileTimeValue>,
        interner: &mut Interner
    ) -> HashMap<Rc<str>, PortInformation> {
        HashMap::from([
            (interner.intern("In"), PortInformation::peg(1)),
            (interner.intern("Out"), PortInformation::peg(1))
        ])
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
