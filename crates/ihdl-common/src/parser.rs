use crate::{
    Coordinate,
    Located,
    ast::{
        ArrayType,
        ArrayTypeData,
        Attribute,
        AttributeData,
        Attributed,
        BaseSynthTy,
        BaseSynthType,
        BaseTy,
        BaseType,
        BinaryOpData,
        BinaryOperation,
        BitString,
        Block,
        CastData,
        Connection,
        ConnectionData,
        ConnectionType,
        ConstantData,
        ConstantStatement,
        EntityStatement,
        EntityStatementData,
        Expression,
        ForLoop,
        ForLoopData,
        GeneralType,
        GenericParameter,
        GenericParameterData,
        Ident,
        IfStatement,
        IfStatementData,
        ImportStatement,
        ImportStatementData,
        MatchArm,
        MatchArmData,
        MatchStatement,
        MatchStatementData,
        ModDecData,
        ModuleDeclaration,
        ModulePath,
        ModuleStatement,
        Number,
        PortDir,
        PortDirection,
        PortStatement,
        PortStatementData,
        Primary,
        Process,
        ProcessData,
        ProcessStatement,
        RegisterAssignment,
        RegisterAssignmentData,
        RegisterDeclaration,
        RegisterDeclarationData,
        RegisterInitialization,
        RegisterInitializationData,
        RoutingData,
        RoutingStatement,
        SignalDeclaration,
        SignalDeclarationData,
        SignalInitialization,
        SignalInitializationData,
        SynthType,
        TernaryData,
        UnaryOpData,
        UnaryOperation,
        UnconditionalProcessStatement,
        VariableAssignment,
        VariableAssignmentData,
        VariableDeclaration,
        VariableDeclarationData,
        VariableInitialization,
        VariableInitializationData,
        VectorType,
        VectorTypeData,
    },
    lexer::{Token, TokenData},
};
use chumsky::{
    extra,
    input,
    input::{MapExtra, Stream, ValueInput},
    pratt::{infix, left, postfix, prefix},
    prelude::*,
    primitive::select
};
use logos::Logos;
use std::{collections::HashSet, rc::Rc};

#[derive(Default, Clone)]
pub struct Interner {
    pool: HashSet<Rc<str>>
}

impl Interner {
    pub fn intern(&mut self, s: &str) -> Rc<str> {
        if let Some(existing) = self.pool.get(s) {
            existing.clone()
        } else {
            let result: Rc<str> = Rc::from(s);
            self.pool.insert(result.clone());
            result
        }
    }
}

pub type ParserState = extra::SimpleState<Interner>;

type ParserExtra<'tokens, 'src> =
    extra::Full<Rich<'tokens, TokenData<'src>, Coordinate>, ParserState, ()>;

type ParserInput<'tokens, 'b, 'src, I> =
    input::MapExtra<'tokens, 'b, I, ParserExtra<'tokens, 'src>>;

pub trait ParserExtension<'tokens, I, T, E>: Parser<'tokens, I, T, E> + Sized + Clone
where
    I: Input<'tokens, Span = Coordinate>,
    E: extra::ParserExtra<'tokens, I>
{
    fn spanned(self) -> impl Parser<'tokens, I, Located<T>, E> {
        self.map_with(|value, e| Located {
            coordinate: e.span(),
            value
        })
    }
}

impl<'tokens, I, T, E, P> ParserExtension<'tokens, I, T, E> for P
where
    I: Input<'tokens, Span = Coordinate>,
    E: extra::ParserExtra<'tokens, I>,
    P: Parser<'tokens, I, T, E> + Clone
{
}

pub fn ident_parser<'tokens, 'src: 'tokens, I>()
-> impl Parser<'tokens, I, Ident, ParserExtra<'tokens, 'src>> + Clone
where
    I: ValueInput<'tokens, Token = TokenData<'src>, Span = Coordinate>
{
    select! {
        TokenData::Identifier(ident) => ident
    }
    .labelled("identifier")
    .map_with(|s, e: &mut ParserInput<I>| e.state().intern(s))
    .spanned()
    .boxed()
}

pub fn path_parser<'tokens, 'src: 'tokens, I>()
-> impl Parser<'tokens, I, ModulePath, ParserExtra<'tokens, 'src>> + Clone
where
    I: ValueInput<'tokens, Token = TokenData<'src>, Span = Coordinate>
{
    ident_parser()
        .separated_by(just(TokenData::Dot))
        .at_least(1)
        .collect::<Vec<_>>()
        .map_with(|x, e: &mut ParserInput<I>| {
            e.state().intern(
                x.iter()
                    .map(|y| y.value.as_ref())
                    .collect::<Vec<_>>()
                    .join(".")
                    .as_str()
            )
        })
        .labelled("module path")
        .spanned()
        .boxed()
}

