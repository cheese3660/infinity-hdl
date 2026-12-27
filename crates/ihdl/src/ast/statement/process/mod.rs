use crate::{
    ast::{
        AstNode,
        Doc,
        attribute::ParsedAttributed,
        expression::ParsedExpression,
        leaf::ident::Ident,
        statement::{
            Nop,
            ParseError,
            constant::ParsedConstant,
            process::{
                block::ParsedBlock,
                for_loop::ParsedForLoop,
                if_statement::ParsedIf,
                match_statement::ParsedMatch,
                reg_decl::ParsedRegDecl,
                reg_init::ParsedRegInit,
                reg_update::ParsedRegUpdate,
                var_assign::ParsedVarAssign,
                var_decl::ParsedVarDecl,
                var_init::ParsedVarInit,
            },
            route::ParsedRoute,
        },
    },
    data::file::Coordinate,
    utilities::TreeBuilderExtensions,
};
use derive_where::derive_where;
use ihdl_macros::CloneIn;
use pretty::{Arena, DocAllocator, docs};
use ptree::TreeBuilder;

pub mod block;
pub mod for_loop;
pub mod if_statement;
pub mod match_statement;
pub mod reg_decl;
pub mod reg_init;
pub mod reg_update;
pub mod var_assign;
pub mod var_decl;
pub mod var_init;

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq, CloneIn)]
pub enum ParsedTopLevelProcessStatement<'a> {
    RegDecl(ParsedRegDecl<'a>),
    RegInit(ParsedRegInit<'a>),
    Route(ParsedRoute<'a>),
    General(ParsedProcessStatement<'a>)
}

impl AstNode for ParsedTopLevelProcessStatement<'_> {
    type Context = lasso::Rodeo;

    fn location(self) -> Coordinate {
        match self {
            Self::RegDecl(r) => r.location,
            Self::RegInit(i) => i.location,
            Self::Route(r) => r.location,
            Self::General(g) => g.location()
        }
    }

    fn to_doc<'a>(self, alloc: &'a Arena<'a>, context: &Self::Context) -> Doc<'a> {
        match self {
            Self::RegDecl(r) => r.to_doc(alloc, context),
            Self::RegInit(i) => i.to_doc(alloc, context),
            Self::Route(r) => r.to_doc(alloc, context),
            Self::General(g) => g.to_doc(alloc, context)
        }
    }

    fn build_node(self, builder: &mut TreeBuilder, context: &Self::Context) {
        match self {
            Self::RegDecl(r) => r.build_node(builder, context),
            Self::RegInit(i) => i.build_node(builder, context),
            Self::Route(r) => r.build_node(builder, context),
            Self::General(g) => g.build_node(builder, context)
        }
    }
}
pub type ParsedAttributedTopLevelProcessStatement<'a> =
    ParsedAttributed<'a, ParsedTopLevelProcessStatement<'a>>;

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq, CloneIn)]
pub enum ParsedProcessStatement<'a> {
    Constant(ParsedConstant<'a>),
    VarDecl(ParsedVarDecl<'a>),
    VarInit(ParsedVarInit<'a>),
    VarAssign(ParsedVarAssign<'a>),
    RegUpdate(ParsedRegUpdate<'a>),
    Block(ParsedBlock<'a>),
    ForLoop(ParsedForLoop<'a>),
    Match(ParsedMatch<'a>),
    If(ParsedIf<'a>),
    Nop(Nop),
    Error(ParseError)
}

impl AstNode for ParsedProcessStatement<'_> {
    type Context = lasso::Rodeo;

    fn location(self) -> Coordinate {
        match self {
            Self::Constant(c) => c.location,
            Self::VarDecl(v) => v.location,
            Self::VarInit(v) => v.location,
            Self::VarAssign(v) => v.location,
            Self::RegUpdate(r) => r.location,
            Self::Block(b) => b.location,
            Self::ForLoop(f) => f.location,
            Self::Match(m) => m.location,
            Self::If(i) => i.location,
            Self::Nop(n) => n.location,
            Self::Error(e) => e.location
        }
    }

    fn to_doc<'a>(self, alloc: &'a Arena<'a>, context: &Self::Context) -> Doc<'a> {
        match self {
            Self::Constant(c) => c.to_doc(alloc, context),
            Self::VarDecl(v) => v.to_doc(alloc, context),
            Self::VarInit(v) => v.to_doc(alloc, context),
            Self::VarAssign(v) => v.to_doc(alloc, context),
            Self::RegUpdate(r) => r.to_doc(alloc, context),
            Self::Block(b) => b.to_doc(alloc, context),
            Self::ForLoop(f) => f.to_doc(alloc, context),
            Self::Match(m) => m.to_doc(alloc, context),
            Self::If(i) => i.to_doc(alloc, context),
            Self::Nop(n) => n.to_doc(alloc, &()),
            Self::Error(e) => e.to_doc(alloc, &())
        }
    }

    fn build_node(self, builder: &mut TreeBuilder, context: &Self::Context) {
        match self {
            Self::Constant(c) => c.build_node(builder, context),
            Self::VarDecl(v) => v.build_node(builder, context),
            Self::VarInit(v) => v.build_node(builder, context),
            Self::VarAssign(v) => v.build_node(builder, context),
            Self::RegUpdate(r) => r.build_node(builder, context),
            Self::Block(b) => b.build_node(builder, context),
            Self::ForLoop(f) => f.build_node(builder, context),
            Self::Match(m) => m.build_node(builder, context),
            Self::If(i) => i.build_node(builder, context),
            Self::Nop(n) => n.build_node(builder, &()),
            Self::Error(e) => e.build_node(builder, &())
        }
    }
}

pub type ParsedAttributedProcessStatement<'a> = ParsedAttributed<'a, ParsedProcessStatement<'a>>;

#[derive(Debug, Clone, Copy, CloneIn)]
#[derive_where(PartialEq, Eq, Hash)]
pub struct ParsedProcess<'a> {
    #[derive_where(skip)]
    pub location: Coordinate,
    pub name: Ident,
    pub sensitivity: Option<ParsedExpression<'a>>,
    pub body: &'a [ParsedAttributedTopLevelProcessStatement<'a>]
}

impl AstNode for ParsedProcess<'_> {
    type Context = lasso::Rodeo;
    fn location(self) -> Coordinate {
        self.location
    }

    fn to_doc<'a>(self, alloc: &'a Arena<'a>, context: &Self::Context) -> Doc<'a> {
        let header = docs![alloc, self.name.to_doc(alloc, context), ": process"];
        let header = if let Some(sensitivity) = self.sensitivity {
            docs![
                alloc,
                header,
                "(",
                docs![
                    alloc,
                    alloc.line_(),
                    sensitivity.to_doc(alloc, context),
                    alloc.line_()
                ]
                .nest(4),
                ")"
            ]
            .group()
        } else {
            docs![alloc, header, "(", ")"]
        };
        let body = alloc.intersperse(
            self.body.iter().map(|x| x.to_doc(alloc, context)),
            alloc.hardline()
        );

        if self.body.is_empty() {
            docs![alloc, header, alloc.hardline(), "{", alloc.hardline(), "}"]
        } else {
            docs![
                alloc,
                header,
                alloc.hardline(),
                "{",
                docs![alloc, alloc.hardline(), body].nest(4),
                alloc.hardline(),
                "}",
            ]
        }
    }

    fn build_node(self, builder: &mut TreeBuilder, context: &Self::Context) {
        builder.begin("Process");
        self.name.build_node(builder, context);
        if let Some(sens) = &self.sensitivity {
            builder.begin("Sensitivity");
            sens.build_node(builder, context);
            builder.end_child();
        }
        if !self.body.is_empty() {
            builder.begin("Body");
            for stmt in self.body {
                stmt.build_node(builder, context);
            }
            builder.end_child();
        }
        builder.end_child();
    }
}

#[macro_export]
macro_rules! top_level_process_statement {
    ($variant:ident, $statement:pat) => {
        $crate::ast::statement::process::ParsedTopLevelProcessStatement::$variant($statement)
    }
}
pub use top_level_process_statement;

#[macro_export]
macro_rules! process_statement {
    ($variant:ident, $statement:pat) => {
        $crate::ast::statement::process::ParsedProcessStatement::$variant($statement)
    }
}
pub use process_statement;

#[macro_export]
macro_rules! process {
    ($name:pat, $sensitivity:pat, $body:pat) => {
        $crate::ast::statement::process::ParsedProcess {
            name: $name,
            sensitivity: $sensitivity,
            body: $body,
            ..
        }
    }
}
pub use process;
