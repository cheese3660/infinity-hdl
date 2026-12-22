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
        for v in self.statements.iter() {
            v.build_node(builder);
        }
        builder.end_child();
        builder.end_child();
    }
}

impl ToPTree for ModuleStatement {
    fn build_node(&self, builder: &mut TreeBuilder) {
        match self {
            ModuleStatement::Error => {
                builder.add_empty_child("Error".into());
            }
            ModuleStatement::ImportStatement(i) => i.build_node(builder),
            ModuleStatement::PortStatement(p) => p.build_node(builder),
            ModuleStatement::SignalDeclaration(s) => s.build_node(builder),
            ModuleStatement::SignalInitialization(s) => s.build_node(builder),
            ModuleStatement::RoutingStatement(r) => r.build_node(builder),
            ModuleStatement::ConstantStatement(c) => c.build_node(builder),
            ModuleStatement::EntityStatement(e) => e.build_node(builder),
            ModuleStatement::Process(p) => p.build_node(builder),
            ModuleStatement::Noop => {
                builder.add_empty_child("Noop".into());
            }
        }
    }
}

impl ToPTree for StructuralModuleStatement {
    fn build_node(&self, builder: &mut TreeBuilder) {
        match self {
            StructuralModuleStatement::Error => {
                builder.add_empty_child("Error".into());
            }
            StructuralModuleStatement::ImportStatement(i) => i.build_node(builder),
            StructuralModuleStatement::PortStatement(p) => p.build_node(builder),
            StructuralModuleStatement::SignalDeclaration(s) => s.build_node(builder),
            StructuralModuleStatement::SignalInitialization(s) => s.build_node(builder),
            StructuralModuleStatement::RoutingStatement(r) => r.build_node(builder),
            StructuralModuleStatement::EntityStatement(e) => e.build_node(builder),
            StructuralModuleStatement::Noop => {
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
            SynthType::Base(base) => base.build_node(builder),
            SynthType::Vector(v) => v.build_node(builder),
            SynthType::Array(a) => a.build_node(builder)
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
            BaseSynthTy::Bit => builder.add_empty_child("BitType".to_string())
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
            Expression::Primary(p) => p.build_node(builder),
            Expression::Unary(u) => u.build_node(builder),
            Expression::Binary(b) => b.build_node(builder),
            Expression::Ternary(t) => t.build_node(builder),
            Expression::Cast(c) => c.build_node(builder)
        }
    }
}

impl ToPTree for Primary {
    fn build_node(&self, builder: &mut TreeBuilder) {
        match self {
            Primary::Identifier(i) => i.build_node(builder),
            Primary::Number(n) => n.build_node(builder),
            Primary::String(s) => s.build_node(builder),
            Primary::NoConnect(nc) => {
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
        builder.add_empty_child(format!("{}", self));
    }
}

impl ToPTree for BitString {
    fn build_node(&self, builder: &mut TreeBuilder) {
        builder.add_empty_child(format!("{}", self));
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
            GeneralType::Base(b) => b.build_node(builder),
            GeneralType::Vector(v) => v.build_node(builder),
            GeneralType::Array(a) => a.build_node(builder)
        }
    }
}

impl ToPTree for BaseTy {
    fn build_node(&self, builder: &mut TreeBuilder) {
        match self {
            BaseTy::Number => {
                builder.add_empty_child("NumberType".to_string());
            }
            BaseTy::Range => {
                builder.add_empty_child("RangeType".to_string());
            }
            BaseTy::Synth(s) => s.build_node(builder)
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
        if self.generics.len() > 0 {
            builder.begin_child("Generics".to_string());
            for generic in self.generics.iter() {
                generic.build_node(builder);
            }
            builder.end_child();
        }
        if self.connections.len() > 0 {
            builder.begin_child("Connections".to_string());
            for connection in self.connections.iter() {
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
        if self.body.len() > 0 {
            builder.begin_child("Body".to_string());
            for stmt in self.body.iter() {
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
            UnconditionalProcessStatement::Routing(r) => r.build_node(builder),
            UnconditionalProcessStatement::RegisterDeclaration(r) => r.build_node(builder),
            UnconditionalProcessStatement::RegisterInitialization(r) => r.build_node(builder),
            UnconditionalProcessStatement::General(g) => g.build_node(builder)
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
            ProcessStatement::Error => {
                builder.add_empty_child("Error".to_string());
            }
            ProcessStatement::VariableDeclaration(v) => v.build_node(builder),
            ProcessStatement::VariableInitialization(v) => v.build_node(builder),
            ProcessStatement::ConstantStatement(c) => c.build_node(builder),
            ProcessStatement::VariableAssignment(v) => v.build_node(builder),
            ProcessStatement::RegisterAssignment(r) => r.build_node(builder),
            ProcessStatement::IfStatement(i) => i.build_node(builder),
            ProcessStatement::MatchStatement(m) => m.build_node(builder),
            ProcessStatement::ForLoop(f) => f.build_node(builder),
            ProcessStatement::Block(b) => {
                builder.begin_child("Block".to_string());
                b.build_node(builder);
                builder.end_child();
            }
            ProcessStatement::Empty => {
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
        for (cond, body) in self.else_ifs.iter() {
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
        for arm in self.arms.iter() {
            arm.build_node(builder);
        }
        builder.end_child();
        builder.end_child();
    }
}
impl ToPTree for MatchArmData {
    fn build_node(&self, builder: &mut TreeBuilder) {
        if self.conditions.len() > 0 {
            builder.begin_child("Case".to_string());
            builder.begin_child("Conditions".to_string());
            for child in self.conditions.iter() {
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
        if self.attrs.len() > 0 {
            builder.begin_child("Attributed".to_string());
            builder.begin_child("Attributes".to_string());
            for attr in self.attrs.iter() {
                attr.build_node(builder);
            }
            builder.end_child();
        }
        self.original.build_node(builder);
        if self.attrs.len() > 0 {
            builder.end_child();
        }
    }
}

impl ToPTree for AttributeData {
    fn build_node(&self, builder: &mut TreeBuilder) {
        builder.begin_child("Attribute".to_string());
        self.name.build_node(builder);
        for arg in self.args.iter() {
            arg.build_node(builder);
        }
    }
}
