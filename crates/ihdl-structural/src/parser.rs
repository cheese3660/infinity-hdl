use crate::{
    data_types::BitString,
    lexer::{Coordinate, Token, TokenData, TokenData::Module},
};
use ariadne::Span;
use chumsky::{
    Parser,
    error::Rich,
    extra,
    input,
    input::{Stream, ValueInput},
    prelude::*,
    primitive::select,
    select,
};
use logos::Logos;
use std::{collections::HashSet, rc::Rc};

#[derive(Default)]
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

pub(crate) type ParserState = extra::SimpleState<Interner>;

type ParserExtra<'tokens, 'src> =
    extra::Full<Rich<'tokens, TokenData<'src>, Coordinate>, ParserState, ()>;

type ParserInput<'tokens, 'b, 'src, I> =
    input::MapExtra<'tokens, 'b, I, ParserExtra<'tokens, 'src>>;

pub trait ParserExtension<'tokens, I, E>: Parser<'tokens, I, NodeData, E> + Sized + Clone
where
    I: Input<'tokens, Span = Coordinate>,
    E: extra::ParserExtra<'tokens, I>
{
    fn spanned(self) -> impl Parser<'tokens, I, Node, E> {
        self.map_with(|data, e| Node {
            coordinate: e.span(),
            data
        })
    }
}

impl<'tokens, I, E, P> ParserExtension<'tokens, I, E> for P
where
    I: Input<'tokens, Span = Coordinate>,
    E: extra::ParserExtra<'tokens, I>,
    P: Parser<'tokens, I, NodeData, E> + Clone
{
}

pub enum BaseType {
    Bit
}

pub enum PortDirection {
    In,
    Out,
    Inout
}

pub enum NodeData {
    Error,
    // ModuleDeclaration(Vec<Rc<str>>),
    ModuleDeclaration {
        path: Rc<str>,
        statements: Vec<Node>
    },
    ImportStatement {
        path: Rc<str>,
        ident: Rc<str>
    },
    SignalName(Rc<str>),

    BaseType(BaseType),
    PortDirection(PortDirection),

    VectorType {
        base: Box<Node>,
        range: Box<Node>
    },

    Range {
        from: i64,
        down_to: i64
    },

    Port {
        direction: Box<Node>,
        ty: Box<Node>,
        name: Rc<str>
    },

    Signal {
        ty: Box<Node>,
        name: Rc<str>
    },

    InferredSignal {
        name: Rc<str>,
        from: Box<Node>
    },

    SignalVector {
        base: Box<Node>,
        range: Box<Node>
    },

    Concatenation(Box<Node>, Box<Node>),
    Aliasing(Box<Node>, Box<Node>),
    Routing(Box<Node>, Box<Node>),

    Instantiation {
        name: Rc<str>,
        template: Rc<str>,
        generics: Vec<Node>,
        connections: Vec<Node>
    },

    Generic {
        name: Rc<str>,
        value: i64
    },

    Connection {
        name: Rc<str>,
        to: Box<Node>
    },

    BitString(BitString),
    NoConnection
}

pub struct Node {
    pub coordinate: Coordinate,
    pub data: NodeData
}

macro_rules! rule {
    ($name:ident = $expr:expr) => {
        let $name: Boxed<'tokens, 'tokens, I, _, ParserExtra<'tokens, 'src>> = ($expr).boxed();
    };
}

