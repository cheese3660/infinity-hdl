use std::rc::Rc;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Ord, PartialOrd, Hash)]
pub struct GlobalNetId(pub usize);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Ord, PartialOrd, Hash)]
pub struct LocalNetId(pub usize);

pub enum LocalNetMember {
    Port {
        name: Rc<str>,
        bit: u16
    },
    Instance {
        name: Rc<str>,
        port: Rc<str>,
        bit: u16
    },
    // Meant to not join the same net as other instance members, only allowed on builtin
    // components in SIHDL
    InstanceMulti {
        name: Rc<str>,
        port: Rc<str>,
        bit: u16
    },
    // Notes that this is a "one" net, id est, it is always driven high
    One
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GlobalNetMember {
    Port { id: u16, bit: u16 },
    Instance { id: u32, port: u16, bit: u16 },
    One
}