pub fn number_parser<'tokens, 'src: 'tokens, I>()
-> impl Parser<'tokens, I, Number, ParserExtra<'tokens, 'src>> + Clone
where
    I: ValueInput<'tokens, Token = TokenData<'src>, Span = Coordinate>
{
    select! {
        TokenData::Number(number) => number
    }
    .labelled("number")
    .spanned()
    .boxed()
}

pub fn bitstring_parser<'tokens, 'src: 'tokens, I>()
-> impl Parser<'tokens, I, BitString, ParserExtra<'tokens, 'src>> + Clone
where
    I: ValueInput<'tokens, Token = TokenData<'src>, Span = Coordinate>
{
    select! {
        TokenData::BitString(bitstring) => crate::BitString::from_binary(bitstring),
        TokenData::OctString(octstring) => crate::BitString::from_octal(octstring),
        TokenData::HexString(hexstring) => crate::BitString::from_hex(hexstring),
    }
    .labelled("bitstring")
    .spanned()
    .boxed()
}

pub fn primary_parser<'tokens, 'src: 'tokens, I>()
-> impl Parser<'tokens, I, Primary, ParserExtra<'tokens, 'src>> + Clone
where
    I: ValueInput<'tokens, Token = TokenData<'src>, Span = Coordinate>
{
    choice((
        ident_parser().map(Primary::Identifier),
        number_parser().map(Primary::Number),
        bitstring_parser().map(Primary::String),
        just(TokenData::Star)
            .ignored()
            .spanned()
            .map(Primary::NoConnect)
    ))
    .labelled("primary")
    .boxed()
}

pub fn create_binary<'tokens, 'src: 'tokens, I>(
    lhs: Expression,
    op: BinaryOperation,
    rhs: Expression,
    extra: &mut MapExtra<'tokens, '_, I, ParserExtra<'tokens, 'src>>
) -> Expression
where
    I: ValueInput<'tokens, Token = TokenData<'src>, Span = Coordinate>
{
    Expression::Binary(Box::new(Located::new(
        extra.span(),
        BinaryOpData {
            op,
            left: lhs,
            right: rhs
        }
    )))
}

pub fn expr_parser<'tokens, 'src: 'tokens, I>()
-> impl Parser<'tokens, I, Expression, ParserExtra<'tokens, 'src>> + Clone
where
    I: ValueInput<'tokens, Token = TokenData<'src>, Span = Coordinate>
{
    recursive(|expr| {
        let atom = choice((
            primary_parser().map(Expression::Primary),
            expr.clone()
                .delimited_by(just(TokenData::LParen), just(TokenData::RParen))
        ));

        // let with_postfix = atom.foldl();
        let pratt_expr = atom.pratt((
            postfix(
                BinaryOperation::Index.precedence(),
                expr.clone()
                    .delimited_by(just(TokenData::LBracket), just(TokenData::RBracket)),
                |lhs, rhs, extra: &mut ParserInput<I>| {
                    Expression::Binary(Box::new(Located::new(
                        extra.span(),
                        BinaryOpData {
                            op: BinaryOperation::Index,
                            left: lhs,
                            right: rhs
                        }
                    )))
                }
            ),
            prefix(
                UnaryOperation::Not.precedence(),
                just(TokenData::Not).to(UnaryOperation::Not),
                |op, rhs, extra: &mut ParserInput<I>| {
                    Expression::Unary(Box::new(Located::new(
                        extra.span(),
                        UnaryOpData { op, expr: rhs }
                    )))
                }
            ),
            prefix(
                UnaryOperation::Buffer.precedence(),
                just(TokenData::Buffer).to(UnaryOperation::Buffer),
                |op, rhs, extra: &mut ParserInput<I>| {
                    Expression::Unary(Box::new(Located::new(
                        extra.span(),
                        UnaryOpData { op, expr: rhs }
                    )))
                }
            ),
            infix(
                left(BinaryOperation::Concatenate.precedence()),
                just(TokenData::Concat).to(BinaryOperation::Concatenate),
                create_binary
            ),
            infix(
                left(BinaryOperation::Alias.precedence()),
                just(TokenData::Alias).to(BinaryOperation::Alias),
                create_binary
            ),
            infix(
                left(BinaryOperation::And.precedence()),
                just(TokenData::And).to(BinaryOperation::And),
                create_binary
            ),
            infix(
                left(BinaryOperation::Or.precedence()),
                just(TokenData::Or).to(BinaryOperation::Or),
                create_binary
            ),
            infix(
                left(BinaryOperation::Xor.precedence()),
                just(TokenData::Xor).to(BinaryOperation::Xor),
                create_binary
            ),
            infix(
                left(BinaryOperation::Equate.precedence()),
                just(TokenData::Equate).to(BinaryOperation::Equate),
                create_binary
            ),
            infix(
                left(BinaryOperation::NotEquate.precedence()),
                just(TokenData::NotEquate).to(BinaryOperation::NotEquate),
                create_binary
            ),
            infix(
                left(BinaryOperation::Range.precedence()),
                just(TokenData::Colon).to(BinaryOperation::Range),
                create_binary
            ),
            infix(
                left(BinaryOperation::Add.precedence()),
                just(TokenData::Plus).to(BinaryOperation::Add),
                create_binary
            ),
            infix(
                left(BinaryOperation::Subtract.precedence()),
                just(TokenData::Minus).to(BinaryOperation::Subtract),
                create_binary
            ),
            infix(
                left(BinaryOperation::Multiply.precedence()),
                just(TokenData::Star).to(BinaryOperation::Multiply),
                create_binary
            ),
            infix(
                left(BinaryOperation::Divide.precedence()),
                just(TokenData::Slash).to(BinaryOperation::Divide),
                create_binary
            ),
            infix(
                left(BinaryOperation::Modulo.precedence()),
                just(TokenData::Percent).to(BinaryOperation::Modulo),
                create_binary
            ),
            postfix(
                CastData::PRECEDENCE,
                just(TokenData::As).ignore_then(general_type_parser(expr.clone())),
                |lhs, rhs, extra| {
                    Expression::Cast(Box::new(Located::new(
                        extra.span(),
                        CastData { orig: lhs, to: rhs }
                    )))
                }
            )
        ));

        pratt_expr
            .clone()
            .then(
                just(TokenData::If)
                    .ignore_then(pratt_expr)
                    .then(just(TokenData::Else).ignore_then(expr.clone()).or_not())
                    .or_not()
            )
            .map_with(|(then_expr, tail), extra| match tail {
                Some((cond, els)) => Expression::Ternary(Box::new(Located::new(
                    extra.span(),
                    TernaryData {
                        on_true: then_expr,
                        condition: cond,
                        on_false: els
                    }
                ))),
                None => then_expr
            })
    })
    .boxed()
    .labelled("expression")
}

