use crate::{
    ast::{
        expression::ParsedExpression,
        leaf::{
            conn_type::{ConnType, ConnectionType},
            ident::Ident,
        },
        statement::{
            constant::ParsedConstant,
            module::{
                ParsedModuleStatement,
                entity::{ParsedEntity, connection::ParsedConnection, generic::ParsedGeneric},
                import::ParsedImport,
                port::ParsedPort,
                sig_decl::ParsedSigDecl,
                sig_init::ParsedSigInit,
            },
            route::ParsedRoute,
        },
        types::ParsedType,
    },
    lexer::TokenData,
    parser::{
        Extra,
        PInput,
        TokenStream,
        expression::expression,
        leaf::{dir, ident, path},
        types::ty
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
        .then_ignore(just(TokenData::Semicolon))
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
    assignment(&[(TokenData::Assign, ())])
        .labelled("Route")
        .map_with(|(left, _, right), e: &mut PInput| ParsedRoute {
            location: e.span(),
            left,
            right
        })
}

pub fn generic_parameter<'src, 'ctx: 'src, 'ast: 'src>()
-> impl Parser<'src, TokenStream<'src>, ParsedGeneric<'ast>, Extra<'src, 'ctx, 'ast>> + Clone {
    ident()
        .then_ignore(just(TokenData::Assign))
        .then(expression())
        .labelled("Generic Parameter")
        .map_with(|(name, value), e: &mut PInput| ParsedGeneric {
            location: e.span(),
            name,
            value
        })
}

pub fn generic_list<'src, 'ctx: 'src, 'ast: 'src>()
-> impl Parser<'src, TokenStream<'src>, &'ast [ParsedGeneric<'ast>], Extra<'src, 'ctx, 'ast>> + Clone
{
    generic_parameter()
        .separated_by(just(TokenData::Comma))
        .allow_trailing()
        .collect::<Vec<_>>()
        .labelled("Generic Parameter List")
        .map_with(|params, e: &mut PInput| e.state().alloc_slice(&params))
}

pub fn connection<'src, 'ctx: 'src, 'ast: 'src>()
-> impl Parser<'src, TokenStream<'src>, ParsedConnection<'ast>, Extra<'src, 'ctx, 'ast>> + Clone {
    ident()
        .then(
            choice((
                just(TokenData::Assign).to(ConnType::SingleNet),
                just(TokenData::ThickArrow).to(ConnType::MultiNet)
            ))
            .labelled("Connection Type")
            .map_with(|value, e: &mut PInput| ConnectionType {
                location: e.span(),
                value
            })
        )
        .then(expression())
        .labelled("Connection")
        .map_with(|((name, ty), link), e: &mut PInput| ParsedConnection {
            location: Default::default(),
            name,
            ty,
            link
        })
}

pub fn connection_list<'src, 'ctx: 'src, 'ast: 'src>()
-> impl Parser<'src, TokenStream<'src>, &'ast [ParsedConnection<'ast>], Extra<'src, 'ctx, 'ast>> + Clone
{
    connection()
        .separated_by(just(TokenData::Comma))
        .allow_trailing()
        .collect::<Vec<_>>()
        .labelled("Connection List")
        .map_with(|params, e: &mut PInput| e.state().alloc_slice(&params))
}

