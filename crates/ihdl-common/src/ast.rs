// We are going to do this in an interesting way to gain more pub type safety
// And also more granularly give errors rather than the quick and dirty
// way we did structural IHDL
use crate::{Coordinate, IhdlNumber, Locatable, Located, Synthetic};
use std::{
    fmt::{Debug, Display, Formatter},
    ops::Deref,
    rc::Rc
};
// Very basic single member structs

#[derive(Clone, Debug)]
pub struct ModDecData<S: Clone + Debug = ModuleStatement> {
    pub module_path: ModulePath,
    pub statements: Vec<Attributed<S>>
}

impl<S: Clone + Debug> ModDecData<S> {
    pub fn new(path: impl Into<ModulePath>) -> Self {
        Self {
            module_path: path.into(),
            statements: Vec::new()
        }
    }

    pub fn add(&mut self, v: impl Into<Attributed<S>>) {
        self.statements.push(v.into());
    }
    pub fn add_with_attrs(&mut self, v: impl Into<Attributed<S>>, attrs: Vec<Attribute>) {
        let mut result = v.into();
        result.attrs.extend(attrs);
        self.statements.push(result);
    }
}

pub type ModuleDeclaration = Located<ModDecData>;

impl<S: Clone + Debug> From<ModDecData<S>> for Located<ModDecData<S>> {
    fn from(data: ModDecData<S>) -> Self {
        data.synth()
    }
}

#[derive(Clone, Debug)]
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
    fn location(&self) -> Coordinate {
        match self {
            ModuleStatement::Error => Coordinate::default(),
            ModuleStatement::ImportStatement(i) => i.location(),
            ModuleStatement::PortStatement(p) => p.location(),
            ModuleStatement::SignalDeclaration(s) => s.location(),
            ModuleStatement::SignalInitialization(i) => i.location(),
            ModuleStatement::RoutingStatement(r) => r.location(),
            ModuleStatement::ConstantStatement(c) => c.location(),
            ModuleStatement::EntityStatement(e) => e.location(),
            ModuleStatement::Process(p) => p.location(),
            ModuleStatement::Noop => Coordinate::default()
        }
    }
}

pub type AttributedModuleStatement = Attributed<ModuleStatement>;

impl<T: Into<ModuleStatement>> From<T> for AttributedModuleStatement {
    fn from(value: T) -> Self {
        Self {
            original: value.into(),
            attrs: Vec::new()
        }
    }
}

#[derive(Clone, Debug)]
pub struct ImportStatementData {
    pub import_path: ModulePath,
    pub name: Ident
}

impl ImportStatementData {
    pub fn new(import_path: impl Into<ModulePath>, name: impl Into<Ident>) -> Self {
        Self {
            import_path: import_path.into(),
            name: name.into()
        }
    }
}

impl From<ImportStatementData> for ModuleStatement {
    fn from(value: ImportStatementData) -> Self {
        ModuleStatement::ImportStatement(value.synth())
    }
}

pub type ImportStatement = Located<ImportStatementData>;

impl From<ImportStatementData> for ImportStatement {
    fn from(value: ImportStatementData) -> Self {
        value.synth()
    }
}

impl From<ImportStatement> for ModuleStatement {
    fn from(value: ImportStatement) -> Self {
        ModuleStatement::ImportStatement(value)
    }
}

#[derive(Clone, Debug)]
pub struct PortStatementData {
    pub direction: PortDirection,
    pub name: Ident,
    pub ty: SynthType
}

impl PortStatementData {
    pub fn new(
        direction: impl Into<PortDirection>,
        name: impl Into<Ident>,
        ty: impl Into<SynthType>
    ) -> Self {
        Self {
            direction: direction.into(),
            name: name.into(),
            ty: ty.into()
        }
    }
}

impl From<PortStatementData> for ModuleStatement {
    fn from(value: PortStatementData) -> Self {
        ModuleStatement::PortStatement(value.synth())
    }
}

pub type PortStatement = Located<PortStatementData>;

impl From<PortStatementData> for PortStatement {
    fn from(value: PortStatementData) -> Self {
        value.synth()
    }
}

impl From<PortStatement> for ModuleStatement {
    fn from(value: PortStatement) -> Self {
        ModuleStatement::PortStatement(value)
    }
}

#[derive(Clone, Debug)]
pub struct SignalDeclarationData {
    pub name: Ident,
    pub ty: SynthType
}

impl SignalDeclarationData {
    pub fn new(name: impl Into<Ident>, ty: impl Into<SynthType>) -> Self {
        Self {
            name: name.into(),
            ty: ty.into()
        }
    }
}

impl From<SignalDeclarationData> for ModuleStatement {
    fn from(value: SignalDeclarationData) -> Self {
        ModuleStatement::SignalDeclaration(value.synth())
    }
}

pub type SignalDeclaration = Located<SignalDeclarationData>;

impl From<SignalDeclarationData> for SignalDeclaration {
    fn from(value: SignalDeclarationData) -> Self {
        value.synth()
    }
}

impl From<SignalDeclaration> for ModuleStatement {
    fn from(value: SignalDeclaration) -> Self {
        ModuleStatement::SignalDeclaration(value)
    }
}

