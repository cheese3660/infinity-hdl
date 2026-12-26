use crate::{
    ast::{AstNode, Doc, expression::parsed::ParsedExpression, types::base::parsed::BaseParsedTy},
    data::file::Coordinate,
};
use bumpalo::Bump;
use pretty::{Arena, docs};
use ptree::TreeBuilder;
use std::hash::{Hash, Hasher};

#[derive(Debug, Clone, Copy)]
pub struct ParsedVectorType<'a> {
    pub location: Coordinate,
    pub base: BaseParsedTy,
    pub bounds: ParsedExpression<'a>
}
impl ParsedVectorType<'_> {
    pub fn clone_in(self, alloc: &Bump) -> ParsedVectorType<'_> {
        ParsedVectorType {
            location: self.location,
            base: self.base,
            bounds: self.bounds.clone_in(alloc)
        }
    }
}

impl PartialEq for ParsedVectorType<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.base == other.base && self.bounds == other.bounds
    }
}

impl Eq for ParsedVectorType<'_> {}

impl Hash for ParsedVectorType<'_> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.base.hash(state);
        self.bounds.hash(state);
    }
}

impl AstNode for ParsedVectorType<'_> {
    type Context = lasso::Rodeo;

    fn location(self) -> Coordinate {
        self.location
    }

    fn to_doc<'a>(self, alloc: &'a Arena<'a>, context: &Self::Context) -> Doc<'a> {
        docs![
            alloc,
            self.base.to_doc(alloc, context),
            "[",
            self.bounds.to_doc(alloc, context),
            "]"
        ]
    }

    fn build_node(self, builder: &mut TreeBuilder, context: &Self::Context) {
        builder.begin_child("Vector".to_string());
        self.base.build_node(builder, context);
        self.bounds.build_node(builder, context);
        builder.end_child();
    }
}
