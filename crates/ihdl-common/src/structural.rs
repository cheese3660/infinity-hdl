use crate::{
    Coordinate,
    Locatable,
    Located,
    ast::{
        Attributed,
        BaseSynthTy,
        BaseSynthType,
        BinaryOperation,
        Connection,
        EntityStatement,
        EntityStatementData,
        Expression,
        GenericParameter,
        ImportStatement,
        ImportStatementData,
        ModDecData,
        ModuleDeclaration,
        ModuleStatement,
        PortStatement,
        PortStatementData,
        Primary,
        RoutingData,
        RoutingStatement,
        SignalDeclaration,
        SignalDeclarationData,
        SignalInitialization,
        SignalInitializationData,
        SynthType,
        UnaryOperation,
        VectorType
}
};

pub type StructuralModuleDeclaration = Located<ModDecData<StructuralModuleStatement>>;

// Structural gets rid of "Constant" declarations and "Process" statements as top level options
// (There are other parts of the subset - like where types are allowed/which expressions that needs
// to be denoted at some point, but that can be handled by SIHDL)
#[derive(Clone, Debug)]
pub enum StructuralModuleStatement {
    Error,
    ImportStatement(ImportStatement),
    PortStatement(PortStatement),
    SignalDeclaration(SignalDeclaration),
    SignalInitialization(SignalInitialization),
    RoutingStatement(RoutingStatement),
    EntityStatement(EntityStatement),
    Noop
}

impl Locatable for StructuralModuleStatement {
    fn location(&self) -> Coordinate {
        match self {
            StructuralModuleStatement::Error => Coordinate::default(),
            StructuralModuleStatement::ImportStatement(i) => i.location(),
            StructuralModuleStatement::PortStatement(p) => p.location(),
            StructuralModuleStatement::SignalDeclaration(s) => s.location(),
            StructuralModuleStatement::SignalInitialization(i) => i.location(),
            StructuralModuleStatement::RoutingStatement(r) => r.location(),
            StructuralModuleStatement::EntityStatement(e) => e.location(),
            StructuralModuleStatement::Noop => Coordinate::default()
        }
    }
}

pub type AttributedStructuralModuleStatement = Attributed<StructuralModuleStatement>;

impl<T: Into<StructuralModuleStatement>> From<T> for AttributedStructuralModuleStatement {
    fn from(value: T) -> Self {
        Self {
            original: value.into(),
            attrs: Vec::new()
        }
    }
}

impl From<ImportStatementData> for StructuralModuleStatement {
    fn from(value: ImportStatementData) -> Self {
        Self::ImportStatement(value.into())
    }
}

impl From<ImportStatement> for StructuralModuleStatement {
    fn from(value: ImportStatement) -> Self {
        Self::ImportStatement(value)
    }
}

impl From<PortStatementData> for StructuralModuleStatement {
    fn from(value: PortStatementData) -> Self {
        Self::PortStatement(value.into())
    }
}

impl From<PortStatement> for StructuralModuleStatement {
    fn from(value: PortStatement) -> Self {
        Self::PortStatement(value)
    }
}

impl From<SignalDeclarationData> for StructuralModuleStatement {
    fn from(value: SignalDeclarationData) -> Self {
        Self::SignalDeclaration(value.into())
    }
}

impl From<SignalDeclaration> for StructuralModuleStatement {
    fn from(value: SignalDeclaration) -> Self {
        Self::SignalDeclaration(value)
    }
}

impl From<SignalInitializationData> for StructuralModuleStatement {
    fn from(value: SignalInitializationData) -> Self {
        Self::SignalInitialization(value.into())
    }
}

impl From<SignalInitialization> for StructuralModuleStatement {
    fn from(value: SignalInitialization) -> Self {
        Self::SignalInitialization(value)
    }
}

impl From<RoutingData> for StructuralModuleStatement {
    fn from(value: RoutingData) -> Self {
        Self::RoutingStatement(value.into())
    }
}

impl From<RoutingStatement> for StructuralModuleStatement {
    fn from(value: RoutingStatement) -> Self {
        Self::RoutingStatement(value)
    }
}

impl From<EntityStatementData> for StructuralModuleStatement {
    fn from(value: EntityStatementData) -> Self {
        Self::EntityStatement(value.into())
    }
}

impl From<EntityStatement> for StructuralModuleStatement {
    fn from(value: EntityStatement) -> Self {
        Self::EntityStatement(value)
    }
}

