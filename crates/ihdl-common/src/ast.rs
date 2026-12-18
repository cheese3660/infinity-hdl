// We are going to do this in an interesting way to gain more pub type safety
// And also more granularly give errors rather than the quick and dirty
// way we did structural IHDL
use crate::{Coordinate, Locatable, Located};
use std::{
    fmt::{Display, Formatter},
    rc::Rc
};
// Very basic single member structs

pub struct ModDecData<S = ModuleStatement> {
    pub module_path: ModulePath,
    pub statements: Vec<S>
}
pub enum ModuleStatement {
    Error,
    ImportStatement(ImportStatement),
    PortStatement(PortStatement),
    SignalDeclaration(SignalDeclaration),
    SignalInitialization(SignalInitialization),
    RoutingStatement(RoutingStatement),
    ConstantStatement(ConstantStatement),
    EntityStatement(EntityStatement),
    Process(Process),
    Noop
}

impl Locatable for ModuleStatement {
    fn location(&self) -> Option<&Coordinate> {
        match self {
            ModuleStatement::Error => None,
            ModuleStatement::ImportStatement(i) => i.location(),
            ModuleStatement::PortStatement(p) => p.location(),
            ModuleStatement::SignalDeclaration(s) => s.location(),
            ModuleStatement::SignalInitialization(i) => i.location(),
            ModuleStatement::RoutingStatement(r) => r.location(),
            ModuleStatement::ConstantStatement(c) => c.location(),
            ModuleStatement::EntityStatement(e) => e.location(),
            ModuleStatement::Process(p) => p.location(),
            ModuleStatement::Noop => None
        }
    }
}

pub type ModuleDeclaration = Located<ModDecData>;

pub struct ImportStatementData {
    pub import_path: ModulePath,
    pub name: Ident
}

pub type ImportStatement = Located<ImportStatementData>;

pub struct PortStatementData {
    pub direction: PortDirection,
    pub name: Ident,
    pub ty: SynthType
}

pub type PortStatement = Located<PortStatementData>;

pub struct SignalDeclarationData {
    pub name: Ident,
    pub ty: SynthType
}

pub type SignalDeclaration = Located<SignalDeclarationData>;

pub struct SignalInitializationData {
    pub name: Ident,
    pub init: Expression
}

pub type SignalInitialization = Located<SignalInitializationData>;

pub struct RoutingData {
    pub left: Expression,
    pub right: Expression
}

pub type RoutingStatement = Located<RoutingData>;

pub struct ConstantData {
    pub name: Ident,
    pub value: Expression
}

pub type ConstantStatement = Located<ConstantData>;

pub enum Expression {
    Primary(Primary),
    Unary(Box<UnaryOp>),
    Binary(Box<BinaryOp>),
    Ternary(Box<Ternary>),
    Cast(Box<Cast>)
}

impl Expression {
    pub fn precedence(&self) -> u16 {
        match self {
            Expression::Primary(_) => 100,
            Expression::Binary(b) => b.value.op.precedence(),
            Expression::Unary(u) => u.value.op.precedence(),
            Expression::Ternary(_) => TernaryData::PRECENDENCE,
            Expression::Cast(_) => CastData::PRECEDENCE
        }
    }
}

impl Locatable for Expression {
    fn location(&self) -> Option<&Coordinate> {
        match self {
            Expression::Primary(p) => p.location(),
            Expression::Unary(u) => u.location(),
            Expression::Binary(b) => b.location(),
            Expression::Ternary(t) => t.location(),
            Expression::Cast(c) => c.location()
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnaryOperation {
    Not
}

impl UnaryOperation {
    pub const fn precedence(self) -> u16 {
        match self {
            UnaryOperation::Not => 85
        }
    }
}

pub struct UnaryOpData {
    pub op: UnaryOperation,
    pub expr: Expression
}

pub type UnaryOp = Located<UnaryOpData>;

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum BinaryOperation {
    Index,
    Concatenate,
    Alias,
    And,
    Or,
    Xor,
    Equate,
    NotEquate,
    Range
}

impl BinaryOperation {
    pub const fn precedence(self) -> u16 {
        match self {
            BinaryOperation::Index | BinaryOperation::Range => 90,
            BinaryOperation::Concatenate => 80,
            BinaryOperation::Equate | BinaryOperation::NotEquate => 50,
            BinaryOperation::And => 40,
            BinaryOperation::Xor => 30,
            BinaryOperation::Or | BinaryOperation::Alias => 20
        }
    }
}

pub struct BinaryOpData {
    pub op: BinaryOperation,
    pub left: Expression,
    pub right: Expression
}

pub type BinaryOp = Located<BinaryOpData>;

pub struct TernaryData {
    pub on_true: Expression,
    pub condition: Expression,
    pub on_false: Option<Expression>
}

impl TernaryData {
    pub const PRECENDENCE: u16 = 10;
}

pub type Ternary = Located<TernaryData>;

pub struct CastData {
    pub orig: Expression,
    pub to: GeneralType
}

impl CastData {
    pub const PRECEDENCE: u16 = 95;
}

pub type Cast = Located<CastData>;

pub enum Primary {
    Identifier(Ident),
    Number(Number),
    String(BitString),
    NoConnect(NoConnect)
}

impl Locatable for Primary {
    fn location(&self) -> Option<&Coordinate> {
        match self {
            Primary::Identifier(i) => i.location(),
            Primary::Number(n) => n.location(),
            Primary::String(s) => s.location(),
            Primary::NoConnect(nc) => nc.location()
        }
    }
}

pub struct EntityStatementData {
    pub name: Ident,
    pub template: Ident,
    pub generics: Vec<GenericParameter>,
    pub connections: Vec<Connection>
}

pub type EntityStatement = Located<EntityStatementData>;

pub struct GenericParameterData {
    pub name: Ident,
    pub value: Expression
}

pub type GenericParameter = Located<GenericParameterData>;

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum ConnectionType {
    SingleNet,
    MultiNet
}

impl Display for ConnectionType {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            ConnectionType::SingleNet => write!(f, "single-net"),
            ConnectionType::MultiNet => write!(f, "multi-net")
        }
    }
}

pub struct ConnectionData {
    pub ty: ConnectionType,
    pub name: Ident,
    pub connection: Expression
}
pub type Connection = Located<ConnectionData>;

pub type ModulePath = Located<Rc<str>>;

#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
pub enum PortDir {
    In,
    Out,
    Inout
}
impl Display for PortDir {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            PortDir::In => write!(f, "in"),
            PortDir::Out => write!(f, "out"),
            PortDir::Inout => write!(f, "inout")
        }
    }
}