pub(crate) fn parser<'tokens, 'src: 'tokens, I>()
-> impl Parser<'tokens, I, Node, ParserExtra<'tokens, 'src>>
where
    I: ValueInput<'tokens, Token = TokenData<'src>, Span = Coordinate>
{
    rule!(
        ident = select! {
            TokenData::Identifier(ident) => ident
        }
        .labelled("identifier")
        .map_with(|s, e: &mut ParserInput<I>| e.state().intern(s))
    );
    rule!(
        number = select! {
            TokenData::Number(number) => number,
        }
        .labelled("number")
    );
    rule!(
        path = ident
            .clone()
            .separated_by(just(TokenData::Dot))
            .at_least(1)
            .collect::<Vec<_>>()
            .labelled("module path")
            .map_with(|s, e: &mut ParserInput<I>| e.state().intern(s.join(".").as_str()))
    );

    rule!(
        module_decl = just(Module)
            .ignore_then(path.clone())
            .then_ignore(just(TokenData::Semicolon))
            .labelled("module declaration")
    );

    // let module_statement = select! {
    //     TokenData::Import()
    // }.labelled("module statement");

    rule!(
        base_type = just(TokenData::Bit)
            .ignored()
            .map(|_| NodeData::BaseType(BaseType::Bit))
            .spanned()
    );
    rule!(
        range = just(TokenData::LBracket)
            .ignore_then(number.clone())
            .then(just(TokenData::Colon).ignore_then(number.clone()).or_not())
            .then_ignore(just(TokenData::RBracket))
            .labelled("range")
            .map(|(from, down_to)| NodeData::Range {
                from,
                down_to: down_to.unwrap_or(from)
            })
            .spanned()
    );

    rule!(
        signal_type = base_type
            .then(range.clone().or_not())
            .map_with(|(base, vec), e| match vec {
                Some(v) => Node {
                    data: NodeData::VectorType {
                        base: Box::new(base),
                        range: Box::new(v)
                    },
                    coordinate: e.span()
                },
                None => base
            })
            .labelled("signal type")
            .boxed()
    );

    rule!(
        direction = select! {
            TokenData::In => PortDirection::In,
            TokenData::Out => PortDirection::Out,
            TokenData::InOut => PortDirection::Inout,
        }
        .labelled("port direction")
        .map(|x| NodeData::PortDirection(x))
        .spanned()
    );

    rule!(
        import_statement = just(TokenData::Import)
            .ignore_then(path.clone())
            .then_ignore(just(TokenData::As))
            .then(ident.clone())
            .then_ignore(just(TokenData::Semicolon))
            .labelled("import statement")
            .map(|(path, ident)| NodeData::ImportStatement { path, ident })
            .spanned()
    );

    rule!(
        bit_string = select!(
            TokenData::BitString(bs) => BitString::from_binary(bs),
            TokenData::OctString(os) => BitString::from_octal(os),
            TokenData::HexString(hs) => BitString::from_hex(hs),
        )
        .map(|x| NodeData::BitString(x))
        .labelled("bit string")
    );

    rule!(
        no_connection = just(TokenData::NoConnection)
            .map(|_| NodeData::NoConnection)
            .labelled("*")
    );

    rule!(
        signal_primary = choice((
            ident.clone().map(|x| NodeData::SignalName(x)),
            bit_string,
            no_connection
        ))
        .spanned()
    );

    rule!(
        signal_expression = recursive(|expr| {
            let paren_expr = expr.delimited_by(just(TokenData::LParen), just(TokenData::RParen));

            let atom = choice((signal_primary.clone(), paren_expr));

            rule!(
                postfix = atom.foldl_with(range.clone().repeated(), |lhs, sub, e| Node {
                    coordinate: e.span(),
                    data: NodeData::SignalVector {
                        base: Box::new(lhs),
                        range: Box::new(sub)
                    }
                })
            );

            rule!(
                concat = postfix.clone().foldl_with(
                    just(TokenData::Concat)
                        .ignore_then(postfix.clone())
                        .repeated(),
                    |lhs, rhs, e| Node {
                        coordinate: e.span(),
                        data: NodeData::Concatenation(Box::new(lhs), Box::new(rhs))
                    }
                )
            );

            concat.clone().foldl_with(
                just(TokenData::Alias)
                    .ignore_then(concat.clone())
                    .repeated(),
                |lhs, rhs, e| Node {
                    coordinate: e.span(),
                    data: NodeData::Aliasing(Box::new(lhs), Box::new(rhs))
                }
            )
        })
    );

    rule!(
        port_statement = just(TokenData::Port)
            .ignore_then(direction)
            .then(ident.clone())
            .then_ignore(just(TokenData::Colon))
            .then(signal_type.clone())
            .then_ignore(just(TokenData::Semicolon))
            .map(|((direction, name), ty)| NodeData::Port {
                direction: Box::new(direction),
                name,
                ty: Box::new(ty)
            })
            .labelled("port declaration")
            .spanned()
    );

    rule!(
        signal_statement = just(TokenData::Signal)
            .ignore_then(ident.clone())
            .then_ignore(just(TokenData::Colon))
            .then(signal_type.clone())
            .then_ignore(just(TokenData::Semicolon))
            .labelled("signal statement")
            .map(|(name, ty)| NodeData::Signal {
                name,
                ty: Box::new(ty)
            })
            .spanned()
    );

    rule!(
        signal_initialization = just(TokenData::Signal)
            .ignore_then(ident.clone())
            .then_ignore(just(TokenData::Assign))
            .then(signal_expression.clone())
            .then_ignore(just(TokenData::Semicolon))
            .labelled("signal initialization")
            .map(|(i, e)| NodeData::InferredSignal {
                name: i,
                from: Box::new(e)
            })
            .spanned()
    );

    rule!(
        routing_statement = signal_expression
            .clone()
            .then_ignore(just(TokenData::Assign))
            .then(signal_expression.clone())
            .then_ignore(just(TokenData::Semicolon))
            .labelled("routing statement")
            .map(|(a, b)| NodeData::Routing(Box::new(a), Box::new(b)))
            .spanned()
    );

    rule!(
        connection = ident
            .clone()
            .then_ignore(just(TokenData::Assign))
            .then(signal_expression.clone())
            .map(|(name, to)| NodeData::Connection {
                name,
                to: Box::new(to)
            })
            .labelled("connection")
            .spanned()
    );

    rule!(
        connection_list = connection
            .separated_by(just(TokenData::Comma))
            .collect::<Vec<_>>()
            .delimited_by(just(TokenData::LParen), just(TokenData::RParen))
            .labelled("connection list")
    );

    rule!(
        generic = ident
            .clone()
            .then_ignore(just(TokenData::Assign))
            .then(number.clone())
            .labelled("generic")
            .map(|(name, value)| NodeData::Generic { name, value })
            .spanned()
    );

    rule!(
        generic_list = generic
            .clone()
            .separated_by(just(TokenData::Comma))
            .collect::<Vec<_>>()
            .delimited_by(just(TokenData::LTrig), just(TokenData::RTrig))
            .labelled("generic list")
    );

    rule!(
        instantiation = ident
            .clone()
            .then_ignore(just(TokenData::Colon))
            .then(ident.clone())
            .then(generic_list.or_not())
            .then(connection_list)
            .labelled("entity instantiation")
            .map(|(((name, template), generics), connections)| {
                NodeData::Instantiation {
                    name,
                    template,
                    generics: generics.unwrap_or_default(),
                    connections
                }
            })
            .then_ignore(just(TokenData::Semicolon))
            .spanned()
    );

    let recover_stmt = none_of([TokenData::Semicolon])
        .repeated()
        .then(just(TokenData::Semicolon))
        .map_with(|_, e| Node {
            coordinate: e.span(),
            data: NodeData::Error
        });

    let module_statement = choice((
        import_statement,
        port_statement,
        signal_statement,
        signal_initialization,
        routing_statement,
        instantiation
    ))
    .labelled("module statement")
    .recover_with(via_parser(recover_stmt));

    let module_statements = module_statement.repeated().collect::<Vec<_>>();
    module_decl
        .then(module_statements)
        .map(|(path, statements)| NodeData::ModuleDeclaration { path, statements })
        .then_ignore(end())
        .spanned()
}

pub(crate) fn parse_file(
    path: &str,
    src: &str,
    state: &mut ParserState
) -> Result<Node, Vec<Rich<'static, String, Coordinate>>> {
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
        data: res.unwrap_or_else(|x| TokenData::Error(x))
    });

    // let stream = Stream::from_iter(token_iter).map(eoi, |tok| (tok.data, tok.coordinate));
    let stream = Input::map(Stream::from_iter(token_iter), eoi, |tok| {
        (tok.data, tok.coordinate)
    });

    parser()
        .parse_with_state(stream, state)
        .into_result()
        .map_err(|errs| {
            errs.into_iter()
                .map(|e| e.map_token(|tok| tok.to_string()).into_owned())
                .collect()
        })
}