#[derive(Clone, Debug)]
pub struct SignalInitializationData {
    pub name: Ident,
    pub init: Expression
}

impl SignalInitializationData {
    pub fn new(name: impl Into<Ident>, init: impl Into<Expression>) -> Self {
        Self {
            name: name.into(),
            init: init.into()
        }
    }
}

impl From<SignalInitializationData> for ModuleStatement {
    fn from(value: SignalInitializationData) -> Self {
        ModuleStatement::SignalInitialization(value.synth())
    }
}

pub type SignalInitialization = Located<SignalInitializationData>;

impl From<SignalInitializationData> for SignalInitialization {
    fn from(value: SignalInitializationData) -> Self {
        value.synth()
    }
}

impl From<SignalInitialization> for ModuleStatement {
    fn from(value: SignalInitialization) -> Self {
        ModuleStatement::SignalInitialization(value)
    }
}

#[derive(Clone, Debug)]
pub struct RoutingData {
    pub left: Expression,
    pub right: Expression
}

impl RoutingData {
    pub fn new(left: impl Into<Expression>, right: impl Into<Expression>) -> Self {
        RoutingData {
            left: left.into(),
            right: right.into()
        }
    }
}

impl From<RoutingData> for ModuleStatement {
    fn from(value: RoutingData) -> Self {
        ModuleStatement::RoutingStatement(value.synth())
    }
}

pub type RoutingStatement = Located<RoutingData>;

impl From<RoutingData> for RoutingStatement {
    fn from(value: RoutingData) -> Self {
        value.synth()
    }
}

impl From<RoutingStatement> for ModuleStatement {
    fn from(value: RoutingStatement) -> Self {
        ModuleStatement::RoutingStatement(value)
    }
}

#[derive(Clone, Debug)]
pub struct ConstantData {
    pub name: Ident,
    pub value: Expression
}

impl ConstantData {
    pub fn new(name: impl Into<Ident>, value: impl Into<Expression>) -> Self {
        ConstantData {
            name: name.into(),
            value: value.into()
        }
    }
}

impl From<ConstantData> for ModuleStatement {
    fn from(value: ConstantData) -> Self {
        ModuleStatement::ConstantStatement(value.synth())
    }
}

pub type ConstantStatement = Located<ConstantData>;

impl From<ConstantData> for ConstantStatement {
    fn from(value: ConstantData) -> Self {
        value.synth()
    }
}

impl From<ConstantStatement> for ModuleStatement {
    fn from(value: ConstantStatement) -> Self {
        ModuleStatement::ConstantStatement(value)
    }
}

#[derive(Clone, Debug)]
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

    pub fn not(a: impl Into<Expression>) -> UnaryOpData {
        UnaryOpData {
            op: UnaryOperation::Not,
            expr: a.into()
        }
    }

    pub fn buffer(a: impl Into<Expression>) -> UnaryOpData {
        UnaryOpData {
            op: UnaryOperation::Buffer,
            expr: a.into()
        }
    }

    pub fn index(lhs: impl Into<Expression>, rhs: impl Into<Expression>) -> BinaryOpData {
        BinaryOpData {
            op: BinaryOperation::Index,
            left: lhs.into(),
            right: rhs.into()
        }
    }

    pub fn concat(lhs: impl Into<Expression>, rhs: impl Into<Expression>) -> BinaryOpData {
        BinaryOpData {
            op: BinaryOperation::Concatenate,
            left: lhs.into(),
            right: rhs.into()
        }
    }

    pub fn alias(lhs: impl Into<Expression>, rhs: impl Into<Expression>) -> BinaryOpData {
        BinaryOpData {
            op: BinaryOperation::Alias,
            left: lhs.into(),
            right: rhs.into()
        }
    }

    pub fn and(lhs: impl Into<Expression>, rhs: impl Into<Expression>) -> BinaryOpData {
        BinaryOpData {
            op: BinaryOperation::And,
            left: lhs.into(),
            right: rhs.into()
        }
    }

    pub fn or(lhs: impl Into<Expression>, rhs: impl Into<Expression>) -> BinaryOpData {
        BinaryOpData {
            op: BinaryOperation::Or,
            left: lhs.into(),
            right: rhs.into()
        }
    }

    pub fn xor(lhs: impl Into<Expression>, rhs: impl Into<Expression>) -> BinaryOpData {
        BinaryOpData {
            op: BinaryOperation::Xor,
            left: lhs.into(),
            right: rhs.into()
        }
    }

    pub fn equate(lhs: impl Into<Expression>, rhs: impl Into<Expression>) -> BinaryOpData {
        BinaryOpData {
            op: BinaryOperation::Equate,
            left: lhs.into(),
            right: rhs.into()
        }
    }

    pub fn not_equate(lhs: impl Into<Expression>, rhs: impl Into<Expression>) -> BinaryOpData {
        BinaryOpData {
            op: BinaryOperation::NotEquate,
            left: lhs.into(),
            right: rhs.into()
        }
    }

    pub fn range(lhs: impl Into<Expression>, rhs: impl Into<Expression>) -> BinaryOpData {
        BinaryOpData {
            op: BinaryOperation::Range,
            left: lhs.into(),
            right: rhs.into()
        }
    }

    pub fn add(lhs: impl Into<Expression>, rhs: impl Into<Expression>) -> BinaryOpData {
        BinaryOpData {
            op: BinaryOperation::Add,
            left: lhs.into(),
            right: rhs.into()
        }
    }

    pub fn sub(lhs: impl Into<Expression>, rhs: impl Into<Expression>) -> BinaryOpData {
        BinaryOpData {
            op: BinaryOperation::Subtract,
            left: lhs.into(),
            right: rhs.into()
        }
    }

    pub fn mul(lhs: impl Into<Expression>, rhs: impl Into<Expression>) -> BinaryOpData {
        BinaryOpData {
            op: BinaryOperation::Multiply,
            left: lhs.into(),
            right: rhs.into()
        }
    }

    pub fn div(lhs: impl Into<Expression>, rhs: impl Into<Expression>) -> BinaryOpData {
        BinaryOpData {
            op: BinaryOperation::Divide,
            left: lhs.into(),
            right: rhs.into()
        }
    }

    pub fn modulo(lhs: impl Into<Expression>, rhs: impl Into<Expression>) -> BinaryOpData {
        BinaryOpData {
            op: BinaryOperation::Modulo,
            left: lhs.into(),
            right: rhs.into()
        }
    }

    pub fn ternary(
        on_true: impl Into<Expression>,
        condition: impl Into<Expression>,
        on_false: Option<impl Into<Expression>>
    ) -> TernaryData {
        TernaryData {
            on_true: on_true.into(),
            condition: condition.into(),
            on_false: on_false.map(|f| f.into())
        }
    }

    pub fn cast(orig: impl Into<Expression>, ty: impl Into<GeneralType>) -> CastData {
        CastData {
            orig: orig.into(),
            to: ty.into()
        }
    }
}