pub type StructuralViolation = Located<&'static str>;

impl TryFrom<ModuleDeclaration> for StructuralModuleDeclaration {
    type Error = Vec<StructuralViolation>;

    fn try_from(value: ModuleDeclaration) -> Result<Self, Self::Error> {
        let mut statements = Vec::new();
        let mut errors = Vec::new();
        for stmnt in value.value.statements {
            let Attributed { original, attrs } = stmnt;
            match original {
                ModuleStatement::Error => statements.push(Attributed {
                    original: StructuralModuleStatement::Error,
                    attrs
                }),
                ModuleStatement::ImportStatement(import_stmt) => statements.push(Attributed {
                    original: StructuralModuleStatement::ImportStatement(import_stmt),
                    attrs
                }),
                ModuleStatement::PortStatement(port_stmt) => {
                    if port_stmt.validate(&mut errors) {
                        statements.push(Attributed {
                            original: StructuralModuleStatement::PortStatement(port_stmt),
                            attrs
                        })
                    }
                }
                ModuleStatement::SignalDeclaration(sig_decl) => {
                    if sig_decl.validate(&mut errors) {
                        statements.push(Attributed {
                            original: StructuralModuleStatement::SignalDeclaration(sig_decl),
                            attrs
                        })
                    }
                }
                ModuleStatement::SignalInitialization(sig_init) => {
                    if sig_init.validate(&mut errors) {
                        statements.push(Attributed {
                            original: StructuralModuleStatement::SignalInitialization(sig_init),
                            attrs
                        })
                    }
                }
                ModuleStatement::RoutingStatement(route) => {
                    if route.validate(&mut errors) {
                        statements.push(Attributed {
                            original: StructuralModuleStatement::RoutingStatement(route),
                            attrs
                        })
                    }
                }
                ModuleStatement::ConstantStatement(c) => errors.push(StructuralViolation {
                    coordinate: c.coordinate.clone(),
                    value: "Constants are not allowed in structural IHDL"
                }),
                ModuleStatement::EntityStatement(entity) => {
                    if entity.validate(&mut errors) {
                        statements.push(Attributed {
                            original: StructuralModuleStatement::EntityStatement(entity),
                            attrs
                        })
                    }
                }
                ModuleStatement::Process(p) => errors.push(StructuralViolation {
                    coordinate: p.coordinate.clone(),
                    value: "Processes are not allowed in structural IHDL"
                }),
                ModuleStatement::Noop => {
                    // Let's just do nothing with no-ops
                }
            }
        }
        if errors.is_empty() {
            Ok(StructuralModuleDeclaration {
                coordinate: value.coordinate,
                value: ModDecData {
                    module_path: value.value.module_path,
                    statements
                }
            })
        } else {
            Err(errors)
        }
    }
}

pub trait StructurallyValidate {
    fn validate(&self, errors: &mut Vec<StructuralViolation>) -> bool;
}

impl StructurallyValidate for PortStatement {
    fn validate(&self, errors: &mut Vec<StructuralViolation>) -> bool {
        self.value.ty.validate(errors)
    }
}

impl StructurallyValidate for SynthType {
    fn validate(&self, errors: &mut Vec<StructuralViolation>) -> bool {
        match self {
            SynthType::Base(base) => base.validate(errors),
            SynthType::Vector(vec) => vec.validate(errors),
            SynthType::Array(a) => {
                errors.push(StructuralViolation {
                    coordinate: a.coordinate.clone(),
                    value: "Array types are not allowed in structural IHDL"
                });
                false
            }
        }
    }
}

impl StructurallyValidate for BaseSynthType {
    fn validate(&self, errors: &mut Vec<StructuralViolation>) -> bool {
        match self.value {
            BaseSynthTy::Bit => true
        }
    }
}

