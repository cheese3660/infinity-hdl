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
use pretty::{Arena, DocAllocator, DocBuilder, docs};
use std::rc::Rc;

pub type Doc<'a> = DocBuilder<'a, Arena<'a>, ()>;

pub trait PrettyPrint {
    fn to_doc<'a>(&self, alloc: &'a Arena<'a>) -> Doc<'a>;

    fn render(&self) -> String {
        let arena = Arena::new();
        let doc = self.to_doc(&arena);
        let mut out = String::new();
        doc.1.render_fmt(80, &mut out).expect("formatting failed");
        out
    }
}

impl<T: PrettyPrint> PrettyPrint for Located<T> {
    fn to_doc<'a>(&self, alloc: &'a Arena<'a>) -> Doc<'a> {
        self.value.to_doc(alloc)
    }
}

impl<T: PrettyPrint + Clone + std::fmt::Debug> PrettyPrint for ModDecData<T> {
    fn to_doc<'a>(&self, alloc: &'a Arena<'a>) -> Doc<'a> {
        let header = docs![alloc, "module ", self.module_path.to_doc(alloc), ";"];

        let stmts = alloc.intersperse(
            self.statements.iter().map(|s| s.to_doc(alloc)),
            alloc.hardline()
        );

        if self.statements.is_empty() {
            header
        } else {
            docs![alloc, header, alloc.hardline(), stmts]
        }
    }
}

impl PrettyPrint for Rc<str> {
    fn to_doc<'a>(&self, alloc: &'a Arena<'a>) -> Doc<'a> {
        alloc.text(self.to_string())
    }
}

impl PrettyPrint for ModuleStatement {
    fn to_doc<'a>(&self, alloc: &'a Arena<'a>) -> Doc<'a> {
        match self {
            ModuleStatement::Error => alloc.text("/* error */"),
            ModuleStatement::Noop => alloc.text(";"),
            ModuleStatement::ImportStatement(i) => i.to_doc(alloc),
            ModuleStatement::PortStatement(p) => p.to_doc(alloc),
            ModuleStatement::SignalDeclaration(s) => s.to_doc(alloc),
            ModuleStatement::SignalInitialization(s) => s.to_doc(alloc),
            ModuleStatement::RoutingStatement(r) => r.to_doc(alloc),
            ModuleStatement::ConstantStatement(c) => c.to_doc(alloc),
            ModuleStatement::EntityStatement(e) => e.to_doc(alloc),
            ModuleStatement::Process(p) => p.to_doc(alloc)
        }
    }
}
impl PrettyPrint for StructuralModuleStatement {
    fn to_doc<'a>(&self, alloc: &'a Arena<'a>) -> Doc<'a> {
        match self {
            StructuralModuleStatement::Error => alloc.text("/* error */"),
            StructuralModuleStatement::Noop => alloc.text(";"),
            StructuralModuleStatement::ImportStatement(i) => i.to_doc(alloc),
            StructuralModuleStatement::PortStatement(p) => p.to_doc(alloc),
            StructuralModuleStatement::SignalDeclaration(s) => s.to_doc(alloc),
            StructuralModuleStatement::SignalInitialization(s) => s.to_doc(alloc),
            StructuralModuleStatement::RoutingStatement(r) => r.to_doc(alloc),
            StructuralModuleStatement::EntityStatement(e) => e.to_doc(alloc)
        }
    }
}

impl PrettyPrint for ImportStatementData {
    fn to_doc<'a>(&self, alloc: &'a Arena<'a>) -> Doc<'a> {
        docs![
            alloc,
            "import",
            alloc.space(),
            self.import_path.to_doc(alloc),
            alloc.space(),
            "as",
            alloc.space(),
            self.name.to_doc(alloc),
            ";"
        ]
    }
}

