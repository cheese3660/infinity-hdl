pub mod attribute;
pub mod binary;
pub mod cast;
pub mod expression;
pub mod leaf;
pub mod primary;
pub mod root;
pub mod statement;
pub mod ternary;
pub mod types;
pub mod unary;

use crate::data::file::Coordinate;
use pretty::{Arena, DocBuilder};
use ptree::{TreeBuilder, item::StringItem};

pub type Doc<'a> = DocBuilder<'a, Arena<'a>, ()>;

/// Common methods for utilizing an AST node
///
/// TDumpContext is the information needed to restore textual content from an AST Node
pub trait AstNode: Copy {
    type Context;
    /// Get the location of this AST node
    fn location(self) -> Coordinate;

    /// Convert this AST node to a node in a parseable string representation
    fn to_doc<'a>(self, alloc: &'a Arena<'a>, context: &Self::Context) -> Doc<'a>;

    /// Render this AST node to a string
    fn render(self, context: &Self::Context) -> String {
        let arena = Arena::new();
        let doc = self.to_doc(&arena, context);
        let mut out = String::new();
        doc.1.render_fmt(80, &mut out).expect("formatting failed");
        out
    }

    /// Convert this AST node to a node in a pretty printed tree
    fn build_node(self, builder: &mut TreeBuilder, context: &Self::Context);

    /// Render this AST node as a tree;
    fn to_ptree(self, root_label: impl Into<String>, context: &Self::Context) -> StringItem {
        let mut builder = TreeBuilder::new(root_label.into());
        self.build_node(&mut builder, context);
        builder.build()
    }
}

// TODO: Make a node macro
// macro_rules! node {
//     ($(pub struct $name:ident$(<$($lt:lifetime),*> $(,)? $($param:ident),*>)?)*
//     {
//         $(pub $id:ident: $ty:ty),+ $(,)?
//     }) => {
//         $(
//             node!(@single $name $(<$($lt,)* $($param,)*>)?, { $($id: $ty,)* })*;
//         )*
//     };
//
//     (@single $name:ident $(<$($lt:lifetime),* $($param:ident),*>)? {
//         $($id:ident: $ty:ty),* $(,)?}) => {
//         #[derive(Default, Copy, Clone, Debug, Eq)]
//         pub struct $name$(<$($lt,)+ $($param,)*>)? {
//             pub location: Coordinate,
//             $(
//                 pub $id: $ty,
//             )*
//         }
//
//         impl$(<$($lt,)+ $($param,)*>)?
//     };
// }