pub fn base_synth_type_parser<'tokens, 'src: 'tokens, I>()
-> impl Parser<'tokens, I, BaseSynthType, ParserExtra<'tokens, 'src>> + Clone
where
    I: ValueInput<'tokens, Token = TokenData<'src>, Span = Coordinate>
{
    just(TokenData::Bit).to(BaseSynthTy::Bit).spanned().boxed()
}

pub fn base_gen_type_parser<'tokens, 'src: 'tokens, I>()
-> impl Parser<'tokens, I, BaseType, ParserExtra<'tokens, 'src>> + Clone
where
    I: ValueInput<'tokens, Token = TokenData<'src>, Span = Coordinate>
{
    choice((
        just(TokenData::NumberType).to(BaseTy::Number),
        just(TokenData::RangeType).to(BaseTy::Range),
        base_synth_type_parser().map(|x| BaseTy::Synth(x.value))
    ))
    .spanned()
    .boxed()
}

pub fn vector_type_parser<'tokens, 'src: 'tokens, I, T>(
    expr: impl Parser<'tokens, I, Expression, ParserExtra<'tokens, 'src>> + Clone + 'tokens,
    base_ty: impl Parser<'tokens, I, T, ParserExtra<'tokens, 'src>> + Clone + 'tokens
) -> impl Parser<'tokens, I, VectorType<T>, ParserExtra<'tokens, 'src>> + Clone
where
    I: ValueInput<'tokens, Token = TokenData<'src>, Span = Coordinate>,
    T: 'tokens
{
    base_ty
        .clone()
        .then_ignore(just(TokenData::LBracket))
        .then(expr)
        .then_ignore(just(TokenData::RBracket))
        .labelled("vector type")
        .map(|(base, range)| VectorTypeData {
            base,
            bounds: range
        })
        .spanned()
        .boxed()
}

pub fn array_type_parser<'tokens, 'src: 'tokens, I, T>(
    expr: impl Parser<'tokens, I, Expression, ParserExtra<'tokens, 'src>> + Clone + 'tokens,
    base_ty: impl Parser<'tokens, I, T, ParserExtra<'tokens, 'src>> + Clone + 'tokens
) -> impl Parser<'tokens, I, ArrayType<T>, ParserExtra<'tokens, 'src>> + Clone
where
    I: ValueInput<'tokens, Token = TokenData<'src>, Span = Coordinate>,
    T: 'tokens
{
    base_ty
        .then_ignore(just(TokenData::Semicolon))
        .then(expr)
        .delimited_by(just(TokenData::LBracket), just(TokenData::RBracket))
        .labelled("array type")
        .map(|(base, length)| ArrayTypeData { base, length })
        .spanned()
        .boxed()
}
pub fn synth_type_parser<'tokens, 'src: 'tokens, I>()
-> impl Parser<'tokens, I, SynthType, ParserExtra<'tokens, 'src>> + Clone
where
    I: ValueInput<'tokens, Token = TokenData<'src>, Span = Coordinate>
{
    recursive(|ty| {
        choice((
            vector_type_parser(expr_parser(), base_synth_type_parser()).map(SynthType::Vector),
            base_synth_type_parser().map(SynthType::Base),
            array_type_parser(expr_parser(), ty).map(|x| SynthType::Array(Box::new(x)))
        ))
    })
    .labelled("synthesizable type")
    .boxed()
}