impl PrettyPrint for PortStatementData {
    fn to_doc<'a>(&self, alloc: &'a Arena<'a>) -> Doc<'a> {
        docs![
            alloc,
            "port",
            alloc.space(),
            self.direction.to_doc(alloc),
            alloc.space(),
            self.name.to_doc(alloc),
            alloc.space(),
            ":",
            alloc.space(),
            self.ty.to_doc(alloc),
            ";"
        ]
    }
}

impl PrettyPrint for PortDir {
    fn to_doc<'a>(&self, alloc: &'a Arena<'a>) -> Doc<'a> {
        alloc.text(format!("{self}"))
    }
}

impl PrettyPrint for SynthType {
    fn to_doc<'a>(&self, alloc: &'a Arena<'a>) -> Doc<'a> {
        match self {
            SynthType::Base(b) => b.to_doc(alloc),
            SynthType::Vector(v) => v.to_doc(alloc),
            SynthType::Array(a) => a.to_doc(alloc)
        }
    }
}

impl<T: PrettyPrint> PrettyPrint for ArrayTypeData<T> {
    fn to_doc<'a>(&self, alloc: &'a Arena<'a>) -> Doc<'a> {
        docs![
            alloc,
            "[",
            docs![
                alloc,
                alloc.line_(),
                self.length.to_doc(alloc),
                ";",
                alloc.line(),
                self.length.to_doc(alloc),
                alloc.line_()
            ]
            .nest(4),
            "]"
        ]
        .group()
    }
}

impl PrettyPrint for BaseSynthTy {
    fn to_doc<'a>(&self, alloc: &'a Arena<'a>) -> Doc<'a> {
        match self {
            BaseSynthTy::Bit => alloc.text("bit")
        }
    }
}

impl<T: PrettyPrint> PrettyPrint for VectorTypeData<T> {
    fn to_doc<'a>(&self, alloc: &'a Arena<'a>) -> Doc<'a> {
        docs![
            alloc,
            self.base.to_doc(alloc),
            "[",
            self.bounds.to_doc(alloc),
            "]",
        ]
    }
}

impl PrettyPrint for Expression {
    fn to_doc<'a>(&self, alloc: &'a Arena<'a>) -> Doc<'a> {
        match self {
            Expression::Primary(p) => p.to_doc(alloc),
            Expression::Unary(u) => u.to_doc(alloc),
            Expression::Binary(b) => b.to_doc(alloc),
            Expression::Ternary(t) => t.to_doc(alloc),
            Expression::Cast(c) => c.to_doc(alloc)
        }
    }
}

impl Expression {
    pub fn to_doc_with_prec<'a>(&self, alloc: &'a Arena<'a>, parent_prec: u16) -> Doc<'a> {
        let my_prec = self.precedence();
        let doc = self.to_doc(alloc);
        if my_prec < parent_prec {
            docs![alloc, "(", doc, ")"]
        } else {
            doc
        }
    }
}

impl PrettyPrint for Primary {
    fn to_doc<'a>(&self, alloc: &'a Arena<'a>) -> Doc<'a> {
        match self {
            Primary::Identifier(i) => i.to_doc(alloc),
            Primary::Number(n) => n.to_doc(alloc),
            Primary::String(s) => s.to_doc(alloc),
            Primary::NoConnect(nc) => docs![alloc, "*"]
        }
    }
}

impl PrettyPrint for IhdlNumber {
    fn to_doc<'a>(&self, alloc: &'a Arena<'a>) -> Doc<'a> {
        alloc.text(format!("{self}"))
    }
}

impl PrettyPrint for BitString {
    fn to_doc<'a>(&self, alloc: &'a Arena<'a>) -> Doc<'a> {
        alloc.text(format!("{self}"))
    }
}

impl PrettyPrint for UnaryOpData {
    fn to_doc<'a>(&self, alloc: &'a Arena<'a>) -> Doc<'a> {
        let op = match self.op {
            UnaryOperation::Not => "not ",
            UnaryOperation::Buffer => "buffer "
        };
        docs![
            alloc,
            op,
            self.expr
                .to_doc_with_prec(alloc, self.op.precedence())
                .align()
        ]
        .group()
    }
}

