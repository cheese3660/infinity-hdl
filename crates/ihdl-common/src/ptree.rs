// What is this module?

use crate::{
    BitString,
    IhdlNumber,
    Located,
    ast::{
        ArrayTypeData,
        AttributeData,
        Attributed,
        BaseSynthTy,
        BaseTy,
        BinaryOpData,
        BinaryOperation,
        Block,
        CastData,
        ConnectionData,
        ConnectionType,
        ConstantData,
        EntityStatementData,
        Expression,
        ForLoopData,
        GeneralType,
        GenericParameterData,
        IfStatementData,
        ImportStatementData,
        MatchArmData,
        MatchStatementData,
        ModDecData,
        ModuleStatement,
        PortDir,
        PortStatementData,
        Primary,
        ProcessData,
        ProcessStatement,
        RegisterAssignmentData,
        RegisterDeclarationData,
        RegisterInitializationData,
        RoutingData,
        SignalDeclarationData,
        SignalInitializationData,
        SynthType,
        TernaryData,
        UnaryOpData,
        UnaryOperation,
        UnconditionalProcessStatement,
        VariableAssignmentData,
        VariableDeclarationData,
        VariableInitializationData,
        VectorTypeData,
    },
    structural::StructuralModuleStatement,
};
use ptree::{TreeBuilder, item::StringItem};
use std::rc::Rc;

// It implements 2 traits for the AST -- Tree recreation
pub trait ToPTree {
    fn build_node(&self, builder: &mut TreeBuilder);

    fn to_ptree(&self, root_label: impl Into<String>) -> StringItem {
        let mut builder = TreeBuilder::new(root_label.into());
        self.build_node(&mut builder);
        builder.build()
    }
}

impl<T: ToPTree> ToPTree for Located<T> {
    fn build_node(&self, builder: &mut TreeBuilder) {
        self.value.build_node(builder);
    }
}

impl<T: ToPTree + Clone + std::fmt::Debug> ToPTree for ModDecData<T> {
    fn build_node(&self, builder: &mut TreeBuilder) {
        builder.begin_child("Module".to_string());
        builder.begin_child("Name".to_string());
        self.module_path.build_node(builder);
        builder.end_child();
        builder.begin_child("Statements".to_string());
        for v in &self.statements {
            v.build_node(builder);
        }
        builder.end_child();
        builder.end_child();
    }
}

impl ToPTree for ModuleStatement {
    fn build_node(&self, builder: &mut TreeBuilder) {
        match self {
            Self::Error => {
                builder.add_empty_child("Error".into());
            }
            Self::ImportStatement(i) => i.build_node(builder),
            Self::PortStatement(p) => p.build_node(builder),
            Self::SignalDeclaration(s) => s.build_node(builder),
            Self::SignalInitialization(s) => s.build_node(builder),
            Self::RoutingStatement(r) => r.build_node(builder),
            Self::ConstantStatement(c) => c.build_node(builder),
            Self::EntityStatement(e) => e.build_node(builder),
            Self::Process(p) => p.build_node(builder),
            Self::Noop => {
                builder.add_empty_child("Noop".into());
            }
        }
    }
}

impl ToPTree for StructuralModuleStatement {
    fn build_node(&self, builder: &mut TreeBuilder) {
        match self {
            Self::Error => {
                builder.add_empty_child("Error".into());
            }
            Self::ImportStatement(i) => i.build_node(builder),
            Self::PortStatement(p) => p.build_node(builder),
            Self::SignalDeclaration(s) => s.build_node(builder),
            Self::SignalInitialization(s) => s.build_node(builder),
            Self::RoutingStatement(r) => r.build_node(builder),
            Self::EntityStatement(e) => e.build_node(builder),
            Self::Noop => {
                builder.add_empty_child("Noop".into());
            }
        }
    }
}

impl ToPTree for ImportStatementData {
    fn build_node(&self, builder: &mut TreeBuilder) {
        builder.begin_child("Import".to_string());
        self.import_path.build_node(builder);
        self.name.build_node(builder);
        builder.end_child();
    }
}

impl ToPTree for PortStatementData {
    fn build_node(&self, builder: &mut TreeBuilder) {
        // builder.begin_child(format!("Port({} {})", self.direction, self.name));
        builder.begin_child("Port".to_string());
        self.direction.build_node(builder);
        self.name.build_node(builder);
        self.ty.build_node(builder);
        builder.end_child();
    }
}

impl ToPTree for PortDir {
    fn build_node(&self, builder: &mut TreeBuilder) {
        builder.add_empty_child(format!("{self}"));
    }
}