impl Locatable for Expression {
    fn location(&self) -> Coordinate {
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
    Not,
    Buffer
}

impl UnaryOperation {
    pub const fn precedence(self) -> u16 {
        match self {
            UnaryOperation::Not => 85,
            UnaryOperation::Buffer => 85
        }
    }
}

#[derive(Clone, Debug)]
pub struct UnaryOpData {
    pub op: UnaryOperation,
    pub expr: Expression
}

impl From<UnaryOpData> for Expression {
    fn from(value: UnaryOpData) -> Self {
        Expression::Unary(Box::new(value.synth()))
    }
}

pub type UnaryOp = Located<UnaryOpData>;

impl From<UnaryOpData> for UnaryOp {
    fn from(value: UnaryOpData) -> Self {
        value.synth()
    }
}

impl From<UnaryOp> for Expression {
    fn from(value: UnaryOp) -> Self {
        Expression::Unary(Box::new(value))
    }
}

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
    Range,
    Add,
    Subtract,
    Multiply,
    Divide,
    Modulo
}

impl BinaryOperation {
    pub const fn precedence(self) -> u16 {
        match self {
            BinaryOperation::Index | BinaryOperation::Range => 90,
            BinaryOperation::Concatenate => 80,
            BinaryOperation::Equate | BinaryOperation::NotEquate => 50,
            BinaryOperation::And => 40,
            BinaryOperation::Xor => 30,
            BinaryOperation::Or => 28,
            BinaryOperation::Add | BinaryOperation::Subtract => 25,
            BinaryOperation::Multiply | BinaryOperation::Divide | BinaryOperation::Modulo => 23,
            BinaryOperation::Alias => 20
        }
    }
}

#[derive(Clone, Debug)]
pub struct BinaryOpData {
    pub op: BinaryOperation,
    pub left: Expression,
    pub right: Expression
}

impl From<BinaryOpData> for Expression {
    fn from(value: BinaryOpData) -> Self {
        Expression::Binary(Box::new(value.synth()))
    }
}

pub type BinaryOp = Located<BinaryOpData>;

impl From<BinaryOp> for Expression {
    fn from(value: BinaryOp) -> Self {
        Expression::Binary(Box::new(value))
    }
}

#[derive(Clone, Debug)]
pub struct TernaryData {
    pub on_true: Expression,
    pub condition: Expression,
    pub on_false: Option<Expression>
}

impl TernaryData {
    pub const PRECENDENCE: u16 = 10;
}

impl From<TernaryData> for Expression {
    fn from(value: TernaryData) -> Self {
        Expression::Ternary(Box::new(value.synth()))
    }
}

pub type Ternary = Located<TernaryData>;

impl From<Ternary> for Expression {
    fn from(value: Ternary) -> Self {
        Expression::Ternary(Box::new(value))
    }
}

#[derive(Clone, Debug)]
pub struct CastData {
    pub orig: Expression,
    pub to: GeneralType
}

impl CastData {
    pub const PRECEDENCE: u16 = 95;
}
impl From<CastData> for Expression {
    fn from(value: CastData) -> Self {
        Expression::Cast(Box::new(value.synth()))
    }
}
pub type Cast = Located<CastData>;

impl From<Cast> for Expression {
    fn from(value: Cast) -> Self {
        Expression::Cast(Box::new(value))
    }
}

#[derive(Clone, Debug)]
pub enum Primary {
    Identifier(Ident),
    Number(Number),
    String(BitString),
    NoConnect(NoConnect)
}

