use crate::data_types::BitString;
use ihdl_common::Located;
use ptree::TreeBuilder;
use std::{fmt::Display, rc::Rc};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum BaseType {
    Bit
}

impl Display for BaseType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            BaseType::Bit => write!(f, "bit")
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PortDirection {
    In,
    Out,
    Inout
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ConnectionType {
    SingleNet,
    MultiNet
}

impl Display for PortDirection {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            PortDirection::In => write!(f, "in"),
            PortDirection::Out => write!(f, "out"),
            PortDirection::Inout => write!(f, "inout")
        }
    }
}

pub enum NodeData {
    Error,
    // ModuleDeclaration(Vec<Rc<str>>),
    ModuleDeclaration {
        path: Rc<str>,
        statements: Vec<Node>
    },
    ImportStatement {
        path: Rc<str>,
        ident: Rc<str>
    },
    SignalName(Rc<str>),

    BaseType(BaseType),
    PortDirection(PortDirection),

    VectorType {
        base: Box<Node>,
        range: Box<Node>
    },

    Range {
        from: u16,
        down_to: u16
    },

    Port {
        direction: Box<Node>,
        ty: Box<Node>,
        name: Rc<str>
    },

    Signal {
        ty: Box<Node>,
        name: Rc<str>
    },

    InferredSignal {
        name: Rc<str>,
        from: Box<Node>
    },

    SignalVector {
        base: Box<Node>,
        range: Box<Node>
    },

    Concatenation(Box<Node>, Box<Node>),
    Aliasing(Box<Node>, Box<Node>),
    Routing(Box<Node>, Box<Node>),

    Instantiation {
        name: Rc<str>,
        template: Rc<str>,
        generics: Vec<Node>,
        connections: Vec<Node>
    },

    Generic {
        name: Rc<str>,
        value: u16
    },

    Connection {
        name: Rc<str>,
        to: Box<Node>,
        ty: ConnectionType
    },

    BitString(BitString),
    NoConnection
}

// pub struct Node {
//     pub coordinate: Coordinate,
//     pub data: NodeData
// }

pub type Node = Located<NodeData>;

pub trait NodeExtensions {
    fn print_tree(&self);
    fn to_tree_string(&self) -> String;
    fn build_tree(&self, tree: &mut TreeBuilder);
}

impl NodeExtensions for Node {
    fn print_tree(&self) {
        let mut tree = TreeBuilder::new(String::new());
        NodeExtensions::build_tree(self, &mut tree);
        ptree::print_tree(&tree.build()).unwrap();
    }

    fn to_tree_string(&self) -> String {
        let mut tree = TreeBuilder::new(String::new());
        NodeExtensions::build_tree(self, &mut tree);
        let mut buf = Vec::new();
        ptree::write_tree(&tree.build(), &mut buf).unwrap();
        String::from_utf8(buf).unwrap()
    }

    fn build_tree(&self, tree: &mut TreeBuilder) {
        match &self.value {
            NodeData::Error => {
                tree.add_empty_child("<error>".to_owned());
            }
            NodeData::ModuleDeclaration { path, statements } => {
                tree.begin_child(format!("Module({path})"));
                for stmt in statements {
                    stmt.build_tree(tree);
                }
                tree.end_child();
            }
            NodeData::ImportStatement { path, ident } => {
                tree.add_empty_child(format!("Import({path} as {ident})"));
            }
            NodeData::SignalName(s) => {
                tree.add_empty_child(format!("SignalName({s})"));
            }
            NodeData::BaseType(b) => {
                tree.add_empty_child(format!("BaseType({b})"));
            }
            NodeData::PortDirection(p) => {
                tree.add_empty_child(format!("PortDirection({p})"));
            }
            NodeData::VectorType { base, range } => {
                tree.begin_child("VectorType()".to_owned());
                base.build_tree(tree);
                range.build_tree(tree);
                tree.end_child();
            }
            NodeData::Range { from, down_to } => {
                tree.add_empty_child(format!("Range({from}:{down_to})"));
            }
            NodeData::Port {
                direction,
                ty,
                name
            } => {
                tree.begin_child(format!("Port({name})"));
                direction.build_tree(tree);
                ty.build_tree(tree);
                tree.end_child();
            }
            NodeData::Signal { ty, name } => {
                tree.begin_child(format!("Signal({name})"));
                ty.build_tree(tree);
                tree.end_child();
            }
            NodeData::InferredSignal { name, from } => {
                tree.begin_child(format!("InferredSignal({name})"));
                from.build_tree(tree);
                tree.end_child();
            }
            NodeData::SignalVector { base, range } => {
                tree.begin_child("SignalVector([:])".to_string());
                base.build_tree(tree);
                range.build_tree(tree);
                tree.end_child();
            }
            NodeData::Concatenation(a, b) => {
                tree.begin_child("Concatenation(..)".to_string());
                a.build_tree(tree);
                b.build_tree(tree);
                tree.end_child();
            }
            NodeData::Aliasing(a, b) => {
                tree.begin_child("Aliasing(||)".to_string());
                a.build_tree(tree);
                b.build_tree(tree);
                tree.end_child();
            }
            NodeData::Routing(a, b) => {
                tree.begin_child("Routing(:=)".to_string());
                a.build_tree(tree);
                b.build_tree(tree);
                tree.end_child();
            }
            NodeData::Instantiation {
                name,
                template,
                generics,
                connections
            } => {
                tree.begin_child(format!("Instantiation({name}: {template})"));
                if !generics.is_empty() {
                    tree.begin_child("Generics".to_string());
                    for g in generics {
                        g.build_tree(tree);
                    }
                    tree.end_child();
                }
                tree.begin_child("Connections".to_string());
                for c in connections {
                    c.build_tree(tree);
                }
                tree.end_child();
                tree.end_child();
            }
            NodeData::Generic { name, value } => {
                tree.add_empty_child(format!("Generic({name} := {value})"));
            }
            NodeData::Connection { name, to, ty } => {
                tree.begin_child(format!(
                    "Connection({name},{})",
                    match ty {
                        ConnectionType::SingleNet => "single-net",
                        ConnectionType::MultiNet => "multi-net"
                    }
                ));
                to.build_tree(tree);
                tree.end_child();
            }
            NodeData::BitString(bs) => {
                tree.add_empty_child(format!("BitString({bs})"));
            }
            NodeData::NoConnection => {
                tree.add_empty_child("NoConnection()".to_string());
            }
        }
    }
}