impl ToPTree for SynthType {
    fn build_node(&self, builder: &mut TreeBuilder) {
        match self {
            Self::Base(base) => base.build_node(builder),
            Self::Vector(v) => v.build_node(builder),
            Self::Array(a) => a.build_node(builder)
        }
    }
}

impl<T: ToPTree> ToPTree for ArrayTypeData<T> {
    fn build_node(&self, builder: &mut TreeBuilder) {
        builder.begin_child("Array".to_string());
        self.base.build_node(builder);
        self.length.build_node(builder);
        builder.end_child();
    }
}

impl ToPTree for BaseSynthTy {
    fn build_node(&self, builder: &mut TreeBuilder) {
        match self {
            Self::Bit => builder.add_empty_child("BitType".to_string())
        };
    }
}

impl<T: ToPTree> ToPTree for VectorTypeData<T> {
    fn build_node(&self, builder: &mut TreeBuilder) {
        builder.begin_child("Vector".to_string());
        self.base.build_node(builder);
        self.bounds.build_node(builder);
        builder.end_child();
    }
}

impl ToPTree for Expression {
    fn build_node(&self, builder: &mut TreeBuilder) {
        match self {
            Self::Primary(p) => p.build_node(builder),
            Self::Unary(u) => u.build_node(builder),
            Self::Binary(b) => b.build_node(builder),
            Self::Ternary(t) => t.build_node(builder),
            Self::Cast(c) => c.build_node(builder)
        }
    }
}

impl ToPTree for Primary {
    fn build_node(&self, builder: &mut TreeBuilder) {
        match self {
            Self::Identifier(i) => i.build_node(builder),
            Self::Number(n) => n.build_node(builder),
            Self::String(s) => s.build_node(builder),
            Self::NoConnect(nc) => {
                builder.add_empty_child("no-connect".to_string());
            }
        }
    }
}

impl ToPTree for IhdlNumber {
    fn build_node(&self, builder: &mut TreeBuilder) {
        builder.add_empty_child(format!("{self}"));
    }
}

impl ToPTree for Rc<str> {
    fn build_node(&self, builder: &mut TreeBuilder) {
        builder.add_empty_child(format!("{self}"));
    }
}

impl ToPTree for BitString {
    fn build_node(&self, builder: &mut TreeBuilder) {
        builder.add_empty_child(format!("{self}"));
    }
}

impl ToPTree for UnaryOpData {
    fn build_node(&self, builder: &mut TreeBuilder) {
        builder.begin_child(match self.op {
            UnaryOperation::Not => "Not".to_string(),
            UnaryOperation::Buffer => "Buffer".to_string()
        });
        self.expr.build_node(builder);
        builder.end_child();
    }
}

impl ToPTree for BinaryOpData {
    fn build_node(&self, builder: &mut TreeBuilder) {
        builder.begin_child(match self.op {
            BinaryOperation::Index => "Index".to_string(),
            BinaryOperation::Concatenate => "Concatenate".to_string(),
            BinaryOperation::Alias => "Alias".to_string(),
            BinaryOperation::And => "And".to_string(),
            BinaryOperation::Or => "Or".to_string(),
            BinaryOperation::Xor => "Xor".to_string(),
            BinaryOperation::Equate => "Equate".to_string(),
            BinaryOperation::NotEquate => "NotEquate".to_string(),
            BinaryOperation::Range => "Range".to_string(),
            BinaryOperation::Add => "Add".to_string(),
            BinaryOperation::Subtract => "Subtract".to_string(),
            BinaryOperation::Multiply => "Multiply".to_string(),
            BinaryOperation::Divide => "Divide".to_string(),
            BinaryOperation::Modulo => "Modulo".to_string()
        });
        self.left.build_node(builder);
        self.right.build_node(builder);
        builder.end_child();
    }
}

impl ToPTree for TernaryData {
    fn build_node(&self, builder: &mut TreeBuilder) {
        builder.begin_child("Select".to_string());
        self.on_true.build_node(builder);
        builder.begin_child("If".to_string());
        self.condition.build_node(builder);
        builder.end_child();
        if let Some(x) = &self.on_false {
            builder.begin_child("Else".to_string());
            x.build_node(builder);
            builder.end_child();
        }
        builder.end_child();
    }
}

impl ToPTree for CastData {
    fn build_node(&self, builder: &mut TreeBuilder) {
        builder.begin_child("Cast".to_string());
        self.orig.build_node(builder);
        self.to.build_node(builder);
        builder.end_child();
    }
}