impl PrettyPrint for BinaryOpData {
    fn to_doc<'a>(&self, alloc: &'a Arena<'a>) -> Doc<'a> {
        let prec = self.op.precedence();
        if self.op == BinaryOperation::Index {
            // We have to do this one a bit weirdly
            docs![
                alloc,
                self.left.to_doc_with_prec(alloc, prec),
                "[",
                self.right.to_doc(alloc),
                "]"
            ]
        } else if self.op == BinaryOperation::Range {
            docs![
                alloc,
                self.left.to_doc_with_prec(alloc, prec),
                ":",
                self.right.to_doc_with_prec(alloc, prec + 1)
            ]
        } else {
            let o = match self.op {
                BinaryOperation::Concatenate => "..",
                BinaryOperation::Alias => "||",
                BinaryOperation::And => "and",
                BinaryOperation::Or => "or",
                BinaryOperation::Xor => "xor",
                BinaryOperation::Equate => "==",
                BinaryOperation::NotEquate => "!=",
                BinaryOperation::Add => "+",
                BinaryOperation::Subtract => "-",
                BinaryOperation::Multiply => "*",
                BinaryOperation::Divide => "/",
                BinaryOperation::Modulo => "%",
                BinaryOperation::Range | BinaryOperation::Index => unreachable!()
            };
            docs![
                alloc,
                self.left.to_doc_with_prec(alloc, prec),
                alloc.line(),
                o,
                " ",
                self.right.to_doc_with_prec(alloc, prec + 1),
            ]
            .group()
            .align()
        }
    }
}

impl PrettyPrint for TernaryData {
    fn to_doc<'a>(&self, alloc: &'a Arena<'a>) -> Doc<'a> {
        let my_prec = TernaryData::PRECENDENCE;

        let base = docs![
            alloc,
            self.on_true.to_doc_with_prec(alloc, my_prec + 1),
            alloc.line(),
            "if ",
            self.condition.to_doc_with_prec(alloc, my_prec + 1),
        ];

        match &self.on_false {
            Some(false_expr) => docs![
                alloc,
                base,
                alloc.line(),
                "else ",
                false_expr.to_doc_with_prec(alloc, my_prec),
            ]
            .group()
            .align(),
            None => base.group().align()
        }
    }
}

impl PrettyPrint for CastData {
    fn to_doc<'a>(&self, alloc: &'a Arena<'a>) -> Doc<'a> {
        docs![
            alloc,
            self.orig.to_doc_with_prec(alloc, CastData::PRECEDENCE),
            alloc.line(),
            "as ",
            self.to.to_doc(alloc)
        ]
        .group()
        .align()
    }
}

impl PrettyPrint for GeneralType {
    fn to_doc<'a>(&self, alloc: &'a Arena<'a>) -> Doc<'a> {
        match self {
            GeneralType::Base(b) => b.to_doc(alloc),
            GeneralType::Vector(v) => v.to_doc(alloc),
            GeneralType::Array(a) => a.to_doc(alloc)
        }
    }
}

impl PrettyPrint for BaseTy {
    fn to_doc<'a>(&self, alloc: &'a Arena<'a>) -> Doc<'a> {
        match self {
            BaseTy::Number => docs![alloc, "number"],
            BaseTy::Range => docs![alloc, "range"],
            BaseTy::Synth(s) => s.to_doc(alloc)
        }
    }
}

impl PrettyPrint for SignalDeclarationData {
    fn to_doc<'a>(&self, alloc: &'a Arena<'a>) -> Doc<'a> {
        docs![
            alloc,
            "signal",
            alloc.space(),
            self.name.to_doc(alloc),
            ":",
            alloc.space(),
            self.ty.to_doc(alloc),
            ";"
        ]
    }
}