pub fn entity<'src, 'ctx: 'src, 'ast: 'src>()
-> impl Parser<'src, TokenStream<'src>, ParsedEntity<'ast>, Extra<'src, 'ctx, 'ast>> + Clone {
    ident()
        .then_ignore(just(TokenData::Colon))
        .then(ident())
        .then(
            generic_list()
                .delimited_by(just(TokenData::LTrig), just(TokenData::RTrig))
                .or_not()
                .map_with(|x, e: &mut PInput| x.unwrap_or_else(|| e.state().alloc_slice(&[])))
        )
        .then(connection_list().delimited_by(just(TokenData::LParen), just(TokenData::RParen)))
        .then_ignore(just(TokenData::Semicolon))
        .map_with(
            |(((name, template), generics), connections), e: &mut PInput| ParsedEntity {
                location: e.span(),
                name,
                template,
                generics,
                connections
            }
        )
        .labelled("Entity")
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::{
        base_type,
        binary,
        connection,
        connection_type,
        constant,
        direction,
        entity,
        generic,
        ihdl_path,
        import,
        module_statement,
        number_literal,
        parser::{assert_ast, assert_rejects, round_trip},
        port,
        reference,
        route,
        scalar_type,
        sig_decl,
        sig_init,
        vector_type
};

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

        // Single term paths are fine as well
        assert_ast!(
            import(),
            "import a as b;",
            import!(ihdl_path!([a]), b),
            a: (str) == "a",
            b: (str) == "b"
        );
    }

    #[test]
    pub fn import_round_trips() {
        round_trip!(@rodeo import(), "import a.b as c;");
        round_trip!(@rodeo import(), "import a as b;");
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
    pub fn import_rejects_missing_as() {
        assert_rejects!(
            import(),
            "import a.b c;",
            [("found 'ident<c>' expected '.', or 'as'", 11..12)]
        );
    }

    #[test]
    pub fn import_rejects_missing_path() {
        assert_rejects!(
            import(),
            "import as c;",
            [("found 'as' expected Path", 7..9)]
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
        assert_ast!(
            port(),
            "port out a: bit;",
            port!(direction!(Out), a, scalar_type!(base_type!(Bit))),
            a: (str) == "a"
        );
        assert_ast!(
            port(),
            "port inout a: bit;",
            port!(direction!(InOut), a, scalar_type!(base_type!(Bit))),
            a: (str) == "a"
        );
    }

    #[test]
    pub fn port_with_vector_type_parses_correctly() {
        assert_ast!(
            port(),
            "port out a: bit[7:0];",
            port!(
                direction!(Out),
                a,
                vector_type!(base_type!(Bit), binary!(Range, number_literal!(7), number_literal!(0)))
            ),
            a: (str) == "a"
        );
    }

    #[test]
    pub fn port_round_trips() {
        round_trip!(@rodeo port(), "port in a: bit;");
        round_trip!(@rodeo port(), "port out a: bit;");
        round_trip!(@rodeo port(), "port inout a: bit;");
        round_trip!(@rodeo port(), "port out a: bit[7:0];");
    }

    #[test]
    pub fn port_rejects_missing_semicolon() {
        assert_rejects!(
            port(),
            "port in a: bit",
            [("found end of input expected Bounds, or ';'", 14..14)]
        );
    }

    #[test]
    pub fn port_rejects_invalid_direction() {
        assert_rejects!(
            port(),
            "port foo a: bit;",
            [("found 'ident<foo>' expected Direction", 5..8)]
        );
    }

    #[test]
    pub fn port_rejects_missing_type() {
        assert_rejects!(port(), "port in a:;", [("found ';' expected Type", 10..11)]);
    }

    #[test]
    pub fn port_rejects_missing_name() {
        assert_rejects!(
            port(),
            "port in : bit;",
            [("found ':' expected IDENT", 8..9)]
        );
    }

    #[test]
    pub fn signal_declaration_parses_correctly() {
        assert_ast!(
            signal(),
            "signal a: bit;",
            module_statement!(SignalDeclaration, sig_decl!(a, scalar_type!(base_type!(Bit)))),
            a: (str) == "a"
        );

        // Vector types are fine as well
        assert_ast!(
            signal(),
            "signal a: bit[7:0];",
            module_statement!(
                SignalDeclaration,
                sig_decl!(
                    a,
                    vector_type!(base_type!(Bit), binary!(Range, number_literal!(7), number_literal!(0)))
                )
            ),
            a: (str) == "a"
        );
    }

    #[test]
    pub fn signal_declaration_round_trips() {
        round_trip!(@rodeo signal(), "signal a: bit;");
        round_trip!(@rodeo signal(), "signal a: bit[7:0];");
    }

    #[test]
    pub fn signal_initialization_parses_correctly() {
        assert_ast!(
            signal(),
            "signal a := 5;",
            module_statement!(SignalInitialization, sig_init!(a, number_literal!(5))),
            a: (str) == "a"
        );

        // Initializers can be any expression
        assert_ast!(
            signal(),
            "signal a := b + c;",
            module_statement!(SignalInitialization, sig_init!(a, binary!(Add, reference!(b), reference!(c)))),
            a: (str) == "a",
            b: (str) == "b",
            c: (str) == "c"
        );
    }

    #[test]
    pub fn signal_initialization_round_trips() {
        round_trip!(@rodeo signal(), "signal a := 5;");
        round_trip!(@rodeo signal(), "signal a := b + c;");
    }

    #[test]
    pub fn signal_rejects_missing_semicolon() {
        assert_rejects!(
            signal(),
            "signal a: bit",
            [("found end of input expected Bounds, or ';'", 13..13)]
        );
    }

    #[test]
    pub fn signal_rejects_missing_type_or_init() {
        assert_rejects!(
            signal(),
            "signal a;",
            [("found ';' expected ':', or ':='", 8..9)]
        );
    }

    #[test]
    pub fn signal_rejects_wrong_assignment_token() {
        assert_rejects!(
            signal(),
            "signal a = 5;",
            [("found '=' expected ':', or ':='", 9..10)]
        );
    }

    #[test]
    pub fn constant_declaration_parses_correctly() {
        assert_ast!(
            constant(),
            "const A = 5;",
            constant!(a, number_literal!(5)),
            a: (str) == "A"
        );

        // Constants can be initialized with any expression
        assert_ast!(
            constant(),
            "const A = b + c;",
            constant!(a, binary!(Add, reference!(b), reference!(c))),
            a: (str) == "A",
            b: (str) == "b",
            c: (str) == "c"
        );
    }

    #[test]
    pub fn constant_declaration_round_trips() {
        round_trip!(@rodeo constant(), "const A = 5;");
        round_trip!(@rodeo constant(), "const A = b + c;");
    }

    #[test]
    pub fn constant_declaration_rejects_missing_semicolon() {
        assert_rejects!(
            constant(),
            "const A = 5",
            [(
                "found end of input expected '[', 'as', '..', '||', 'and', 'or', 'xor', '==', \
                 '!=', ':', '+', '-', '*', '/', '%', 'if', or ';'",
                11..11
            )]
        );
    }

    #[test]
    pub fn constant_declaration_rejects_wrong_assignment_token() {
        assert_rejects!(
            constant(),
            "const A := 5;",
            [("found ':=' expected '='", 8..10)]
        );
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

        // Both sides can be arbitrary expressions
        assert_ast!(
            route(),
            "a := b + c;",
            route!(reference!(a), binary!(Add, reference!(b), reference!(c))),
            a: (str) == "a",
            b: (str) == "b",
            c: (str) == "c"
        );
    }

    #[test]
    pub fn route_round_trips() {
        round_trip!(@rodeo route(), "a := b;");
        round_trip!(@rodeo route(), "a := b + c;");
    }

    #[test]
    pub fn route_rejects_missing_semicolon() {
        assert_rejects!(
            route(),
            "a := b",
            [(
                "found end of input expected '[', 'as', '..', '||', 'and', 'or', 'xor', '==', \
                 '!=', ':', '+', '-', '*', '/', '%', 'if', or ';'",
                6..6
            )]
        );
    }

    #[test]
    pub fn route_rejects_missing_right_hand_side() {
        assert_rejects!(route(), "a :=;", [("found ';' expected expression", 4..5)]);
    }

    #[test]
    pub fn route_rejects_missing_left_hand_side() {
        assert_rejects!(route(), ":= b;", [("found ':=' expected Route", 0..2)]);
    }

    #[test]
    pub fn assignment_parses_correctly() {
        assert_ast!(
            assignment(&[(TokenData::Assign, ())]),
            "a := b;",
            (reference!(a), (), reference!(b)),
            a: (str) == "a",
            b: (str) == "b"
        );
    }

    #[test]
    pub fn assignment_rejects_missing_semicolon() {
        assert_rejects!(
            assignment(&[(TokenData::Assign, ())]),
            "a := b",
            [(
                "found end of input expected '[', 'as', '..', '||', 'and', 'or', 'xor', '==', \
                 '!=', ':', '+', '-', '*', '/', '%', 'if', or ';'",
                6..6
            )]
        );
    }

    #[test]
    pub fn generic_parameter_parses_correctly() {
        assert_ast!(
            generic_parameter(),
            "WIDTH := 8",
            generic!(width, number_literal!(8)),
            width: (str) == "WIDTH"
        );
        assert_ast!(
            generic_parameter(),
            "SCALE := base + 1",
            generic!(scale, binary!(Add, reference!(base), number_literal!(1))),
            scale: (str) == "SCALE",
            base: (str) == "base"
        );
    }

    #[test]
    pub fn generic_parameter_round_trips() {
        round_trip!(@rodeo generic_parameter(), "WIDTH := 8");
        round_trip!(@rodeo generic_parameter(), "SCALE := base + 1");
    }

    #[test]
    pub fn generic_list_parses_correctly() {
        assert_ast!(
            generic_list(),
            "WIDTH := 8, DEPTH := 16,",
            [generic!(width, number_literal!(8)), generic!(depth, number_literal!(16))],
            width: (str) == "WIDTH",
            depth: (str) == "DEPTH"
        );
        assert_ast!(generic_list(), "", []);
    }

    #[test]
    pub fn connection_parses_correctly() {
        assert_ast!(
            connection(),
            "In := source",
            connection!(input, connection_type!(SingleNet), reference!(source)),
            input: (str) == "In",
            source: (str) == "source"
        );
        assert_ast!(
            connection(),
            "Out => left + right",
            connection!(
                output,
                connection_type!(MultiNet),
                binary!(Add, reference!(left), reference!(right))
            ),
            output: (str) == "Out",
            left: (str) == "left",
            right: (str) == "right"
        );
    }

    #[test]
    pub fn connection_round_trips() {
        round_trip!(@rodeo connection(), "In := source");
        round_trip!(@rodeo connection(), "Out => left + right");
    }

    #[test]
    pub fn connection_list_parses_correctly() {
        assert_ast!(
            connection_list(),
            "In := source, Out => target,",
            [
                connection!(input, connection_type!(SingleNet), reference!(source)),
                connection!(output, connection_type!(MultiNet), reference!(target))
            ],
            input: (str) == "In",
            output: (str) == "Out",
            source: (str) == "source",
            target: (str) == "target"
        );
        assert_ast!(connection_list(), "", []);
    }

    #[test]
    pub fn entity_parses_correctly() {
        assert_ast!(
            entity(),
            "Instance: Template<WIDTH := 8, DEPTH := 16>(In := source, Out => target);",
            entity!(
                instance,
                template,
                [generic!(width, number_literal!(8)), generic!(depth, number_literal!(16))],
                [
                    connection!(input, connection_type!(SingleNet), reference!(source)),
                    connection!(output, connection_type!(MultiNet), reference!(target))
                ]
            ),
            instance: (str) == "Instance",
            template: (str) == "Template",
            width: (str) == "WIDTH",
            depth: (str) == "DEPTH",
            input: (str) == "In",
            output: (str) == "Out",
            source: (str) == "source",
            target: (str) == "target"
        );
        assert_ast!(
            entity(),
            "Instance: Template();",
            entity!(instance, template, [], []),
            instance: (str) == "Instance",
            template: (str) == "Template"
        );
        assert_ast!(
            entity(),
            "Instance: Template(In := source);",
            entity!(
                instance,
                template,
                [],
                [connection!(input, connection_type!(SingleNet), reference!(source))]
            ),
            instance: (str) == "Instance",
            template: (str) == "Template",
            input: (str) == "In",
            source: (str) == "source"
        );
        assert_ast!(
            entity(),
            "Instance: Template<>();",
            entity!(instance, template, [], []),
            instance: (str) == "Instance",
            template: (str) == "Template"
        );
    }

    #[test]
    pub fn entity_round_trips() {
        round_trip!(@rodeo entity(), "Instance: Template();");
        round_trip!(@rodeo entity(), "Instance: Template<WIDTH := 8>(In := source, Out => target);");
        round_trip!(@rodeo entity(), "Instance: Template<WIDTH := 8,>(In := source,);");
    }

    #[test]
    pub fn generic_parameter_rejects_missing_assignment_or_value() {
        assert_rejects!(generic_parameter(), "WIDTH 8", [("found '8' expected ':='", 6..7)]);
        assert_rejects!(
            generic_parameter(),
            "WIDTH :=",
            [("found end of input expected expression", 8..8)]
        );
    }

    #[test]
    pub fn generic_list_rejects_missing_comma() {
        assert_rejects!(
            generic_list(),
            "WIDTH := 8 DEPTH := 16",
            [("found 'ident<DEPTH>'", 11..16)]
        );
    }

    #[test]
    pub fn generic_list_rejects_stray_commas() {
        assert_rejects!(
            generic_list(),
            "WIDTH := 8,, DEPTH := 16",
            [("found ',' expected Generic Parameter, or end of input", 11..12)]
        );
    }

    #[test]
    pub fn connection_rejects_missing_type_or_expression() {
        assert_rejects!(
            connection(),
            "In source",
            [("found 'ident<source>' expected Connection Type", 3..9)]
        );
        assert_rejects!(connection(), "In := ;", [("found ';' expected expression", 6..7)]);
    }

    #[test]
    pub fn connection_list_rejects_missing_comma() {
        assert_rejects!(
            connection_list(),
            "In := source Out => target",
            [("found 'ident<Out>'", 13..16)]
        );
    }

    #[test]
    pub fn entity_rejects_missing_semicolon() {
        assert_rejects!(
            entity(),
            "Instance: Template()",
            [("found end of input expected ';'", 20..20)]
        );
    }

    #[test]
    pub fn entity_rejects_missing_colon() {
        assert_rejects!(
            entity(),
            "Instance Template();",
            [("found 'ident<Template>' expected ':'", 9..17)]
        );
    }
}
