use crate::{
    ast::{
        AstNode,
        Doc,
        attribute::ParsedAttributed,
        leaf::ihdl_path::IhdlPath,
        statement::module::ParsedAttributedModuleStatement,
    },
    data::file::Coordinate,
    utilities::TreeBuilderExtensions,
};
use derive_where::derive_where;
use ihdl_macros::CloneIn;
use pretty::{Arena, DocAllocator, docs};
use ptree::TreeBuilder;

#[derive(Debug, Clone, Copy, CloneIn)]
#[derive_where(PartialEq, Eq, Hash)]
pub struct ParsedModule<'a> {
    #[derive_where(skip)]
    pub location: Coordinate,
    pub path: IhdlPath<'a>,
    pub statements: &'a [ParsedAttributedModuleStatement<'a>]
}

impl AstNode for ParsedModule<'_> {
    type Context = lasso::Rodeo;

    fn location(self) -> Coordinate {
        self.location
    }

    fn to_doc<'a>(self, alloc: &'a Arena<'a>, context: &Self::Context) -> Doc<'a> {
        let header = docs![alloc, "module ", self.path.to_doc(alloc, context), ";"];

        let stmts = alloc.intersperse(
            self.statements.iter().map(|s| s.to_doc(alloc, context)),
            alloc.hardline()
        );

        if self.statements.is_empty() {
            header
        } else {
            docs![alloc, header, alloc.hardline(), stmts]
        }
    }

    fn build_node(self, builder: &mut TreeBuilder, context: &Self::Context) {
        builder.begin("Module");
        builder.begin("Name");
        self.path.build_node(builder, context);
        builder.end_child();
        builder.begin("Statements");
        for v in self.statements {
            v.build_node(builder, context);
        }
        builder.end_child();
        builder.end_child();
    }
}

pub type ParsedRoot<'a> = ParsedAttributed<'a, ParsedModule<'a>>;

#[macro_export]
macro_rules! module {
    ($path:pat, $statements:pat) => {
        $crate::ast::root::ParsedModule {
            path: $path,
            statements: $statements,
            ..
        }
    }
}
pub use module;