impl PrettyPrint for SignalInitializationData {
    fn to_doc<'a>(&self, alloc: &'a Arena<'a>) -> Doc<'a> {
        docs![
            alloc,
            "signal",
            alloc.space(),
            self.name.to_doc(alloc),
            " :=",
            docs![alloc, alloc.line(), self.init.to_doc(alloc)].nest(4),
            ";"
        ]
        .group()
    }
}

impl PrettyPrint for RoutingData {
    fn to_doc<'a>(&self, alloc: &'a Arena<'a>) -> Doc<'a> {
        docs![
            alloc,
            self.left.to_doc(alloc),
            " :=",
            docs![alloc, alloc.line(), self.right.to_doc(alloc)].nest(4),
            ";"
        ]
        .group()
    }
}

impl PrettyPrint for ConstantData {
    fn to_doc<'a>(&self, alloc: &'a Arena<'a>) -> Doc<'a> {
        docs![
            alloc,
            "const",
            alloc.space(),
            self.name.to_doc(alloc),
            " =",
            docs![alloc, alloc.line(), self.value.to_doc(alloc)].nest(4),
            ";"
        ]
        .group()
    }
}

impl PrettyPrint for EntityStatementData {
    fn to_doc<'a>(&self, alloc: &'a Arena<'a>) -> Doc<'a> {
        let header = docs![
            alloc,
            self.name.to_doc(alloc),
            ": ",
            self.template.to_doc(alloc)
        ];
        let with_generic = if self.generics.len() > 0 {
            let generics = alloc.intersperse(
                self.generics.iter().map(|x| x.to_doc(alloc)),
                docs![alloc, ",", alloc.line()]
            );
            docs![
                alloc,
                header,
                "<",
                docs![alloc, alloc.line_(), generics, alloc.line_()].nest(4),
                ">"
            ]
            .group()
        } else {
            header
        };

        let connections = alloc.intersperse(
            self.connections.iter().map(|x| x.to_doc(alloc)),
            docs![alloc, ",", alloc.line()]
        );

        docs![
            alloc,
            with_generic,
            "(",
            docs![alloc, alloc.line_(), connections, alloc.line_()].nest(4),
            ");"
        ]
        .group()
    }
}

impl PrettyPrint for GenericParameterData {
    fn to_doc<'a>(&self, alloc: &'a Arena<'a>) -> Doc<'a> {
        docs![
            alloc,
            self.name.to_doc(alloc),
            " := ",
            self.value.to_doc(alloc).align()
        ]
        .group()
    }
}

impl PrettyPrint for ConnectionData {
    fn to_doc<'a>(&self, alloc: &'a Arena<'a>) -> Doc<'a> {
        docs![
            alloc,
            self.name.to_doc(alloc),
            match self.ty {
                ConnectionType::SingleNet => " := ",
                ConnectionType::MultiNet => " => "
            },
            self.connection.to_doc(alloc).align()
        ]
        .group()
    }
}

impl PrettyPrint for ProcessData {
    fn to_doc<'a>(&self, alloc: &'a Arena<'a>) -> Doc<'a> {
        let header = docs![alloc, self.name.to_doc(alloc), ": process"];
        let header = if let Some(sensitivity) = &self.sensitivity {
            docs![
                alloc,
                header,
                "(",
                docs![
                    alloc,
                    alloc.line_(),
                    sensitivity.to_doc(alloc),
                    alloc.line_()
                ]
                .nest(4),
                ")"
            ]
            .group()
        } else {
            docs![alloc, header, "(", ")"]
        };
        let body = alloc.intersperse(self.body.iter().map(|x| x.to_doc(alloc)), alloc.hardline());

        if self.body.is_empty() {
            docs![alloc, header, alloc.hardline(), "{", alloc.hardline(), "}"]
        } else {
            docs![
                alloc,
                header,
                alloc.hardline(),
                "{",
                docs![alloc, alloc.hardline(), body].nest(4),
                alloc.hardline(),
                "}",
            ]
        }
    }
}

