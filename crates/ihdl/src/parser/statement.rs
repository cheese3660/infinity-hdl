use crate::{
    ast::{
        expression::ParsedExpression,
        leaf::ident::Ident,
        statement::{
            constant::ParsedConstant,
            module::{
                import::ParsedImport,
                port::ParsedPort,
                sig_decl::ParsedSigDecl,
                sig_init::ParsedSigInit,
                ParsedModuleStatement
            },
            route::ParsedRoute
        },
        types::ParsedType
    },
    lexer::TokenData,
    parser::{
        expression::expression,
        leaf::{dir, ident, path},
        types::ty,
        Extra,
        PInput,
        TokenStream
    }
};
use chumsky::prelude::*;

/// General EXPR <assignment> EXPR parser to reduce
/// backtracking wrt assignments
pub fn assignment<'src, 'ctx: 'src, 'ast: 'src, O: Copy + 'src>(
    mappings: &[(TokenData<'src>, O)]
) -> impl Parser<
    'src,
    TokenStream<'src>,
    (ParsedExpression<'ast>, O, ParsedExpression<'ast>),
    Extra<'src, 'ctx, 'ast>
> + Clone {
    let expr = expression();
    expr.clone()
        .then(choice(
            mappings
                .iter()
                .map(|(token, choice)| just(*token).to(*choice))
                .collect::<Vec<_>>()
        ))
        .then(expr)
        .map(|((a, b), c)| (a, b, c))
}

pub fn import<'src, 'ctx: 'src, 'ast: 'src>()
-> impl Parser<'src, TokenStream<'src>, ParsedImport<'ast>, Extra<'src, 'ctx, 'ast>> + Clone {
    just(TokenData::Import)
        .ignore_then(path())
        .then_ignore(just(TokenData::As))
        .then(ident())
        .map_with(|(path, name), e: &mut PInput| ParsedImport {
            location: e.span(),
            path,
            name
        })
        .then_ignore(just(TokenData::Semicolon))
        .labelled("Import")
}

pub fn port<'src, 'ctx: 'src, 'ast: 'src>()
-> impl Parser<'src, TokenStream<'src>, ParsedPort<'ast>, Extra<'src, 'ctx, 'ast>> + Clone {
    just(TokenData::Port)
        .ignore_then(dir())
        .then(ident())
        .then_ignore(just(TokenData::Colon))
        .then(ty())
        .then_ignore(just(TokenData::Semicolon))
        .labelled("Port")
        .map_with(|((direction, name), ty), e: &mut PInput| ParsedPort {
            location: e.span(),
            direction,
            name,
            ty
        })
        .labelled("Port")
}

pub enum DeclOrInit<'ast> {
    Decl {
        name: Ident,
        ty: ParsedType<'ast>
    },
    Init {
        name: Ident,
        init: ParsedExpression<'ast>
    }
}

enum TypeOrExpr<'ast> {
    Type(ParsedType<'ast>),
    Expr(ParsedExpression<'ast>)
}

pub fn decl_or_init<'src, 'ctx: 'src, 'ast: 'src>(
    kw: TokenData<'src>,
    init: TokenData<'src>
) -> impl Parser<'src, TokenStream<'src>, DeclOrInit<'ast>, Extra<'src, 'ctx, 'ast>> + Clone {
    just(kw)
        .ignore_then(ident())
        .then(choice((
            just(TokenData::Colon)
                .ignore_then(ty())
                .map(TypeOrExpr::Type),
            just(init).ignore_then(expression()).map(TypeOrExpr::Expr)
        )))
        .then_ignore(just(TokenData::Semicolon))
        .map(|(name, ty)| match ty {
            TypeOrExpr::Type(ty) => DeclOrInit::Decl { name, ty },
            TypeOrExpr::Expr(init) => DeclOrInit::Init { name, init }
        })
}

pub fn signal<'src, 'ctx: 'src, 'ast: 'src>()
-> impl Parser<'src, TokenStream<'src>, ParsedModuleStatement<'src>, Extra<'src, 'ctx, 'ast>> + Clone
{
    decl_or_init(TokenData::Signal, TokenData::Assign)
        .labelled("Signal")
        .map_with(|x, e: &mut PInput| match x {
            DeclOrInit::Decl { name, ty } => {
                ParsedModuleStatement::SignalDeclaration(ParsedSigDecl {
                    location: e.span(),
                    name,
                    ty
                })
            }
            DeclOrInit::Init { name, init } => {
                ParsedModuleStatement::SignalInitialization(ParsedSigInit {
                    location: e.span(),
                    name,
                    init
                })
            }
        })
}

pub fn constant<'src, 'ctx: 'src, 'ast: 'src>()
-> impl Parser<'src, TokenStream<'src>, ParsedConstant<'src>, Extra<'src, 'ctx, 'ast>> + Clone {
    just(TokenData::Const)
        .ignore_then(ident())
        .then_ignore(just(TokenData::Set))
        .then(expression())
        .map_with(|(name, init), e: &mut PInput| ParsedConstant {
            location: e.span(),
            name,
            init
        })
        .then_ignore(just(TokenData::Semicolon))
        .labelled("Constant")
}

pub fn route<'src, 'ctx: 'src, 'ast: 'src>()
-> impl Parser<'src, TokenStream<'src>, ParsedRoute<'src>, Extra<'src, 'ctx, 'ast>> + Clone {
    assignment(&[(TokenData::Assign, ())]).labelled("Route").map_with(|(left, _, right), e: &mut PInput| ParsedRoute {
        location: e.span(),
        left,
        right,
    })
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::{base_type, constant, direction, ihdl_path, import, module_statement, number_literal, parser::{assert_ast, assert_rejects, round_trip}, port, reference, route, scalar_type, sig_decl, sig_init};

    #[test]
    pub fn import_parses_correctly() {
        assert_ast!(
            import(),
            "import a.b as c;",
            import!(ihdl_path!([a,b]), c),
            a: (str) == "a",
            b: (str) == "b",
            c: (str) == "c"
        );
    }

    #[test]
    pub fn import_round_trips() {
        round_trip!(@rodeo import(), "import a.b as c;");
    }

    #[test]
    pub fn import_rejects_missing_semicolon() {
        assert_rejects!(
            import(),
            "import a.b as c",
            [("found end of input expected ';'", 15..15)]
        );
    }

    #[test]
    pub fn port_parses_correctly() {
        assert_ast!(
            port(),
            "port in a: bit;",
            port!(direction!(In), a, scalar_type!(base_type!(Bit))),
            a: (str) == "a"
        );
    }

    #[test]
    pub fn port_round_trips() {
        round_trip!(@rodeo port(), "port in a: bit;");
    }

    #[test]
    pub fn signal_declaration_parses_correctly() {
        assert_ast!(
            signal(),
            "signal a: bit;",
            module_statement!(SignalDeclaration, sig_decl!(a, scalar_type!(base_type!(Bit)))),
            a: (str) == "a"
        );
    }

    #[test]
    pub fn signal_declaration_round_trips() {
        round_trip!(@rodeo signal(), "signal a: bit;");
    }

    #[test]
    pub fn signal_initialization_parses_correctly() {
        assert_ast!(
            signal(),
            "signal a := 5;",
            module_statement!(SignalInitialization, sig_init!(a, number_literal!(5))),
            a: (str) == "a"
        );
    }

    #[test]
    pub fn signal_initialization_round_trips() {
        round_trip!(@rodeo signal(), "signal a := 5;");
    }

    #[test]
    pub fn constant_declaration_parses_correctly() {
        assert_ast!(
            constant(),
            "const A = 5;",
            constant!(a, number_literal!(5)),
            a: (str) == "a"
        );
    }

    #[test]
    pub fn constant_declaration_round_trips() {
        round_trip!(@rodeo constant(), "const A = 5;");
    }
    
    #[test]
    pub fn route_parses_correctly() {
        assert_ast!(
            route(),
            "a := b;",
            route!(reference!(a), reference!(b)),
            a: (str) == "a",
            b: (str) == "b"
        );
    }
    
    #[test]
    pub fn route_round_trips() {
        round_trip!(@rodeo route(), "a := b;");
    }
}