pub fn general_type_parser<'tokens, 'src: 'tokens, I>(
    expr: impl Parser<'tokens, I, Expression, ParserExtra<'tokens, 'src>> + Clone + 'tokens
) -> impl Parser<'tokens, I, GeneralType, ParserExtra<'tokens, 'src>> + Clone
where
    I: ValueInput<'tokens, Token = TokenData<'src>, Span = Coordinate>
{
    recursive(|ty| {
        choice((
            vector_type_parser(expr.clone(), base_gen_type_parser()).map(GeneralType::Vector),
            base_gen_type_parser().map(GeneralType::Base),
            array_type_parser(expr.clone(), ty).map(|x| GeneralType::Array(Box::new(x)))
        ))
    })
    .labelled("synthesizable type")
    .boxed()
}

pub fn import_parser<'tokens, 'src: 'tokens, I>()
-> impl Parser<'tokens, I, ImportStatement, ParserExtra<'tokens, 'src>> + Clone
where
    I: ValueInput<'tokens, Token = TokenData<'src>, Span = Coordinate>
{
    just(TokenData::Import)
        .ignore_then(path_parser())
        .then_ignore(just(TokenData::As))
        .then(ident_parser())
        .then_ignore(just(TokenData::Semicolon))
        .labelled("import statement")
        .map(|(path, value)| ImportStatementData {
            import_path: path,
            name: value
        })
        .spanned()
        .boxed()
}

pub fn direction_parser<'tokens, 'src: 'tokens, I>()
-> impl Parser<'tokens, I, PortDirection, ParserExtra<'tokens, 'src>> + Clone
where
    I: ValueInput<'tokens, Token = TokenData<'src>, Span = Coordinate>
{
    select! {
        TokenData::In => PortDir::In,
        TokenData::Out => PortDir::Out,
        TokenData::InOut => PortDir::Inout
    }
    .labelled("port direction")
    .spanned()
    .boxed()
}

pub fn attribute_parser<'tokens, 'src: 'tokens, I>()
-> impl Parser<'tokens, I, Attribute, ParserExtra<'tokens, 'src>> + Clone
where
    I: ValueInput<'tokens, Token = TokenData<'src>, Span = Coordinate>
{
    ident_parser()
        .then(
            expr_parser()
                .separated_by(just(TokenData::Comma))
                .allow_trailing()
                .collect::<Vec<_>>()
                .delimited_by(just(TokenData::LParen), just(TokenData::RParen))
                .or_not()
                .map(|x| x.unwrap_or_default())
        )
        .labelled("attribute")
        .map(|(name, args)| AttributeData { name, args })
        .spanned()
        .boxed()
}

pub fn attributes_parser<'tokens, 'src: 'tokens, I>()
-> impl Parser<'tokens, I, Vec<Attribute>, ParserExtra<'tokens, 'src>> + Clone
where
    I: ValueInput<'tokens, Token = TokenData<'src>, Span = Coordinate>
{
    just(TokenData::Hash)
        .ignore_then(
            attribute_parser()
                .separated_by(just(TokenData::Comma))
                .allow_trailing()
                .collect::<Vec<_>>()
                .delimited_by(just(TokenData::LBracket), just(TokenData::RBracket))
        )
        .labelled("attributes")
        .repeated()
        .collect::<Vec<_>>()
        .map(|x| x.into_iter().flatten().collect::<Vec<_>>())
}

pub fn attributed_parser<'tokens, 'src: 'tokens, I, T>(
    s: impl Parser<'tokens, I, T, ParserExtra<'tokens, 'src>> + Clone + 'tokens
) -> impl Parser<'tokens, I, Attributed<T>, ParserExtra<'tokens, 'src>> + Clone
where
    I: ValueInput<'tokens, Token = TokenData<'src>, Span = Coordinate>,
    T: 'tokens + Clone + std::fmt::Debug
{
    attributes_parser()
        .then(s)
        .map(|(attrs, original)| Attributed { original, attrs })
        .boxed()
}

pub fn port_parser<'tokens, 'src: 'tokens, I>()
-> impl Parser<'tokens, I, PortStatement, ParserExtra<'tokens, 'src>> + Clone
where
    I: ValueInput<'tokens, Token = TokenData<'src>, Span = Coordinate>
{
    just(TokenData::Port)
        .ignore_then(direction_parser())
        .then(ident_parser())
        .then_ignore(just(TokenData::Colon))
        .then(synth_type_parser())
        .then_ignore(just(TokenData::Semicolon))
        .labelled("port")
        .map(|((direction, name), ty)| PortStatementData {
            direction,
            name,
            ty
        })
        .spanned()
        .boxed()
}