impl Locatable for Primary {
    fn location(&self) -> Coordinate {
        match self {
            Primary::Identifier(i) => i.location(),
            Primary::Number(n) => n.location(),
            Primary::String(s) => s.location(),
            Primary::NoConnect(nc) => nc.location()
        }
    }
}

impl<T: Into<Primary>> From<T> for Expression {
    fn from(value: T) -> Self {
        Expression::Primary(value.into())
    }
}

impl From<Rc<str>> for Primary {
    fn from(value: Rc<str>) -> Self {
        Primary::Identifier(value.into())
    }
}

impl From<&Rc<str>> for Primary {
    fn from(value: &Rc<str>) -> Self {
        Primary::Identifier(value.into())
    }
}

impl From<Ident> for Primary {
    fn from(value: Ident) -> Self {
        Primary::Identifier(value)
    }
}
impl From<i128> for Primary {
    fn from(value: i128) -> Self {
        Primary::Number(value.into())
    }
}

impl From<u128> for Primary {
    fn from(value: u128) -> Self {
        Primary::Number(value.into())
    }
}
impl From<usize> for Primary {
    fn from(value: usize) -> Self {
        Primary::Number(value.into())
    }
}

impl From<isize> for Primary {
    fn from(value: isize) -> Self {
        Primary::Number(value.into())
    }
}

impl From<i64> for Primary {
    fn from(value: i64) -> Self {
        Primary::Number(value.into())
    }
}
impl From<i32> for Primary {
    fn from(value: i32) -> Self {
        Primary::Number(value.into())
    }
}
impl From<i16> for Primary {
    fn from(value: i16) -> Self {
        Primary::Number(value.into())
    }
}
impl From<u32> for Primary {
    fn from(value: u32) -> Self {
        Primary::Number(value.into())
    }
}
impl From<u16> for Primary {
    fn from(value: u16) -> Self {
        Primary::Number(value.into())
    }
}

impl From<Number> for Primary {
    fn from(value: Number) -> Self {
        Primary::Number(value)
    }
}
impl From<crate::BitString> for Primary {
    fn from(value: crate::BitString) -> Self {
        Primary::String(value.into())
    }
}

impl From<&crate::BitString> for Primary {
    fn from(value: &crate::BitString) -> Self {
        Primary::String(value.into())
    }
}

impl From<BitString> for Primary {
    fn from(value: BitString) -> Self {
        Primary::String(value)
    }
}
impl From<()> for Primary {
    fn from(value: ()) -> Self {
        Primary::NoConnect(value.into())
    }
}

impl From<NoConnect> for Primary {
    fn from(value: NoConnect) -> Self {
        Primary::NoConnect(value)
    }
}

#[derive(Clone, Debug)]
pub struct EntityStatementData {
    pub name: Ident,
    pub template: Ident,
    pub generics: Vec<GenericParameter>,
    pub connections: Vec<Connection>
}

impl EntityStatementData {
    pub fn new(name: impl Into<Ident>, template: impl Into<Ident>) -> Self {
        Self {
            name: name.into(),
            template: template.into(),
            generics: Vec::new(),
            connections: Vec::new()
        }
    }

    pub fn add_generic(&mut self, v: impl Into<GenericParameter>) {
        self.generics.push(v.into());
    }

    pub fn add_connection(&mut self, c: impl Into<Connection>) {
        self.connections.push(c.into());
    }
}

impl From<EntityStatementData> for ModuleStatement {
    fn from(value: EntityStatementData) -> Self {
        ModuleStatement::EntityStatement(value.synth())
    }
}

pub type EntityStatement = Located<EntityStatementData>;

impl From<EntityStatementData> for EntityStatement {
    fn from(value: EntityStatementData) -> Self {
        value.synth()
    }
}

impl From<EntityStatement> for ModuleStatement {
    fn from(value: EntityStatement) -> Self {
        ModuleStatement::EntityStatement(value)
    }
}

#[derive(Clone, Debug)]
pub struct GenericParameterData {
    pub name: Ident,
    pub value: Expression
}

impl GenericParameterData {
    pub fn new(name: impl Into<Ident>, value: impl Into<Expression>) -> Self {
        Self {
            name: name.into(),
            value: value.into()
        }
    }
}

pub type GenericParameter = Located<GenericParameterData>;

impl From<GenericParameterData> for GenericParameter {
    fn from(value: GenericParameterData) -> Self {
        value.synth()
    }
}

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

#[derive(Clone, Debug)]
pub struct ConnectionData {
    pub ty: ConnectionType,
    pub name: Ident,
    pub connection: Expression
}

impl ConnectionData {
    pub fn new(
        ty: ConnectionType,
        name: impl Into<Ident>,
        connection: impl Into<Expression>
    ) -> Self {
        Self {
            ty,
            name: name.into(),
            connection: connection.into()
        }
    }
}

pub type Connection = Located<ConnectionData>;

impl From<ConnectionData> for Connection {
    fn from(value: ConnectionData) -> Self {
        value.synth()
    }
}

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

impl From<PortDir> for PortDirection {
    fn from(value: PortDir) -> Self {
        value.synth()
    }
}