impl ToPTree for GeneralType {
    fn build_node(&self, builder: &mut TreeBuilder) {
        match self {
            Self::Base(b) => b.build_node(builder),
            Self::Vector(v) => v.build_node(builder),
            Self::Array(a) => a.build_node(builder)
        }
    }
}

impl ToPTree for BaseTy {
    fn build_node(&self, builder: &mut TreeBuilder) {
        match self {
            Self::Number => {
                builder.add_empty_child("NumberType".to_string());
            }
            Self::Range => {
                builder.add_empty_child("RangeType".to_string());
            }
            Self::Synth(s) => s.build_node(builder)
        }
    }
}

impl ToPTree for SignalDeclarationData {
    fn build_node(&self, builder: &mut TreeBuilder) {
        builder.begin_child("Signal".to_string());
        self.name.build_node(builder);
        self.ty.build_node(builder);
        builder.end_child();
    }
}

impl ToPTree for SignalInitializationData {
    fn build_node(&self, builder: &mut TreeBuilder) {
        builder.begin_child("SignalInitialization".to_string());
        self.name.build_node(builder);
        self.init.build_node(builder);
        builder.end_child();
    }
}

impl ToPTree for RoutingData {
    fn build_node(&self, builder: &mut TreeBuilder) {
        builder.begin_child("Routing".to_string());
        self.left.build_node(builder);
        self.right.build_node(builder);
    }
}

impl ToPTree for ConstantData {
    fn build_node(&self, builder: &mut TreeBuilder) {
        builder.begin_child("Constant".to_string());
        self.name.build_node(builder);
        self.value.build_node(builder);
        builder.end_child();
    }
}

impl ToPTree for EntityStatementData {
    fn build_node(&self, builder: &mut TreeBuilder) {
        builder.begin_child("EntityStatement".to_string());
        self.name.build_node(builder);
        self.template.build_node(builder);
        if !self.generics.is_empty() {
            builder.begin_child("Generics".to_string());
            for generic in &self.generics {
                generic.build_node(builder);
            }
            builder.end_child();
        }
        if !self.connections.is_empty() {
            builder.begin_child("Connections".to_string());
            for connection in &self.connections {
                connection.build_node(builder);
            }
            builder.end_child();
        }
        builder.end_child();
    }
}

impl ToPTree for GenericParameterData {
    fn build_node(&self, builder: &mut TreeBuilder) {
        builder.begin_child("GenericParameter".to_string());
        self.name.build_node(builder);
        self.value.build_node(builder);
        builder.end_child();
    }
}

impl ToPTree for ConnectionData {
    fn build_node(&self, builder: &mut TreeBuilder) {
        builder.begin_child("Connection".to_string());
        self.ty.build_node(builder);
        self.name.build_node(builder);
        self.connection.build_node(builder);
        builder.end_child();
    }
}

impl ToPTree for ConnectionType {
    fn build_node(&self, builder: &mut TreeBuilder) {
        builder.add_empty_child(format!("{self}"));
    }
}

impl ToPTree for ProcessData {
    fn build_node(&self, builder: &mut TreeBuilder) {
        builder.begin_child("Process".to_string());
        self.name.build_node(builder);
        if let Some(sens) = &self.sensitivity {
            builder.begin_child("Sensitivity".to_string());
            sens.build_node(builder);
            builder.end_child();
        }
        if !self.body.is_empty() {
            builder.begin_child("Body".to_string());
            for stmt in &self.body {
                stmt.build_node(builder);
            }
            builder.end_child();
        }
        builder.end_child();
    }
}

impl ToPTree for UnconditionalProcessStatement {
    fn build_node(&self, builder: &mut TreeBuilder) {
        match self {
            Self::Routing(r) => r.build_node(builder),
            Self::RegisterDeclaration(r) => r.build_node(builder),
            Self::RegisterInitialization(r) => r.build_node(builder),
            Self::General(g) => g.build_node(builder)
        }
    }
}

impl ToPTree for RegisterDeclarationData {
    fn build_node(&self, builder: &mut TreeBuilder) {
        builder.begin_child("RegisterDeclaration".to_string());
        self.name.build_node(builder);
        self.ty.build_node(builder);
        builder.end_child();
    }
}

impl ToPTree for RegisterInitializationData {
    fn build_node(&self, builder: &mut TreeBuilder) {
        builder.begin_child("RegisterInitialization".to_string());
        self.name.build_node(builder);
        self.init.build_node(builder);
        builder.end_child();
    }
}