pub type PortDirection = Located<PortDir>;

pub enum SynthType {
    Base(BaseSynthType),
    // Since vectors can only be one dimensional, push them down to the base
    Vector(Box<VectorType<BaseSynthType>>),
    Array(Box<ArrayType<SynthType>>)
}

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum BaseSynthTy {
    Bit
}

pub type BaseSynthType = Located<BaseSynthTy>;

pub struct VectorTypeData<T> {
    pub base: T,
    pub bounds: Expression
}

pub type VectorType<T> = Located<VectorTypeData<T>>;

pub struct ArrayTypeData<T> {
    pub base: T,
    pub length: Expression
}
pub type ArrayType<T> = Located<ArrayTypeData<T>>;

pub enum GeneralType {
    Base(BaseType),
    Vector(Box<VectorType<BaseType>>),
    Array(Box<ArrayType<GeneralType>>)
}

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum BaseTy {
    Number,
    Range,
    Synth(BaseSynthTy)
}

pub type BaseType = Located<BaseTy>;

pub struct ProcessData {
    pub name: Ident,
    pub sensitivity: Option<Expression>,
    pub body: Vec<UnconditionalProcessStatement>
}

pub type Process = Located<ProcessData>;

pub enum UnconditionalProcessStatement {
    Routing(RoutingStatement),
    RegisterDeclaration(RegisterDeclaration),
    RegisterInitialization(RegisterInitialization),
    General(ProcessStatement)
}

pub struct RegisterDeclarationData {
    pub name: Ident,
    pub ty: SynthType
}

pub type RegisterDeclaration = Located<RegisterDeclarationData>;

pub struct RegisterInitializationData {
    pub name: Ident,
    pub init: Expression
}
pub type RegisterInitialization = Located<RegisterInitializationData>;

pub enum ProcessStatement {
    Error,
    VariableDeclaration(VariableDeclaration),
    VariableInitialization(VariableInitialization),
    ConstantStatement(ConstantStatement),
    VariableAssignment(VariableAssignment),
    RegisterAssignment(RegisterAssignment),
    IfStatement(IfStatement),
    MatchStatement(MatchStatement),
    ForLoop(ForLoop),
    Block(Block),
    Empty
}

pub struct VariableDeclarationData {
    pub name: Ident,
    pub ty: SynthType
}

pub type VariableDeclaration = Located<VariableDeclarationData>;

pub struct VariableInitializationData {
    pub name: Ident,
    pub init: Expression
}
pub type VariableInitialization = Located<VariableInitializationData>;

pub struct RegisterAssignmentData {
    pub left: Expression,
    pub right: Expression
}

pub type RegisterAssignment = Located<RegisterAssignmentData>;

pub struct VariableAssignmentData {
    pub left: Expression,
    pub right: Expression
}
pub type VariableAssignment = Located<VariableAssignmentData>;

pub struct IfStatementData {
    pub condition: Expression,
    pub then: Block,
    pub else_ifs: Vec<(Expression, Block)>,
    pub els: Option<Block>
}

pub type IfStatement = Located<IfStatementData>;

pub struct MatchStatementData {
    pub condition: Expression,
    pub arms: Vec<MatchArm>
}

pub type MatchStatement = Located<MatchStatementData>;

pub struct MatchArmData {
    pub conditions: Vec<Expression>,
    pub action: Block
}

pub type MatchArm = Located<MatchArmData>;

pub struct ForLoopData {
    pub variable: Ident,
    pub range: Expression,
    pub body: Block
}

pub type ForLoop = Located<ForLoopData>;

pub type Block = Located<Vec<ProcessStatement>>;

pub type Ident = Located<Rc<str>>;
pub type Number = Located<i64>;
pub type BitString = Located<crate::BitString>;

pub type NoConnect = Located<()>;