#[derive(Clone, Debug)]
pub enum SynthType {
    Base(BaseSynthType),
    // Since vectors can only be one dimensional, push them down to the base
    Vector(VectorType<BaseSynthType>),
    Array(Box<ArrayType<SynthType>>)
}

impl Locatable for SynthType {
    fn location(&self) -> Coordinate {
        match self {
            SynthType::Base(b) => b.coordinate.clone(),
            SynthType::Vector(v) => v.coordinate.clone(),
            SynthType::Array(a) => a.coordinate.clone()
        }
    }
}

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum BaseSynthTy {
    Bit
}

impl From<BaseSynthTy> for SynthType {
    fn from(value: BaseSynthTy) -> Self {
        SynthType::Base(value.into())
    }
}

pub type BaseSynthType = Located<BaseSynthTy>;

impl From<BaseSynthTy> for BaseSynthType {
    fn from(value: BaseSynthTy) -> Self {
        value.synth()
    }
}

impl From<BaseSynthType> for SynthType {
    fn from(value: BaseSynthType) -> Self {
        SynthType::Base(value)
    }
}

#[derive(Clone, Debug)]
pub struct VectorTypeData<T> {
    pub base: T,
    pub bounds: Expression
}

impl<T> VectorTypeData<T> {
    pub fn new(base: impl Into<T>, bounds: impl Into<Expression>) -> Self {
        Self {
            base: base.into(),
            bounds: bounds.into()
        }
    }
}

impl From<VectorTypeData<BaseSynthType>> for SynthType {
    fn from(value: VectorTypeData<BaseSynthType>) -> Self {
        SynthType::Vector(value.synth())
    }
}

pub type VectorType<T> = Located<VectorTypeData<T>>;

impl<T> From<VectorTypeData<T>> for VectorType<T> {
    fn from(value: VectorTypeData<T>) -> Self {
        value.synth()
    }
}

impl From<VectorType<BaseSynthType>> for SynthType {
    fn from(value: VectorType<BaseSynthType>) -> Self {
        SynthType::Vector(value)
    }
}

#[derive(Clone, Debug)]
pub struct ArrayTypeData<T> {
    pub base: T,
    pub length: Expression
}

impl<T> ArrayTypeData<T> {
    pub fn new(base: impl Into<T>, length: impl Into<Expression>) -> Self {
        Self {
            base: base.into(),
            length: length.into()
        }
    }
}

impl From<ArrayTypeData<SynthType>> for SynthType {
    fn from(value: ArrayTypeData<SynthType>) -> Self {
        Self::Array(Box::new(value.synth()))
    }
}

pub type ArrayType<T> = Located<ArrayTypeData<T>>;

impl<T> From<ArrayTypeData<T>> for ArrayType<T> {
    fn from(value: ArrayTypeData<T>) -> Self {
        value.synth()
    }
}

impl From<ArrayType<SynthType>> for SynthType {
    fn from(value: ArrayType<SynthType>) -> Self {
        Self::Array(Box::new(value))
    }
}

#[derive(Clone, Debug)]
pub enum GeneralType {
    Base(BaseType),
    Vector(VectorType<BaseType>),
    Array(Box<ArrayType<GeneralType>>)
}

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum BaseTy {
    Number,
    Range,
    Synth(BaseSynthTy)
}

impl From<BaseTy> for GeneralType {
    fn from(value: BaseTy) -> Self {
        Self::Base(value.synth())
    }
}

impl From<BaseSynthTy> for GeneralType {
    fn from(value: BaseSynthTy) -> Self {
        Self::Base(BaseTy::Synth(value).synth())
    }
}

pub type BaseType = Located<BaseTy>;

impl From<BaseTy> for BaseType {
    fn from(value: BaseTy) -> Self {
        value.synth()
    }
}

impl From<BaseType> for GeneralType {
    fn from(value: BaseType) -> Self {
        Self::Base(value)
    }
}

impl From<VectorTypeData<BaseType>> for GeneralType {
    fn from(value: VectorTypeData<BaseType>) -> Self {
        Self::Vector(value.synth())
    }
}

impl From<VectorType<BaseType>> for GeneralType {
    fn from(value: VectorType<BaseType>) -> Self {
        Self::Vector(value)
    }
}

impl From<ArrayTypeData<GeneralType>> for GeneralType {
    fn from(value: ArrayTypeData<GeneralType>) -> Self {
        Self::Array(Box::new(value.synth()))
    }
}

impl From<ArrayType<GeneralType>> for GeneralType {
    fn from(value: ArrayType<GeneralType>) -> Self {
        Self::Array(Box::new(value))
    }
}

#[derive(Clone, Debug)]
pub struct ProcessData {
    pub name: Ident,
    pub sensitivity: Option<Expression>,
    pub body: Vec<AttributedUnconditionalProcessStatement>
}

impl ProcessData {
    pub fn new_combinational(name: impl Into<Ident>) -> ProcessData {
        Self {
            name: name.into(),
            sensitivity: None,
            body: Vec::new()
        }
    }

    pub fn new_sequential(
        name: impl Into<Ident>,
        sensitivity: impl Into<Expression>
    ) -> ProcessData {
        Self {
            name: name.into(),
            sensitivity: Some(sensitivity.into()),
            body: Vec::new()
        }
    }

