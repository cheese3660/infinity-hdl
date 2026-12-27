use crate::ast::statement::module::{import::ParsedImport, port::ParsedPort};

pub mod entity;
pub mod import;
pub mod port;
pub mod sig_decl;
pub mod sig_init;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ModuleStatement<'a> {
    Import(ParsedImport<'a>),
    Port(ParsedPort<'a>)
}