impl PrettyPrint for UnconditionalProcessStatement {
    fn to_doc<'a>(&self, alloc: &'a Arena<'a>) -> Doc<'a> {
        match self {
            UnconditionalProcessStatement::Routing(r) => r.to_doc(alloc),
            UnconditionalProcessStatement::RegisterDeclaration(r) => r.to_doc(alloc),
            UnconditionalProcessStatement::RegisterInitialization(r) => r.to_doc(alloc),
            UnconditionalProcessStatement::General(g) => g.to_doc(alloc)
        }
    }
}

impl PrettyPrint for RegisterDeclarationData {
    fn to_doc<'a>(&self, alloc: &'a Arena<'a>) -> Doc<'a> {
        docs![
            alloc,
            "reg",
            alloc.space(),
            self.name.to_doc(alloc),
            ":",
            alloc.space(),
            self.ty.to_doc(alloc),
            ";"
        ]
    }
}

impl PrettyPrint for RegisterInitializationData {
    fn to_doc<'a>(&self, alloc: &'a Arena<'a>) -> Doc<'a> {
        docs![
            alloc,
            "reg",
            alloc.space(),
            self.name.to_doc(alloc),
            " <-",
            docs![alloc, alloc.line(), self.init.to_doc(alloc)].nest(4),
            ";"
        ]
        .group()
    }
}

impl PrettyPrint for ProcessStatement {
    fn to_doc<'a>(&self, alloc: &'a Arena<'a>) -> Doc<'a> {
        match self {
            ProcessStatement::Error => alloc.text("/* error */"),
            ProcessStatement::Empty => alloc.text(";"),
            ProcessStatement::VariableDeclaration(v) => v.to_doc(alloc),
            ProcessStatement::VariableInitialization(v) => v.to_doc(alloc),
            ProcessStatement::ConstantStatement(c) => c.to_doc(alloc),
            ProcessStatement::VariableAssignment(v) => v.to_doc(alloc),
            ProcessStatement::RegisterAssignment(r) => r.to_doc(alloc),
            ProcessStatement::IfStatement(i) => i.to_doc(alloc),
            ProcessStatement::MatchStatement(m) => m.to_doc(alloc),
            ProcessStatement::ForLoop(l) => l.to_doc(alloc),
            ProcessStatement::Block(b) => b.to_doc(alloc)
        }
    }
}

impl PrettyPrint for VariableDeclarationData {
    fn to_doc<'a>(&self, alloc: &'a Arena<'a>) -> Doc<'a> {
        docs![
            alloc,
            "var",
            alloc.space(),
            self.name.to_doc(alloc),
            ":",
            alloc.space(),
            self.ty.to_doc(alloc),
            ";"
        ]
    }
}

impl PrettyPrint for VariableInitializationData {
    fn to_doc<'a>(&self, alloc: &'a Arena<'a>) -> Doc<'a> {
        docs![
            alloc,
            "var",
            alloc.space(),
            self.name.to_doc(alloc),
            " =",
            docs![alloc, alloc.line(), self.init.to_doc(alloc)].nest(4),
            ";"
        ]
        .group()
    }
}

impl PrettyPrint for VariableAssignmentData {
    fn to_doc<'a>(&self, alloc: &'a Arena<'a>) -> Doc<'a> {
        docs![
            alloc,
            self.left.to_doc(alloc),
            " =",
            docs![alloc, alloc.line(), self.right.to_doc(alloc)].nest(4),
            ";"
        ]
        .group()
    }
}

impl PrettyPrint for RegisterAssignmentData {
    fn to_doc<'a>(&self, alloc: &'a Arena<'a>) -> Doc<'a> {
        docs![
            alloc,
            self.left.to_doc(alloc),
            " <-",
            docs![alloc, alloc.line(), self.right.to_doc(alloc)].nest(4),
            ";"
        ]
        .group()
    }
}