pub fn signal_decl_parser<'tokens, 'src: 'tokens, I>()
-> impl Parser<'tokens, I, SignalDeclaration, ParserExtra<'tokens, 'src>> + Clone
where
    I: ValueInput<'tokens, Token = TokenData<'src>, Span = Coordinate>
{
    just(TokenData::Signal)
        .ignore_then(ident_parser())
        .then_ignore(just(TokenData::Colon))
        .then(synth_type_parser())
        .then_ignore(just(TokenData::Semicolon))
        .labelled("signal declaration")
        .map(|(name, ty)| SignalDeclarationData { name, ty })
        .spanned()
        .boxed()
}

pub fn signal_init_parser<'tokens, 'src: 'tokens, I>()
-> impl Parser<'tokens, I, SignalInitialization, ParserExtra<'tokens, 'src>> + Clone
where
    I: ValueInput<'tokens, Token = TokenData<'src>, Span = Coordinate>
{
    just(TokenData::Signal)
        .ignore_then(ident_parser())
        .then_ignore(just(TokenData::Assign))
        .then(expr_parser())
        .then_ignore(just(TokenData::Semicolon))
        .labelled("signal initialization")
        .map(|(name, init)| SignalInitializationData { name, init })
        .spanned()
        .boxed()
}

pub fn routing_parser<'tokens, 'src: 'tokens, I>()
-> impl Parser<'tokens, I, RoutingStatement, ParserExtra<'tokens, 'src>> + Clone
where
    I: ValueInput<'tokens, Token = TokenData<'src>, Span = Coordinate>
{
    expr_parser()
        .then_ignore(just(TokenData::Assign))
        .then(expr_parser())
        .then_ignore(just(TokenData::Semicolon))
        .labelled("routing")
        .map(|(left, right)| RoutingData { left, right })
        .spanned()
        .boxed()
}

pub fn constant_parser<'tokens, 'src: 'tokens, I>()
-> impl Parser<'tokens, I, ConstantStatement, ParserExtra<'tokens, 'src>> + Clone
where
    I: ValueInput<'tokens, Token = TokenData<'src>, Span = Coordinate>
{
    just(TokenData::Const)
        .ignore_then(ident_parser())
        .then_ignore(just(TokenData::Set))
        .then(expr_parser())
        .then_ignore(just(TokenData::Semicolon))
        .labelled("constant statement")
        .map(|(name, value)| ConstantData { name, value })
        .spanned()
        .boxed()
}

pub fn generic_param_parser<'tokens, 'src: 'tokens, I>()
-> impl Parser<'tokens, I, GenericParameter, ParserExtra<'tokens, 'src>> + Clone
where
    I: ValueInput<'tokens, Token = TokenData<'src>, Span = Coordinate>
{
    ident_parser()
        .then_ignore(just(TokenData::Assign))
        .then(expr_parser())
        .labelled("generic parameter")
        .map(|(name, value)| GenericParameterData { name, value })
        .spanned()
        .boxed()
}

pub fn connection_parser<'tokens, 'src: 'tokens, I>()
-> impl Parser<'tokens, I, Connection, ParserExtra<'tokens, 'src>> + Clone
where
    I: ValueInput<'tokens, Token = TokenData<'src>, Span = Coordinate>
{
    ident_parser()
        .then(choice((
            just(TokenData::Assign).to(ConnectionType::SingleNet),
            just(TokenData::ThickArrow).to(ConnectionType::MultiNet)
        )))
        .then(expr_parser())
        .labelled("generic parameter")
        .map(|((name, ty), connection)| ConnectionData {
            name,
            ty,
            connection
        })
        .spanned()
        .boxed()
}

pub fn entity_parser<'tokens, 'src: 'tokens, I>()
-> impl Parser<'tokens, I, EntityStatement, ParserExtra<'tokens, 'src>> + Clone
where
    I: ValueInput<'tokens, Token = TokenData<'src>, Span = Coordinate>
{
    ident_parser()
        .then_ignore(just(TokenData::Colon))
        .then(ident_parser())
        .then(
            generic_param_parser()
                .separated_by(just(TokenData::Comma))
                .allow_trailing()
                .collect::<Vec<_>>()
                .delimited_by(just(TokenData::LTrig), just(TokenData::RTrig))
                .labelled("generic parameter list")
                .or_not()
                .map(Option::unwrap_or_default)
        )
        .then(
            connection_parser()
                .separated_by(just(TokenData::Comma))
                .allow_trailing()
                .collect::<Vec<_>>()
                .delimited_by(just(TokenData::LParen), just(TokenData::RParen))
                .labelled("parameter list")
        )
        .then_ignore(just(TokenData::Semicolon))
        .labelled("entity statement")
        .map(
            |(((name, template), generics), connections)| EntityStatementData {
                name,
                template,
                generics,
                connections
            }
        )
        .spanned()
        .boxed()
}

pub fn register_decl_parser<'tokens, 'src: 'tokens, I>()
-> impl Parser<'tokens, I, RegisterDeclaration, ParserExtra<'tokens, 'src>> + Clone
where
    I: ValueInput<'tokens, Token = TokenData<'src>, Span = Coordinate>
{
    just(TokenData::Register)
        .ignore_then(ident_parser())
        .then_ignore(just(TokenData::Colon))
        .then(synth_type_parser())
        .then_ignore(just(TokenData::Semicolon))
        .labelled("register declaration")
        .map(|(name, ty)| RegisterDeclarationData { name, ty })
        .spanned()
        .boxed()
}