impl StructurallyValidate for VectorType<BaseSynthType> {
    fn validate(&self, errors: &mut Vec<StructuralViolation>) -> bool {
        let base_validated = self.value.base.validate(errors);
        let range_validated = match &self.value.bounds {
            Expression::Primary(p) => {
                match p {
                    Primary::Identifier(i) => errors.push(StructuralViolation {
                        coordinate: i.coordinate.clone(),
                        value: "Non-literal vector ranges are not allowed in Structural IHDL"
                    }),
                    Primary::Number(n) => {
                        errors.push(StructuralViolation {
                            coordinate: n.coordinate.clone(),
                            value: "Implicit vector ranges are not allowed in Structural IHDL"
                        });
                    }
                    Primary::String(s) => errors.push(StructuralViolation {
                        coordinate: s.coordinate.clone(),
                        value: "Bitstrings cannot be used as a vector range"
                    }),
                    Primary::NoConnect(nc) => errors.push(StructuralViolation {
                        coordinate: nc.coordinate.clone(),
                        value: "No-connects cannot be used as a vector range"
                    })
                }

                false
            }
            Expression::Unary(u) => {
                errors.push(StructuralViolation {
                    coordinate: u.coordinate.clone(),
                    value: "Non-literal vector ranges are not allowed in Structural IHDL"
                });
                false
            }
            Expression::Binary(bin) => match bin.value.op {
                BinaryOperation::Range => {
                    let left_validated = match &bin.value.left {
                        Expression::Primary(p) => match p {
                            Primary::Identifier(i) => {
                                errors.push(StructuralViolation {
                                    coordinate: i.coordinate.clone(),
                                    value: "Non-literal vector ranges are not allowed in \
                                            Structural IHDL"
                                });
                                false
                            }
                            Primary::Number(n) => true,
                            Primary::String(s) => {
                                errors.push(StructuralViolation {
                                    coordinate: s.coordinate.clone(),
                                    value: "Bitstrings cannot be used as a vector range"
                                });
                                false
                            }
                            Primary::NoConnect(nc) => {
                                errors.push(StructuralViolation {
                                    coordinate: nc.coordinate.clone(),
                                    value: "No-connects cannot be used as a vector range"
                                });
                                false
                            }
                        },
                        _ => {
                            errors.push(StructuralViolation {
                                coordinate: bin.value.left.location().clone(),
                                value: "Non-literal vector ranges are not allowed in Structural \
                                        IHDL"
                            });
                            false
                        }
                    };
                    let right_validated = match &bin.value.right {
                        Expression::Primary(p) => match p {
                            Primary::Identifier(i) => {
                                errors.push(StructuralViolation {
                                    coordinate: i.coordinate.clone(),
                                    value: "Non-literal vector ranges are not allowed in \
                                            Structural IHDL"
                                });
                                false
                            }
                            Primary::Number(n) => true,
                            Primary::String(s) => {
                                errors.push(StructuralViolation {
                                    coordinate: s.coordinate.clone(),
                                    value: "Bitstrings cannot be used as a vector range"
                                });
                                false
                            }
                            Primary::NoConnect(nc) => {
                                errors.push(StructuralViolation {
                                    coordinate: nc.coordinate.clone(),
                                    value: "No-connects cannot be used as a vector range"
                                });
                                false
                            }
                        },
                        _ => {
                            errors.push(StructuralViolation {
                                coordinate: bin.value.right.location().clone(),
                                value: "Non-literal vector ranges are not allowed in Structural \
                                        IHDL"
                            });
                            false
                        }
                    };
                    left_validated && right_validated
                }
                _ => {
                    errors.push(StructuralViolation {
                        coordinate: bin.coordinate.clone(),
                        value: "Non-literal vector ranges are not allowed in Structural IHDL"
                    });
                    false
                }
            },
            _ => {
                errors.push(StructuralViolation {
                    coordinate: self.value.bounds.location().clone(),
                    value: "Non-literal vector ranges are not allowed in Structural IHDL"
                });
                false
            }
        };

        base_validated && range_validated
    }
}

impl StructurallyValidate for SignalDeclaration {
    fn validate(&self, errors: &mut Vec<StructuralViolation>) -> bool {
        self.value.ty.validate(&mut errors.clone())
    }
}

impl StructurallyValidate for SignalInitialization {
    fn validate(&self, errors: &mut Vec<StructuralViolation>) -> bool {
        self.value.init.validate(&mut errors.clone())
    }
}