impl PrettyPrint for IfStatementData {
    fn to_doc<'a>(&self, alloc: &'a Arena<'a>) -> Doc<'a> {
        let mut docs = docs![
            alloc,
            "if ",
            self.condition.to_doc(alloc),
            alloc.hardline(),
            self.then.to_doc(alloc)
        ];

        for (cond, els) in self.else_ifs.iter() {
            docs = docs![
                alloc,
                docs,
                " else if ",
                cond.to_doc(alloc),
                alloc.hardline(),
                els.to_doc(alloc)
            ];
        }

        if let Some(els) = &self.els {
            docs = docs![alloc, docs, "else", alloc.hardline(), els.to_doc(alloc)]
        };
        docs
    }
}

impl PrettyPrint for MatchStatementData {
    fn to_doc<'a>(&self, alloc: &'a Arena<'a>) -> Doc<'a> {
        let children =
            alloc.intersperse(self.arms.iter().map(|x| x.to_doc(alloc)), alloc.hardline());
        docs![
            alloc,
            "match ",
            self.condition.to_doc(alloc),
            alloc.hardline(),
            "{",
            docs![alloc, alloc.hardline(), children].nest(4),
            alloc.hardline(),
            "}"
        ]
    }
}

impl PrettyPrint for MatchArmData {
    fn to_doc<'a>(&self, alloc: &'a Arena<'a>) -> Doc<'a> {
        let patterns = if self.conditions.is_empty() {
            alloc.text("default")
        } else {
            alloc
                .intersperse(
                    self.conditions.iter().map(|x| x.to_doc(alloc)),
                    docs![alloc, ",", alloc.line()]
                )
                .group()
        };

        docs![alloc, patterns, " => ", self.action.to_doc(alloc),]
    }
}

impl PrettyPrint for ForLoopData {
    fn to_doc<'a>(&self, alloc: &'a Arena<'a>) -> Doc<'a> {
        docs![
            alloc,
            "for ",
            self.variable.to_doc(alloc),
            " in ",
            self.range.to_doc(alloc),
            alloc.hardline(),
            self.body.to_doc(alloc)
        ]
    }
}

impl PrettyPrint for Block {
    fn to_doc<'a>(&self, alloc: &'a Arena<'a>) -> Doc<'a> {
        if self.is_empty() {
            return docs![alloc, "{", alloc.hardline(), "}"];
        }

        let children = alloc.intersperse(self.iter().map(|x| x.to_doc(alloc)), alloc.hardline());
        docs![
            alloc,
            "{",
            docs![alloc, alloc.hardline(), children].nest(4),
            alloc.hardline(),
            "}"
        ]
        .group()
    }
}

impl<T: PrettyPrint + Clone + std::fmt::Debug> PrettyPrint for Attributed<T> {
    fn to_doc<'a>(&self, alloc: &'a Arena<'a>) -> Doc<'a> {
        if self.attrs.is_empty() {
            return self.original.to_doc(alloc);
        }

        let header = docs![
            alloc,
            "#[",
            docs![
                alloc,
                alloc.line_(),
                alloc.intersperse(
                    self.attrs.iter().map(|x| x.to_doc(alloc)),
                    docs![alloc, ",", alloc.line()]
                )
            ]
            .nest(4),
            "]"
        ]
        .group();
        docs![alloc, header, alloc.hardline(), self.original.to_doc(alloc)]
    }
}

impl PrettyPrint for AttributeData {
    fn to_doc<'a>(&self, alloc: &'a Arena<'a>) -> Doc<'a> {
        if self.args.is_empty() {
            self.name.to_doc(alloc)
        } else {
            docs![
                alloc,
                self.name.to_doc(alloc),
                "(",
                docs![
                    alloc,
                    alloc.line_(),
                    alloc.intersperse(
                        self.args.iter().map(|x| x.to_doc(alloc)),
                        docs![alloc, ",", alloc.line()]
                    )
                ]
                .nest(4),
                ")"
            ]
            .group()
        }
    }
}