pub fn register_init_parser<'tokens, 'src: 'tokens, I>()
-> impl Parser<'tokens, I, RegisterInitialization, ParserExtra<'tokens, 'src>> + Clone
where
    I: ValueInput<'tokens, Token = TokenData<'src>, Span = Coordinate>
{
    just(TokenData::Register)
        .ignore_then(ident_parser())
        .then_ignore(just(TokenData::Update))
        .then(expr_parser())
        .then_ignore(just(TokenData::Semicolon))
        .labelled("register initialization")
        .map(|(name, init)| RegisterInitializationData { name, init })
        .spanned()
        .boxed()
}

pub fn variable_decl_parser<'tokens, 'src: 'tokens, I>()
-> impl Parser<'tokens, I, VariableDeclaration, ParserExtra<'tokens, 'src>> + Clone
where
    I: ValueInput<'tokens, Token = TokenData<'src>, Span = Coordinate>
{
    just(TokenData::Variable)
        .ignore_then(ident_parser())
        .then_ignore(just(TokenData::Colon))
        .then(synth_type_parser())
        .then_ignore(just(TokenData::Semicolon))
        .labelled("variable declaration")
        .map(|(name, ty)| VariableDeclarationData { name, ty })
        .spanned()
        .boxed()
}

pub fn variable_init_parser<'tokens, 'src: 'tokens, I>()
-> impl Parser<'tokens, I, VariableInitialization, ParserExtra<'tokens, 'src>> + Clone
where
    I: ValueInput<'tokens, Token = TokenData<'src>, Span = Coordinate>
{
    just(TokenData::Variable)
        .ignore_then(ident_parser())
        .then_ignore(just(TokenData::Set))
        .then(expr_parser())
        .then_ignore(just(TokenData::Semicolon))
        .labelled("variable initialization")
        .map(|(name, init)| VariableInitializationData { name, init })
        .spanned()
        .boxed()
}

pub fn block_parser<'tokens, 'src: 'tokens, I>(
    stmt: impl Parser<'tokens, I, ProcessStatement, ParserExtra<'tokens, 'src>> + Clone + 'tokens
) -> impl Parser<'tokens, I, Block, ParserExtra<'tokens, 'src>> + Clone
where
    I: ValueInput<'tokens, Token = TokenData<'src>, Span = Coordinate>
{
    let stmt_with_recovery = stmt.recover_with(via_parser(
        none_of([TokenData::Semicolon, TokenData::RBrace])
            .repeated()
            .at_least(1)
            .map(|_| ProcessStatement::Error)
    ));

    attributed_parser(stmt_with_recovery)
        .repeated()
        .collect::<Vec<_>>()
        .delimited_by(just(TokenData::LBrace), just(TokenData::RBrace))
        .recover_with(via_parser(nested_delimiters(
            TokenData::LBrace,
            TokenData::RBrace,
            [
                (TokenData::LParen, TokenData::RParen),
                (TokenData::LBracket, TokenData::RBracket)
            ],
            |_| Vec::new()
        )))
        .labelled("block")
        .spanned()
        .boxed()
}

pub fn match_arm_parser<'tokens, 'src: 'tokens, I>(
    stmt: impl Parser<'tokens, I, ProcessStatement, ParserExtra<'tokens, 'src>> + Clone + 'tokens
) -> impl Parser<'tokens, I, MatchArm, ParserExtra<'tokens, 'src>> + Clone
where
    I: ValueInput<'tokens, Token = TokenData<'src>, Span = Coordinate>
{
    choice((
        just(TokenData::Default)
            .ignore_then(just(TokenData::ThickArrow))
            .ignore_then(block_parser(stmt.clone()))
            .map(|action| MatchArmData {
                conditions: vec![],
                action
            }),
        expr_parser()
            .separated_by(just(TokenData::Comma))
            .at_least(1)
            .collect::<Vec<_>>()
            .then_ignore(just(TokenData::ThickArrow))
            .then(block_parser(stmt.clone()))
            .map(|(conditions, action)| MatchArmData { conditions, action })
    ))
    .labelled("match arm")
    .spanned()
    .boxed()
}

pub fn match_statement_parser<'tokens, 'src: 'tokens, I>(
    stmt: impl Parser<'tokens, I, ProcessStatement, ParserExtra<'tokens, 'src>> + Clone + 'tokens
) -> impl Parser<'tokens, I, MatchStatement, ParserExtra<'tokens, 'src>> + Clone
where
    I: ValueInput<'tokens, Token = TokenData<'src>, Span = Coordinate>
{
    just(TokenData::Match)
        .ignore_then(expr_parser())
        .then(
            match_arm_parser(stmt)
                .repeated()
                .collect::<Vec<_>>()
                .delimited_by(just(TokenData::LBrace), just(TokenData::RBrace))
        )
        .labelled("match statement")
        .map(|(condition, arms)| MatchStatementData { condition, arms })
        .spanned()
        .boxed()
}

