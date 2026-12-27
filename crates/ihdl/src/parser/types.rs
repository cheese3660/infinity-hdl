use crate::{
    ast::types::base::{BaseParsedTy, ParsedBaseTypeTy},
    lexer::TokenData,
    parser::{Extra, PInput, TokenStream, leaf::ident},
};
use chumsky::prelude::*;

pub fn base_type<'src, 'ctx: 'src, 'ast: 'src>()
-> impl Parser<'src, TokenStream<'src>, BaseParsedTy, Extra<'src, 'ctx, 'ast>> + Clone {
    choice((
        ident().map(ParsedBaseTypeTy::Named),
        just(TokenData::Bit).to(ParsedBaseTypeTy::Bit),
        just(TokenData::RangeType).to(ParsedBaseTypeTy::Range),
        just(TokenData::NumberType).to(ParsedBaseTypeTy::Number)
    ))
    .map_with(|t, e: &mut PInput| BaseParsedTy::new(e.span(), t))
    .labelled("BaseType")
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::parser::assert_ast;

    #[test]
    pub fn base_type_parses() {
        assert_ast!(
            base_type(),
            "e",
            BaseParsedTy {
                ty: ParsedBaseTypeTy::Named(e),
                ..
            },
            e: (str) == "e"
        );
        assert_ast!(
            base_type(),
            "bit",
            BaseParsedTy {
                ty: ParsedBaseTypeTy::Bit,
                ..
            }
        );
    }
}