impl ToPTree for ProcessStatement {
    fn build_node(&self, builder: &mut TreeBuilder) {
        match self {
            Self::Error => {
                builder.add_empty_child("Error".to_string());
            }
            Self::VariableDeclaration(v) => v.build_node(builder),
            Self::VariableInitialization(v) => v.build_node(builder),
            Self::ConstantStatement(c) => c.build_node(builder),
            Self::VariableAssignment(v) => v.build_node(builder),
            Self::RegisterAssignment(r) => r.build_node(builder),
            Self::IfStatement(i) => i.build_node(builder),
            Self::MatchStatement(m) => m.build_node(builder),
            Self::ForLoop(f) => f.build_node(builder),
            Self::Block(b) => {
                builder.begin_child("Block".to_string());
                b.build_node(builder);
                builder.end_child();
            }
            Self::Empty => {
                builder.add_empty_child("Noop".to_string());
            }
        }
    }
}

impl ToPTree for VariableDeclarationData {
    fn build_node(&self, builder: &mut TreeBuilder) {
        builder.begin_child("VariableDeclaration".to_string());
        self.name.build_node(builder);
        self.ty.build_node(builder);
        builder.end_child();
    }
}

impl ToPTree for VariableInitializationData {
    fn build_node(&self, builder: &mut TreeBuilder) {
        builder.begin_child("VariableInitialization".to_string());
        self.name.build_node(builder);
        self.init.build_node(builder);
        builder.end_child();
    }
}

impl ToPTree for VariableAssignmentData {
    fn build_node(&self, builder: &mut TreeBuilder) {
        builder.begin_child("VariableAssignment".to_string());
        self.left.build_node(builder);
        self.right.build_node(builder);
        builder.end_child();
    }
}

impl ToPTree for RegisterAssignmentData {
    fn build_node(&self, builder: &mut TreeBuilder) {
        builder.begin_child("RegisterAssignment".to_string());
        self.left.build_node(builder);
        self.right.build_node(builder);
        builder.end_child();
    }
}

impl ToPTree for IfStatementData {
    fn build_node(&self, builder: &mut TreeBuilder) {
        builder.begin_child("If".to_string());
        self.condition.build_node(builder);
        builder.begin_child("Then".to_string());
        self.then.build_node(builder);
        builder.end_child();
        for (cond, body) in &self.else_ifs {
            builder.begin_child("ElseIf".to_string());
            cond.build_node(builder);
            builder.begin_child("Then".to_string());
            body.build_node(builder);
            builder.end_child();
            builder.end_child();
        }

        if let Some(e) = &self.els {
            builder.begin_child("Else".to_string());
            e.build_node(builder);
            builder.end_child();
        }
        builder.end_child();
    }
}

impl ToPTree for Block {
    fn build_node(&self, builder: &mut TreeBuilder) {
        for stmt in self.iter() {
            stmt.build_node(builder);
        }
    }
}

impl ToPTree for MatchStatementData {
    fn build_node(&self, builder: &mut TreeBuilder) {
        builder.begin_child("Match".to_string());
        self.condition.build_node(builder);
        builder.begin_child("Arms".to_string());
        for arm in &self.arms {
            arm.build_node(builder);
        }
        builder.end_child();
        builder.end_child();
    }
}
impl ToPTree for MatchArmData {
    fn build_node(&self, builder: &mut TreeBuilder) {
        if !self.conditions.is_empty() {
            builder.begin_child("Case".to_string());
            builder.begin_child("Conditions".to_string());
            for child in &self.conditions {
                child.build_node(builder);
            }
            builder.end_child();
        } else {
            builder.begin_child("Default".to_string());
        }
        self.action.build_node(builder);
        builder.end_child();
    }
}

impl ToPTree for ForLoopData {
    fn build_node(&self, builder: &mut TreeBuilder) {
        builder.begin_child("ForLoop".to_string());
        self.variable.build_node(builder);
        self.range.build_node(builder);
        builder.begin_child("Body".to_string());
        self.body.build_node(builder);
        builder.end_child();
        builder.end_child();
    }
}

impl<T: ToPTree + Clone + std::fmt::Debug> ToPTree for Attributed<T> {
    fn build_node(&self, builder: &mut TreeBuilder) {
        if !self.attrs.is_empty() {
            builder.begin_child("Attributed".to_string());
            builder.begin_child("Attributes".to_string());
            for attr in &self.attrs {
                attr.build_node(builder);
            }
            builder.end_child();
        }
        self.original.build_node(builder);
        if !self.attrs.is_empty() {
            builder.end_child();
        }
    }
}

impl ToPTree for AttributeData {
    fn build_node(&self, builder: &mut TreeBuilder) {
        builder.begin_child("Attribute".to_string());
        self.name.build_node(builder);
        for arg in &self.args {
            arg.build_node(builder);
        }
    }
}