    pub fn add(&mut self, v: impl Into<AttributedUnconditionalProcessStatement>) {
        self.body.push(v.into());
    }
}

impl From<ProcessData> for ModuleStatement {
    fn from(value: ProcessData) -> Self {
        Self::Process(value.synth())
    }
}

pub type Process = Located<ProcessData>;

impl From<ProcessData> for Process {
    fn from(value: ProcessData) -> Self {
        value.synth()
    }
}

impl From<Process> for ModuleStatement {
    fn from(value: Process) -> Self {
        Self::Process(value)
    }
}

#[derive(Clone, Debug)]
pub enum UnconditionalProcessStatement {
    Routing(RoutingStatement),
    RegisterDeclaration(RegisterDeclaration),
    RegisterInitialization(RegisterInitialization),
    General(ProcessStatement)
}

pub type AttributedUnconditionalProcessStatement = Attributed<UnconditionalProcessStatement>;

impl<T: Into<UnconditionalProcessStatement>> From<T> for Attributed<UnconditionalProcessStatement> {
    fn from(value: T) -> Self {
        Self {
            original: value.into(),
            attrs: Vec::new()
        }
    }
}

impl From<RoutingData> for UnconditionalProcessStatement {
    fn from(value: RoutingData) -> Self {
        Self::Routing(value.synth())
    }
}

impl From<RoutingStatement> for UnconditionalProcessStatement {
    fn from(value: RoutingStatement) -> Self {
        Self::Routing(value)
    }
}

#[derive(Clone, Debug)]
pub struct RegisterDeclarationData {
    pub name: Ident,
    pub ty: SynthType
}

impl RegisterDeclarationData {
    pub fn new(name: impl Into<Ident>, ty: impl Into<SynthType>) -> Self {
        Self {
            name: name.into(),
            ty: ty.into()
        }
    }
}

impl From<RegisterDeclarationData> for UnconditionalProcessStatement {
    fn from(value: RegisterDeclarationData) -> Self {
        Self::RegisterDeclaration(value.synth())
    }
}

pub type RegisterDeclaration = Located<RegisterDeclarationData>;

impl From<RegisterDeclaration> for UnconditionalProcessStatement {
    fn from(value: RegisterDeclaration) -> Self {
        Self::RegisterDeclaration(value)
    }
}

impl From<RegisterDeclarationData> for RegisterDeclaration {
    fn from(value: RegisterDeclarationData) -> Self {
        value.synth()
    }
}

#[derive(Clone, Debug)]
pub struct RegisterInitializationData {
    pub name: Ident,
    pub init: Expression
}

impl RegisterInitializationData {
    pub fn new(name: impl Into<Ident>, init: impl Into<Expression>) -> Self {
        Self {
            name: name.into(),
            init: init.into()
        }
    }
}

impl From<RegisterInitializationData> for UnconditionalProcessStatement {
    fn from(value: RegisterInitializationData) -> Self {
        Self::RegisterInitialization(value.synth())
    }
}

pub type RegisterInitialization = Located<RegisterInitializationData>;

impl From<RegisterInitialization> for UnconditionalProcessStatement {
    fn from(value: RegisterInitialization) -> Self {
        Self::RegisterInitialization(value)
    }
}

impl From<RegisterInitializationData> for RegisterInitialization {
    fn from(value: RegisterInitializationData) -> Self {
        value.synth()
    }
}

#[derive(Clone, Debug)]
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

pub type AttributedProcessStatement = Attributed<ProcessStatement>;

impl<T: Into<ProcessStatement>> From<T> for AttributedProcessStatement {
    fn from(value: T) -> Self {
        AttributedProcessStatement {
            original: value.into(),
            attrs: Vec::new()
        }
    }
}

impl<T: Into<ProcessStatement>> From<T> for UnconditionalProcessStatement {
    fn from(value: T) -> Self {
        Self::General(value.into())
    }
}

impl From<ConstantData> for ProcessStatement {
    fn from(value: ConstantData) -> Self {
        Self::ConstantStatement(value.into())
    }
}

impl From<ConstantStatement> for ProcessStatement {
    fn from(value: ConstantStatement) -> Self {
        Self::ConstantStatement(value)
    }
}

#[derive(Clone, Debug)]
pub struct VariableDeclarationData {
    pub name: Ident,
    pub ty: SynthType
}

impl VariableDeclarationData {
    pub fn new(name: impl Into<Ident>, ty: impl Into<SynthType>) -> Self {
        Self {
            name: name.into(),
            ty: ty.into()
        }
    }
}

impl From<VariableDeclarationData> for ProcessStatement {
    fn from(value: VariableDeclarationData) -> Self {
        Self::VariableDeclaration(value.synth())
    }
}

pub type VariableDeclaration = Located<VariableDeclarationData>;

impl From<VariableDeclaration> for ProcessStatement {
    fn from(value: VariableDeclaration) -> Self {
        Self::VariableDeclaration(value)
    }
}

impl From<VariableDeclarationData> for VariableDeclaration {
    fn from(value: VariableDeclarationData) -> Self {
        value.synth()
    }
}

#[derive(Clone, Debug)]
pub struct VariableInitializationData {
    pub name: Ident,
    pub init: Expression
}