pub fn for_loop_parser<'tokens, 'src: 'tokens, I>(
    stmt: impl Parser<'tokens, I, ProcessStatement, ParserExtra<'tokens, 'src>> + Clone + 'tokens
) -> impl Parser<'tokens, I, ForLoop, ParserExtra<'tokens, 'src>> + Clone
where
    I: ValueInput<'tokens, Token = TokenData<'src>, Span = Coordinate>
{
    just(TokenData::For)
        .ignore_then(ident_parser())
        .then_ignore(just(TokenData::In))
        .then(expr_parser())
        .then(block_parser(stmt))
        .labelled("for loop")
        .map(|((variable, range), body)| ForLoopData {
            variable,
            range,
            body
        })
        .spanned()
        .boxed()
}

pub fn if_parser<'tokens, 'src: 'tokens, I>(
    stmt: impl Parser<'tokens, I, ProcessStatement, ParserExtra<'tokens, 'src>> + Clone + 'tokens
) -> impl Parser<'tokens, I, IfStatement, ParserExtra<'tokens, 'src>> + Clone
where
    I: ValueInput<'tokens, Token = TokenData<'src>, Span = Coordinate>
{
    just(TokenData::If)
        .ignore_then(expr_parser())
        .then(block_parser(stmt.clone()))
        .then(
            just(TokenData::Else)
                .ignore_then(just(TokenData::If))
                .ignore_then(expr_parser())
                .then(block_parser(stmt.clone()))
                .repeated()
                .collect::<Vec<_>>()
                .labelled("else if")
        )
        .then(
            just(TokenData::Else)
                .ignore_then(block_parser(stmt.clone()))
                .labelled("else")
                .or_not()
        )
        .map(|(((condition, then), else_ifs), els)| IfStatementData {
            condition,
            then,
            else_ifs,
            els
        })
        .labelled("if statement")
        .spanned()
        .boxed()
}

pub fn register_assigment_parser<'tokens, 'src: 'tokens, I>()
-> impl Parser<'tokens, I, RegisterAssignment, ParserExtra<'tokens, 'src>> + Clone
where
    I: ValueInput<'tokens, Token = TokenData<'src>, Span = Coordinate>
{
    expr_parser()
        .then_ignore(just(TokenData::Update))
        .then(expr_parser())
        .then_ignore(just(TokenData::Semicolon))
        .labelled("register assignment")
        .map(|(left, right)| RegisterAssignmentData { left, right })
        .spanned()
        .boxed()
}

pub fn variable_assignment_parser<'tokens, 'src: 'tokens, I>()
-> impl Parser<'tokens, I, VariableAssignment, ParserExtra<'tokens, 'src>> + Clone
where
    I: ValueInput<'tokens, Token = TokenData<'src>, Span = Coordinate>
{
    expr_parser()
        .then_ignore(just(TokenData::Set))
        .then(expr_parser())
        .then_ignore(just(TokenData::Semicolon))
        .labelled("register assignment")
        .map(|(left, right)| VariableAssignmentData { left, right })
        .spanned()
        .boxed()
}

pub fn noop_parser<'tokens, 'src: 'tokens, I>()
-> impl Parser<'tokens, I, (), ParserExtra<'tokens, 'src>> + Clone
where
    I: ValueInput<'tokens, Token = TokenData<'src>, Span = Coordinate>
{
    just(TokenData::Semicolon).ignored()
}

pub fn process_statement_parser<'tokens, 'src: 'tokens, I>()
-> impl Parser<'tokens, I, ProcessStatement, ParserExtra<'tokens, 'src>> + Clone
where
    I: ValueInput<'tokens, Token = TokenData<'src>, Span = Coordinate>
{
    recursive(|stmt| {
        choice((
            variable_init_parser().map(ProcessStatement::VariableInitialization),
            variable_decl_parser().map(ProcessStatement::VariableDeclaration),
            constant_parser().map(ProcessStatement::ConstantStatement),
            register_assigment_parser().map(ProcessStatement::RegisterAssignment),
            variable_assignment_parser().map(ProcessStatement::VariableAssignment),
            if_parser(stmt.clone()).map(ProcessStatement::IfStatement),
            match_statement_parser(stmt.clone()).map(ProcessStatement::MatchStatement),
            for_loop_parser(stmt.clone()).map(ProcessStatement::ForLoop),
            block_parser(stmt).map(ProcessStatement::Block),
            noop_parser().map(|_| ProcessStatement::Empty)
        ))
    })
    .boxed()
}