impl StructurallyValidate for Expression {
    fn validate(&self, errors: &mut Vec<StructuralViolation>) -> bool {
        match self {
            Expression::Primary(prim) => match prim {
                Primary::Number(n) => {
                    errors.push(StructuralViolation {
                        coordinate: n.coordinate.clone(),
                        value: "Number literals are not allowed in expressions except in ranges \
                                in Structural IHDL"
                    });
                    false
                }
                _ => true
            },
            Expression::Unary(unop) => match unop.value.op {
                UnaryOperation::Not => {
                    errors.push(StructuralViolation {
                        coordinate: unop.coordinate.clone(),
                        value: "'not' expressions are not allowed in Structural IHDL"
                    });
                    false
                }
                UnaryOperation::Buffer => {
                    errors.push(StructuralViolation {
                        coordinate: unop.coordinate.clone(),
                        value: "'buffer' expressions are not allowed in Structural IHDL"
                    });
                    false
                }
            },
            Expression::Binary(binop) => match binop.value.op {
                BinaryOperation::Range => {
                    errors.push(StructuralViolation {
                        coordinate: binop.coordinate.clone(),
                        value: "Bare range expressions are not allowed in Structural IHDL"
                    });
                    false
                }
                BinaryOperation::Index => {
                    let left = binop.value.left.validate(errors);
                    let right = match &binop.value.right {
                        Expression::Primary(p) => match p {
                            Primary::Identifier(i) => {
                                errors.push(StructuralViolation {
                                    coordinate: i.coordinate.clone(),
                                    value: "Non-literal indexes are not allowed in Structural IHDL"
                                });
                                false
                            }
                            Primary::Number(n) => true,
                            Primary::String(s) => {
                                errors.push(StructuralViolation {
                                    coordinate: s.coordinate.clone(),
                                    value: "Bitstrings cannot be used as indices in Structural \
                                            IHDL"
                                });
                                false
                            }
                            Primary::NoConnect(nc) => {
                                errors.push(StructuralViolation {
                                    coordinate: nc.coordinate.clone(),
                                    value: "No-connects cannot be used as indices"
                                });
                                false
                            }
                        },
                        Expression::Binary(b) => match b.value.op {
                            BinaryOperation::Range => {
                                let left = match &b.value.left {
                                    Expression::Primary(p) => match p {
                                        Primary::Identifier(i) => {
                                            errors.push(StructuralViolation {
                                                coordinate: i.coordinate.clone(),
                                                value: "Non-literal indexes are not allowed in \
                                                        Structural IHDL"
                                            });
                                            false
                                        }
                                        Primary::Number(n) => true,
                                        Primary::String(s) => {
                                            errors.push(StructuralViolation {
                                                coordinate: s.coordinate.clone(),
                                                value: "Bitstrings cannot be used as indices in \
                                                        Structural IHDL"
                                            });
                                            false
                                        }
                                        Primary::NoConnect(nc) => {
                                            errors.push(StructuralViolation {
                                                coordinate: nc.coordinate.clone(),
                                                value: "No-connects cannot be used as indices"
                                            });
                                            false
                                        }
                                    },
                                    _ => {
                                        errors.push(StructuralViolation {
                                            coordinate: b.value.left.location().clone(),
                                            value: "Non-literal indexes are not allowed in \
                                                    Structural IHDL"
                                        });
                                        false
                                    }
                                };
                                let right = match &b.value.right {
                                    Expression::Primary(p) => match p {
                                        Primary::Identifier(i) => {
                                            errors.push(StructuralViolation {
                                                coordinate: i.coordinate.clone(),
                                                value: "Non-literal indexes are not allowed in \
                                                        Structural IHDL"
                                            });
                                            false
                                        }
                                        Primary::Number(n) => true,
                                        Primary::String(s) => {
                                            errors.push(StructuralViolation {
                                                coordinate: s.coordinate.clone(),
                                                value: "Bitstrings cannot be used as indices in \
                                                        Structural IHDL"
                                            });
                                            false
                                        }
                                        Primary::NoConnect(nc) => {
                                            errors.push(StructuralViolation {
                                                coordinate: nc.coordinate.clone(),
                                                value: "No-connects cannot be used as indices"
                                            });
                                            false
                                        }
                                    },
                                    _ => {
                                        errors.push(StructuralViolation {
                                            coordinate: b.value.left.location().clone(),
                                            value: "Non-literal indexes are not allowed in \
                                                    Structural IHDL"
                                        });
                                        false
                                    }
                                };

                                left && right
                            }
                            _ => {
                                errors.push(StructuralViolation {
                                    coordinate: b.coordinate.clone(),
                                    value: "Non-literal indexes are not allowed in Structural IHDL"
                                });
                                false
                            }
                        },
                        _ => {
                            errors.push(StructuralViolation {
                                coordinate: binop.value.right.location().clone(),
                                value: "Non-literal indexes are not allowed in Structural IHDL"
                            });
                            false
                        }
                    };
                    left && right
                }
                BinaryOperation::Concatenate => {
                    let left = binop.value.left.validate(errors);
                    let right = binop.value.right.validate(errors);
                    left && right
                }
                BinaryOperation::Alias => {
                    let left = binop.value.left.validate(errors);
                    let right = binop.value.right.validate(errors);
                    left && right
                }
                BinaryOperation::And => {
                    errors.push(StructuralViolation {
                        coordinate: binop.coordinate.clone(),
                        value: "'and' expressions are not allowed in Structural IHDL"
                    });
                    false
                }
                BinaryOperation::Or => {
                    errors.push(StructuralViolation {
                        coordinate: binop.coordinate.clone(),
                        value: "'or' expressions are not allowed in Structural IHDL"
                    });
                    false
                }
                BinaryOperation::Xor => {
                    errors.push(StructuralViolation {
                        coordinate: binop.coordinate.clone(),
                        value: "'xor' expressions are not allowed in Structural IHDL"
                    });
                    false
                }
                BinaryOperation::Equate => {
                    errors.push(StructuralViolation {
                        coordinate: binop.coordinate.clone(),
                        value: "'==' expressions are not allowed in Structural IHDL"
                    });
                    false
                }
                BinaryOperation::NotEquate => {
                    errors.push(StructuralViolation {
                        coordinate: binop.coordinate.clone(),
                        value: "'!=' expressions are not allowed in Structural IHDL"
                    });
                    false
                }
                BinaryOperation::Add => {
                    errors.push(StructuralViolation {
                        coordinate: binop.coordinate.clone(),
                        value: "'+' expressions are not allowed in Structural IHDL"
                    });
                    false
                }
                BinaryOperation::Subtract => {
                    errors.push(StructuralViolation {
                        coordinate: binop.coordinate.clone(),
                        value: "'-' expressions are not allowed in Structural IHDL"
                    });
                    false
                }
                BinaryOperation::Multiply => {
                    errors.push(StructuralViolation {
                        coordinate: binop.coordinate.clone(),
                        value: "'*' expressions are not allowed in Structural IHDL"
                    });
                    false
                }
                BinaryOperation::Divide => {
                    errors.push(StructuralViolation {
                        coordinate: binop.coordinate.clone(),
                        value: "'/' expressions are not allowed in Structural IHDL"
                    });
                    false
                }
                BinaryOperation::Modulo => {
                    errors.push(StructuralViolation {
                        coordinate: binop.coordinate.clone(),
                        value: "'%' expressions are not allowed in Structural IHDL"
                    });
                    false
                }
            },
            Expression::Ternary(t) => {
                errors.push(StructuralViolation {
                    coordinate: t.coordinate.clone(),
                    value: "Ternary expressions are not allowed in Structural IHDL"
                });
                false
            }
            Expression::Cast(c) => {
                errors.push(StructuralViolation {
                    coordinate: c.coordinate.clone(),
                    value: "Cast expressions are not allowed in Structural IHDL"
                });
                false
            }
        }
    }
}