impl VariableInitializationData {
    pub fn new(name: impl Into<Ident>, init: impl Into<Expression>) -> Self {
        Self {
            name: name.into(),
            init: init.into()
        }
    }
}

impl From<VariableInitializationData> for ProcessStatement {
    fn from(value: VariableInitializationData) -> Self {
        Self::VariableInitialization(value.synth())
    }
}

pub type VariableInitialization = Located<VariableInitializationData>;

impl From<VariableInitialization> for ProcessStatement {
    fn from(value: VariableInitialization) -> Self {
        Self::VariableInitialization(value)
    }
}

impl From<VariableInitializationData> for VariableInitialization {
    fn from(value: VariableInitializationData) -> Self {
        value.synth()
    }
}

#[derive(Clone, Debug)]
pub struct RegisterAssignmentData {
    pub left: Expression,
    pub right: Expression
}

impl RegisterAssignmentData {
    pub fn new(left: impl Into<Expression>, right: impl Into<Expression>) -> Self {
        Self {
            left: left.into(),
            right: right.into()
        }
    }
}

impl From<RegisterAssignmentData> for ProcessStatement {
    fn from(value: RegisterAssignmentData) -> Self {
        Self::RegisterAssignment(value.synth())
    }
}

pub type RegisterAssignment = Located<RegisterAssignmentData>;

impl From<RegisterAssignment> for ProcessStatement {
    fn from(value: RegisterAssignment) -> Self {
        Self::RegisterAssignment(value)
    }
}

impl From<RegisterAssignmentData> for RegisterAssignment {
    fn from(value: RegisterAssignmentData) -> Self {
        value.synth()
    }
}

#[derive(Clone, Debug)]
pub struct VariableAssignmentData {
    pub left: Expression,
    pub right: Expression
}

impl VariableAssignmentData {
    pub fn new(left: impl Into<Expression>, right: impl Into<Expression>) -> Self {
        Self {
            left: left.into(),
            right: right.into()
        }
    }
}

impl From<VariableAssignmentData> for ProcessStatement {
    fn from(value: VariableAssignmentData) -> Self {
        Self::VariableAssignment(value.synth())
    }
}

pub type VariableAssignment = Located<VariableAssignmentData>;

impl From<VariableAssignment> for ProcessStatement {
    fn from(value: VariableAssignment) -> Self {
        Self::VariableAssignment(value)
    }
}

impl From<VariableAssignmentData> for VariableAssignment {
    fn from(value: VariableAssignmentData) -> Self {
        value.synth()
    }
}

#[derive(Clone, Debug)]
pub struct IfStatementData {
    pub condition: Expression,
    pub then: Block,
    pub else_ifs: Vec<(Expression, Block)>,
    pub els: Option<Block>
}

impl IfStatementData {
    pub fn new(condition: impl Into<Expression>, then: impl Into<ProcessStatement>) -> Self {
        Self {
            condition: condition.into(),
            then: then.into().into(),
            else_ifs: Vec::new(),
            els: None
        }
    }

    pub fn else_if(&mut self, condition: impl Into<Expression>, then: impl Into<ProcessStatement>) {
        self.else_ifs.push((condition.into(), then.into().into()));
    }

    pub fn els(&mut self, els: impl Into<ProcessStatement>) {
        self.els = Some(els.into().into());
    }
}

impl From<IfStatementData> for ProcessStatement {
    fn from(value: IfStatementData) -> Self {
        Self::IfStatement(value.synth())
    }
}

pub type IfStatement = Located<IfStatementData>;

impl From<IfStatement> for ProcessStatement {
    fn from(value: IfStatement) -> Self {
        Self::IfStatement(value)
    }
}

impl From<IfStatementData> for IfStatement {
    fn from(value: IfStatementData) -> Self {
        value.synth()
    }
}

#[derive(Clone, Debug)]
pub struct MatchStatementData {
    pub condition: Expression,
    pub arms: Vec<MatchArm>
}

impl MatchStatementData {
    pub fn new(condition: impl Into<Expression>) -> Self {
        Self {
            condition: condition.into(),
            arms: Vec::new()
        }
    }

    pub fn add_arm(&mut self, arm: impl Into<MatchArm>) {
        self.arms.push(arm.into());
    }
}

impl From<MatchStatementData> for ProcessStatement {
    fn from(value: MatchStatementData) -> Self {
        Self::MatchStatement(value.synth())
    }
}

pub type MatchStatement = Located<MatchStatementData>;

impl From<MatchStatement> for ProcessStatement {
    fn from(value: MatchStatement) -> Self {
        Self::MatchStatement(value)
    }
}

impl From<MatchStatementData> for MatchStatement {
    fn from(value: MatchStatementData) -> Self {
        value.synth()
    }
}

#[derive(Clone, Debug)]
pub struct MatchArmData {
    pub conditions: Vec<Expression>,
    pub action: Block
}

impl MatchArmData {
    pub fn new(condition: impl Into<Expression>, action: impl Into<ProcessStatement>) -> Self {
        Self {
            conditions: vec![condition.into()],
            action: action.into().into()
        }
    }

    pub fn new_multi(conditions: Vec<Expression>, action: impl Into<ProcessStatement>) -> Self {
        Self {
            conditions,
            action: action.into().into()
        }
    }

