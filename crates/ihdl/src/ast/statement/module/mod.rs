use crate::{
    ast::{
        AstNode,
        Doc,
        attribute::ParsedAttributed,
        statement::{
            Nop,
            ParseError,
            constant::ParsedConstant,
            module::{
                entity::ParsedEntity,
                import::ParsedImport,
                port::ParsedPort,
                sig_decl::ParsedSigDecl,
                sig_init::ParsedSigInit,
            },
            process::ParsedProcess,
            route::ParsedRoute,
        },
    },
    data::file::Coordinate,
};
use ihdl_macros::CloneIn;
use pretty::Arena;
use ptree::TreeBuilder;

pub mod entity;
pub mod import;
pub mod port;
pub mod sig_decl;
pub mod sig_init;

/// This represents a first parsing of a module statement
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, CloneIn)]
pub enum ParsedModuleStatement<'a> {
    Import(ParsedImport<'a>),
    Port(ParsedPort<'a>),
    SignalDeclaration(ParsedSigDecl<'a>),
    SignalInitialization(ParsedSigInit<'a>),
    Constant(ParsedConstant<'a>),
    Route(ParsedRoute<'a>),
    Entity(ParsedEntity<'a>),
    Process(ParsedProcess<'a>),
    Nop(Nop),
    Error(ParseError)
}

impl AstNode for ParsedModuleStatement<'_> {
    type Context = lasso::Rodeo;

    fn location(self) -> Coordinate {
        match self {
            Self::Import(i) => i.location,
            Self::Port(p) => p.location,
            Self::SignalDeclaration(s) => s.location,
            Self::SignalInitialization(s) => s.location,
            Self::Constant(c) => c.location,
            Self::Route(r) => r.location,
            Self::Entity(e) => e.location,
            Self::Process(p) => p.location,
            Self::Nop(n) => n.location,
            Self::Error(e) => e.location
        }
    }

    fn to_doc<'a>(self, alloc: &'a Arena<'a>, context: &Self::Context) -> Doc<'a> {
        match self {
            Self::Import(i) => i.to_doc(alloc, context),
            Self::Port(p) => p.to_doc(alloc, context),
            Self::SignalDeclaration(s) => s.to_doc(alloc, context),
            Self::SignalInitialization(s) => s.to_doc(alloc, context),
            Self::Constant(c) => c.to_doc(alloc, context),
            Self::Route(r) => r.to_doc(alloc, context),
            Self::Entity(e) => e.to_doc(alloc, context),
            Self::Process(p) => p.to_doc(alloc, context),
            Self::Nop(n) => n.to_doc(alloc, &()),
            Self::Error(e) => e.to_doc(alloc, &())
        }
    }

    fn build_node(self, builder: &mut TreeBuilder, context: &Self::Context) {
        match self {
            Self::Import(i) => i.build_node(builder, context),
            Self::Port(p) => p.build_node(builder, context),
            Self::SignalDeclaration(s) => s.build_node(builder, context),
            Self::SignalInitialization(s) => s.build_node(builder, context),
            Self::Constant(c) => c.build_node(builder, context),
            Self::Route(r) => r.build_node(builder, context),
            Self::Entity(e) => e.build_node(builder, context),
            Self::Process(p) => p.build_node(builder, context),
            Self::Nop(n) => n.build_node(builder, &()),
            Self::Error(e) => e.build_node(builder, &())
        }
    }
}

pub type ParsedAttributedModuleStatement<'a> = ParsedAttributed<'a, ParsedModuleStatement<'a>>;

#[macro_export]
macro_rules! module_statement {
    ($variant:ident, $statement:pat) => {
        $crate::ast::statement::module::ParsedModuleStatement::$variant($statement)
    }
}
pub use module_statement;
