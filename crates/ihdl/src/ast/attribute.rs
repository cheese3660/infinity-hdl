use crate::{
    ast::{AstNode, Doc, expression::ParsedExpression, leaf::ident::Ident},
    clone_in::CloneIn,
    data::file::Coordinate,
    utilities::TreeBuilderExtensions,
};
use derive_where::derive_where;
use pretty::{Arena, DocAllocator, docs};
use ptree::TreeBuilder;
use std::hash::Hash;

#[derive(Debug, Clone, Copy, CloneIn)]
#[derive_where(PartialEq, Eq, Hash)]
pub struct ParsedAttribute<'a> {
    #[derive_where(skip)]
    pub location: Coordinate,
    pub name: Ident,
    pub args: &'a [ParsedExpression<'a>]
}

impl AstNode for ParsedAttribute<'_> {
    type Context = lasso::Rodeo;

    fn location(self) -> Coordinate {
        self.location
    }

    fn to_doc<'a>(self, alloc: &'a Arena<'a>, context: &Self::Context) -> Doc<'a> {
        if self.args.is_empty() {
            self.name.to_doc(alloc, context)
        } else {
            docs![
                alloc,
                self.name.to_doc(alloc, context),
                "(",
                docs![
                    alloc,
                    alloc.line_(),
                    alloc.intersperse(
                        self.args.iter().map(|x| x.to_doc(alloc, context)),
                        docs![alloc, ",", alloc.line()]
                    )
                ]
                .nest(4),
                ")"
            ]
            .group()
        }
    }

    fn build_node(self, builder: &mut TreeBuilder, context: &Self::Context) {
        builder.begin_child("Attribute".to_string());
        self.name.build_node(builder, context);
        for arg in self.args {
            arg.build_node(builder, context);
        }
        builder.end_child();
    }
}

#[derive(Debug, Clone, Copy, CloneIn)]
#[derive_where(PartialEq, Eq, Hash)]
pub struct ParsedAttributed<'a, T: PartialEq + Eq + Hash + Copy + AstNode> {
    #[derive_where(skip)]
    pub location: Coordinate,
    pub attrs: &'a [ParsedAttribute<'a>],
    pub original: T
}

impl<T: PartialEq + Eq + Hash + Copy + AstNode<Context = lasso::Rodeo>> AstNode
    for ParsedAttributed<'_, T>
{
    type Context = lasso::Rodeo;

    fn location(self) -> Coordinate {
        self.location
    }

    fn to_doc<'a>(self, alloc: &'a Arena<'a>, context: &Self::Context) -> Doc<'a> {
        if self.attrs.is_empty() {
            return self.original.to_doc(alloc, context);
        }

        let header = docs![
            alloc,
            "#[",
            docs![
                alloc,
                alloc.line_(),
                alloc.intersperse(
                    self.attrs.iter().map(|x| x.to_doc(alloc, context)),
                    docs![alloc, ",", alloc.line()]
                )
            ]
            .nest(4),
            "]"
        ]
        .group();
        docs![
            alloc,
            header,
            alloc.hardline(),
            self.original.to_doc(alloc, context)
        ]
    }

    fn build_node(self, builder: &mut TreeBuilder, context: &Self::Context) {
        if !self.attrs.is_empty() {
            builder.begin("Attributed");
            builder.begin("Attributes");
            for attr in self.attrs {
                attr.build_node(builder, context);
            }
            builder.end_child();
        }
        self.original.build_node(builder, context);
        if !self.attrs.is_empty() {
            builder.end_child();
        }
    }
}

#[macro_export]
macro_rules! attribute {
    ($name:pat, $args:pat) => {
        $crate::ast::attribute::ParsedAttribute {
            name: $name,
            args: $args,
            ..
        }
    }
}
pub use attribute;

#[macro_export]
macro_rules! attributed {
    ($attrs:pat, $original:pat) => {
        $crate::ast::attribute::ParsedAttributed {
            attrs: $attrs,
            original: $original,
            ..
        }
    }
}
pub use attributed;
