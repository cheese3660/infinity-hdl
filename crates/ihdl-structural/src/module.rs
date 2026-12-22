use crate::{
    builtin::IhdlBuiltin,
    netlist::{LocalNetId, LocalNetMember},
    world_builder::BaseWorld,
};
use ihdl_common::{Coordinate, ast::PortDir};
use smallvec::SmallVec;
use std::{collections::HashMap, rc::Rc};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PortSpec {
    pub name: &'static str,
    pub direction: PortDir,
    pub width: u16
}

pub enum GenericResolutionError {
    MissingRequired(&'static str),
    OutOfBounds {
        which: &'static str,
        lower_bound: i64, // Inclusive
        upper_bound: i64  // Inclusive
    },
    Unknown(Rc<str>)
}

pub enum Module<C: BaseWorld> {
    Builtin(Box<dyn IhdlBuiltin<C>>),
    Structural(StructuralModule<C>)
}

pub enum PortLocation {
    Auto,
    Left(Option<i32>),
    Right(Option<i32>),
    Top(Option<i32>),
    Bottom(Option<i32>)
}

pub struct StructuralPort {
    pub name: Rc<str>,
    pub definition_location: Coordinate,
    pub direction: PortDir,
    pub size: u16,
    pub location: PortLocation,
    pub allow_multi_net: bool
}

// What goes into a structural model?
// Well, its first net reduction
pub struct StructuralModule<C: BaseWorld> {
    pub imports: HashMap<Rc<str>, Rc<Module<C>>>,
    pub port_connections: HashMap<Rc<str>, SmallVec<[LocalNetId; 2]>>,
    // Each port has their definition coordinate stored for error handling purposes
    pub port_specs: Vec<StructuralPort>,
    // An instantiation is an id for what module is being instantiated
    pub instantiations: HashMap<Rc<str>, (Rc<str>, HashMap<Rc<str>, u16>)>,
    pub local_nets: Vec<Vec<LocalNetMember>>
}

impl<C: BaseWorld> Module<C> {
    pub fn dump(&self) {
        match self {
            Module::Builtin(_) => println!("(builtin)"),
            Module::Structural(s) => {
                println!("  imports:");
                for (id, _) in s.imports.iter() {
                    println!("    {id}");
                }
                println!("  ports:");
                for p in s.port_specs.iter() {
                    println!(
                        "    {}: {} of size {}",
                        p.name,
                        match p.direction {
                            PortDir::In => "in",
                            PortDir::Out => "out",
                            PortDir::Inout => "inout"
                        },
                        p.size
                    )
                }
                println!("  instantiations:");
                for (name, (module, generics)) in s.instantiations.iter() {
                    if generics.len() == 0 {
                        println!("    {name}: {module}")
                    } else {
                        println!(
                            "    {name}: {module}<{}>",
                            generics
                                .iter()
                                .map(|(name, value)| format!("{name} := {value}"))
                                .collect::<Vec<_>>()
                                .join(", ")
                        )
                    }
                }
                println!("  local nets:");
                for (id, members) in s.local_nets.iter().enumerate() {
                    println!("    {id}:");
                    for member in members.iter() {
                        match member {
                            LocalNetMember::Port { name, bit } => println!("      {name}[{bit}]"),
                            LocalNetMember::Instance { name, port, bit } => {
                                println!("      {name}.{port}[{bit}]")
                            }
                            LocalNetMember::One => println!("      '1'"),
                            LocalNetMember::InstanceMulti { name, port, bit } => {
                                println!("      {name}.{port}[{bit}] (multi)")
                            }
                        }
                    }
                }
            }
        }
    }
}