pub fn unconditional_process_statement_parser<'tokens, 'src: 'tokens, I>()
-> impl Parser<'tokens, I, UnconditionalProcessStatement, ParserExtra<'tokens, 'src>> + Clone
where
    I: ValueInput<'tokens, Token = TokenData<'src>, Span = Coordinate>
{
    choice((
        register_decl_parser().map(UnconditionalProcessStatement::RegisterDeclaration),
        register_init_parser().map(UnconditionalProcessStatement::RegisterInitialization),
        routing_parser().map(UnconditionalProcessStatement::Routing),
        process_statement_parser().map(UnconditionalProcessStatement::General)
    ))
    .boxed()
}

pub fn process_parser<'tokens, 'src: 'tokens, I>()
-> impl Parser<'tokens, I, Process, ParserExtra<'tokens, 'src>> + Clone
where
    I: ValueInput<'tokens, Token = TokenData<'src>, Span = Coordinate>
{
    let stmt_with_recovery = unconditional_process_statement_parser().recover_with(via_parser(
        none_of([TokenData::Semicolon, TokenData::RBrace])
            .repeated()
            .at_least(1)
            .map(|_| UnconditionalProcessStatement::General(ProcessStatement::Error))
    ));
    ident_parser()
        .then_ignore(just(TokenData::Colon))
        .then_ignore(just(TokenData::Process))
        .then(
            expr_parser()
                .or_not()
                .delimited_by(just(TokenData::LParen), just(TokenData::RParen))
        )
        .then(
            attributed_parser(stmt_with_recovery)
                .repeated()
                .collect::<Vec<_>>()
                .delimited_by(just(TokenData::LBrace), just(TokenData::RBrace))
                .recover_with(via_parser(nested_delimiters(
                    TokenData::LBrace,
                    TokenData::RBrace,
                    [
                        (TokenData::LParen, TokenData::RParen),
                        (TokenData::LBracket, TokenData::RBracket)
                    ],
                    |_| Vec::new()
                )))
        )
        .map(|((name, sensitivity), body)| ProcessData {
            name,
            sensitivity,
            body
        })
        .labelled("process")
        .spanned()
        .boxed()
}

pub fn module_statement_parser<'tokens, 'src: 'tokens, I>()
-> impl Parser<'tokens, I, ModuleStatement, ParserExtra<'tokens, 'src>> + Clone
where
    I: ValueInput<'tokens, Token = TokenData<'src>, Span = Coordinate>
{
    choice((
        import_parser().map(ModuleStatement::ImportStatement),
        port_parser().map(ModuleStatement::PortStatement),
        signal_decl_parser().map(ModuleStatement::SignalDeclaration),
        signal_init_parser().map(ModuleStatement::SignalInitialization),
        constant_parser().map(ModuleStatement::ConstantStatement),
        routing_parser().map(ModuleStatement::RoutingStatement),
        entity_parser().map(ModuleStatement::EntityStatement),
        process_parser().map(ModuleStatement::Process),
        noop_parser().map(|_| ModuleStatement::Noop)
    ))
    .boxed()
}

pub fn module_parser<'tokens, 'src: 'tokens, I>()
-> impl Parser<'tokens, I, ModuleDeclaration, ParserExtra<'tokens, 'src>> + Clone
where
    I: ValueInput<'tokens, Token = TokenData<'src>, Span = Coordinate>
{
    let stmt_with_recovery = module_statement_parser().recover_with(via_parser(
        none_of([TokenData::Semicolon, TokenData::RBrace])
            .repeated()
            .at_least(1)
            .map(|_| ModuleStatement::Error)
    ));
    just(TokenData::Module)
        .ignore_then(path_parser())
        .then_ignore(just(TokenData::Semicolon))
        .then(
            attributed_parser(stmt_with_recovery)
                .repeated()
                .collect::<Vec<_>>()
                .recover_with(via_parser(nested_delimiters(
                    TokenData::LBrace,
                    TokenData::RBrace,
                    [
                        (TokenData::LParen, TokenData::RParen),
                        (TokenData::LBracket, TokenData::RBracket)
                    ],
                    |_| Vec::new()
                )))
        )
        .map(|(module_path, statements)| ModDecData {
            module_path,
            statements
        })
        .spanned()
        .boxed()
}

pub fn parse_file(
    path: &str,
    src: &str,
    state: &mut ParserState
) -> Result<ModuleDeclaration, Vec<Rich<'static, String, Coordinate>>> {
    let filename: Rc<str> = state.intern(path);
    let eoi = Coordinate {
        filename: Rc::clone(&filename),
        start: src.len(),
        length: 0
    };

    let token_iter = TokenData::lexer(src).spanned().map(|(res, range)| Token {
        coordinate: Coordinate {
            filename: Rc::clone(&filename),
            start: range.start,
            length: range.end - range.start
        },
        value: res.unwrap_or_else(|x| TokenData::Error(x))
    });

    let stream = Input::map(Stream::from_iter(token_iter), eoi, |tok| {
        (tok.value, tok.coordinate)
    });

    module_parser()
        .parse_with_state(stream, state)
        .into_result()
        .map_err(|errs| {
            errs.into_iter()
                .map(|e| e.map_token(|tok| tok.to_string()).into_owned())
                .collect()
        })
}