impl StructurallyValidate for RoutingStatement {
    fn validate(&self, errors: &mut Vec<StructuralViolation>) -> bool {
        let left = self.value.left.validate(errors);
        let right = self.value.right.validate(errors);
        left && right
    }
}

impl StructurallyValidate for EntityStatement {
    fn validate(&self, errors: &mut Vec<StructuralViolation>) -> bool {
        let generics = self
            .value
            .generics
            .iter()
            .map(|x| x.validate(errors))
            .all(|x| x);
        let connections = self
            .value
            .connections
            .iter()
            .map(|x| x.validate(errors))
            .all(|x| x);
        generics && connections
    }
}

impl StructurallyValidate for GenericParameter {
    fn validate(&self, errors: &mut Vec<StructuralViolation>) -> bool {
        match &self.value.value {
            Expression::Primary(p) => match &p {
                Primary::Number(_) => true,
                _ => {
                    errors.push(StructuralViolation {
                        coordinate: p.location().clone(),
                        value: "Non-literal generic parameters are not allowed in Structural IHDL"
                    });
                    false
                }
            },
            _ => {
                errors.push(StructuralViolation {
                    coordinate: self.value.value.location().clone(),
                    value: "Non-literal generic parameters are not allowed in Structural IHDL"
                });
                false
            }
        }
    }
}

impl StructurallyValidate for Connection {
    fn validate(&self, errors: &mut Vec<StructuralViolation>) -> bool {
        self.value.connection.validate(errors)
    }
}