    pub fn default(action: impl Into<ProcessStatement>) -> Self {
        Self {
            conditions: Vec::new(),
            action: action.into().into()
        }
    }
}

pub type MatchArm = Located<MatchArmData>;

impl From<MatchArmData> for MatchArm {
    fn from(value: MatchArmData) -> Self {
        value.synth()
    }
}

#[derive(Clone, Debug)]
pub struct ForLoopData {
    pub variable: Ident,
    pub range: Expression,
    pub body: Block
}

impl ForLoopData {
    pub fn new(
        variable: impl Into<Ident>,
        range: impl Into<Expression>,
        body: impl Into<ProcessStatement>
    ) -> Self {
        Self {
            variable: variable.into(),
            range: range.into(),
            body: body.into().into()
        }
    }
}

impl From<ForLoopData> for ProcessStatement {
    fn from(value: ForLoopData) -> Self {
        Self::ForLoop(value.synth())
    }
}
pub type ForLoop = Located<ForLoopData>;

impl From<ForLoop> for ProcessStatement {
    fn from(value: ForLoop) -> Self {
        Self::ForLoop(value)
    }
}

impl From<ForLoopData> for ForLoop {
    fn from(value: ForLoopData) -> Self {
        value.synth()
    }
}

impl From<Vec<ProcessStatement>> for ProcessStatement {
    fn from(value: Vec<ProcessStatement>) -> Self {
        Self::Block(value.into())
    }
}

pub type Block = Located<Vec<AttributedProcessStatement>>;

impl From<AttributedProcessStatement> for Block {
    fn from(value: AttributedProcessStatement) -> Self {
        if let ProcessStatement::Block(block) = value.original {
            block
        } else {
            vec![value].into()
        }
    }
}

impl From<ProcessStatement> for Block {
    fn from(value: ProcessStatement) -> Self {
        if let ProcessStatement::Block(block) = value {
            block
        } else {
            vec![AttributedProcessStatement::from(value)].into()
        }
    }
}

impl<T: Into<AttributedProcessStatement>> From<Vec<T>> for Block {
    fn from(value: Vec<T>) -> Self {
        value
            .into_iter()
            .map(|x| x.into())
            .collect::<Vec<_>>()
            .synth()
            .into()
    }
}

impl From<Block> for ProcessStatement {
    fn from(value: Block) -> Self {
        Self::Block(value)
    }
}

#[derive(Clone, Debug)]
pub struct AttributeData {
    pub name: Ident,
    pub args: Vec<Expression>
}

pub type Attribute = Located<AttributeData>;

impl From<AttributeData> for Attribute {
    fn from(value: AttributeData) -> Self {
        value.synth()
    }
}

#[derive(Clone, Debug)]
pub struct Attributed<T: Clone + Debug> {
    pub original: T,
    pub attrs: Vec<Attribute>
}

impl<T: Clone + Debug> Attributed<T> {
    pub fn add_attr(&mut self, attr: impl Into<Attribute>) {
        self.attrs.push(attr.into());
    }
}

impl<T: Clone + Debug> Deref for Attributed<T> {
    type Target = T;
    fn deref(&self) -> &Self::Target {
        &self.original
    }
}

// Leaf nodes

pub type ModulePath = Located<Rc<str>>;
pub type Ident = Located<Rc<str>>;

impl From<Rc<str>> for Ident {
    fn from(value: Rc<str>) -> Self {
        value.synth()
    }
}

impl From<&Rc<str>> for Ident {
    fn from(value: &Rc<str>) -> Self {
        value.clone().synth()
    }
}

pub type Number = Located<IhdlNumber>;

impl From<i128> for Number {
    fn from(value: IhdlNumber) -> Self {
        (value as IhdlNumber).synth()
    }
}

impl From<u128> for Number {
    fn from(value: u128) -> Self {
        (value as IhdlNumber).synth()
    }
}
impl From<isize> for Number {
    fn from(value: isize) -> Self {
        (value as IhdlNumber).synth()
    }
}

impl From<usize> for Number {
    fn from(value: usize) -> Self {
        (value as IhdlNumber).synth()
    }
}

impl From<i64> for Number {
    fn from(value: i64) -> Self {
        (value as IhdlNumber).synth()
    }
}

impl From<i32> for Number {
    fn from(value: i32) -> Self {
        (value as IhdlNumber).synth()
    }
}

impl From<i16> for Number {
    fn from(value: i16) -> Self {
        (value as IhdlNumber).synth()
    }
}

impl From<u32> for Number {
    fn from(value: u32) -> Self {
        (value as IhdlNumber).synth()
    }
}

impl From<u16> for Number {
    fn from(value: u16) -> Self {
        (value as IhdlNumber).synth()
    }
}

pub type BitString = Located<crate::BitString>;

impl From<crate::BitString> for BitString {
    fn from(value: crate::BitString) -> Self {
        value.synth()
    }
}

impl From<&crate::BitString> for BitString {
    fn from(value: &crate::BitString) -> Self {
        value.clone().synth()
    }
}

pub type NoConnect = Located<()>;

impl From<()> for NoConnect {
    fn from(value: ()) -> Self {
        value.synth()
    }
}
