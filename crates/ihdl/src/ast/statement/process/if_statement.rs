use crate::{
    ast::{AstNode, Doc, expression::ParsedExpression, statement::process::block::ParsedBlock},
    data::file::Coordinate,
    utilities::TreeBuilderExtensions,
};
use derive_where::derive_where;
use ihdl_macros::CloneIn;
use pretty::{Arena, DocAllocator, docs};
use ptree::TreeBuilder;

#[derive(Debug, Clone, Copy, CloneIn)]
#[derive_where(PartialEq, Eq, Hash)]
pub struct ParsedIf<'a> {
    #[derive_where(skip)]
    pub location: Coordinate,
    pub condition: ParsedExpression<'a>,
    pub then: ParsedBlock<'a>,
    pub elifs: &'a [(ParsedExpression<'a>, ParsedBlock<'a>)],
    pub els: Option<ParsedBlock<'a>>
}

impl AstNode for ParsedIf<'_> {
    type Context = lasso::Rodeo;

    fn location(self) -> Coordinate {
        self.location
    }

    fn to_doc<'a>(self, alloc: &'a Arena<'a>, context: &Self::Context) -> Doc<'a> {
        let mut docs = docs![
            alloc,
            "if ",
            self.condition.to_doc(alloc, context),
            alloc.hardline(),
            self.then.to_doc(alloc, context),
        ];

        for (cond, els) in self.elifs {
            docs = docs![
                alloc,
                docs,
                " else if ",
                cond.to_doc(alloc, context),
                alloc.hardline(),
                els.to_doc(alloc, context),
            ];
        }

        if let Some(els) = &self.els {
            docs = docs![
                alloc,
                docs,
                "else",
                alloc.hardline(),
                els.to_doc(alloc, context)
            ];
        };
        docs
    }

    fn build_node(self, builder: &mut TreeBuilder, context: &Self::Context) {
        builder.begin("If");
        self.condition.build_node(builder, context);
        builder.begin("Then");
        self.then.build_node(builder, context);
        builder.end_child();
        for (cond, body) in self.elifs {
            builder.begin("ElseIf");
            cond.build_node(builder, context);
            builder.begin("Then");
            body.build_node(builder, context);
            builder.end_child();
            builder.end_child();
        }

        if let Some(e) = &self.els {
            builder.begin("Else");
            e.build_node(builder, context);
            builder.end_child();
        }
        builder.end_child();
    }
}

#[macro_export]
macro_rules! if_statement {
    ($condition:pat, $then:pat, $elifs:pat) => {
        $crate::if_statement!(@impl $condition, $then, $elifs, None)
    };

    ($condition:pat, $then:pat, $elifs:pat, $els:pat) => {
        $crate::if_statement!(@impl $condition, $then, $elifs, Some($els))
    };

    (@impl $condition:pat, $then:pat, $elifs:pat, $els:pat) => {
        $crate::ast::statement::process::if_statement::ParsedIf {
            condition: $condition,
            then: $then,
            elifs: $elifs,
            els: $els,
            ..
        }
    }
}
pub use if_statement;
