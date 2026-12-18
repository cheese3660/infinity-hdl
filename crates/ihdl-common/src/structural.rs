use crate::{
    Coordinate,
    Locatable,
    Located,
    ast::{
        BaseSynthTy,
        BaseSynthType,
        BinaryOperation,
        Connection,
        EntityStatement,
        Expression,
        GenericParameter,
        ImportStatement,
        ModDecData,
        ModuleDeclaration,
        ModuleStatement,
        PortStatement,
        Primary,
        RoutingStatement,
        SignalDeclaration,
        SignalInitialization,
        SynthType,
        UnaryOperation,
        VectorType,
    },
};

pub type StructuralModuleDeclaration = Located<ModDecData<StructuralModuleStatement>>;

// Structural gets rid of "Constant" declarations and "Process" statements as top level options
// (There are other parts of the subset - like where types are allowed/which expressions that needs
// to be denoted at some point, but that can be handled by SIHDL)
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
    fn location(&self) -> Option<&Coordinate> {
        match self {
            StructuralModuleStatement::Error => None,
            StructuralModuleStatement::ImportStatement(i) => i.location(),
            StructuralModuleStatement::PortStatement(p) => p.location(),
            StructuralModuleStatement::SignalDeclaration(s) => s.location(),
            StructuralModuleStatement::SignalInitialization(i) => i.location(),
            StructuralModuleStatement::RoutingStatement(r) => r.location(),
            StructuralModuleStatement::EntityStatement(e) => e.location(),
            StructuralModuleStatement::Noop => None
        }
    }
}

pub type StructuralViolation = Located<&'static str>;

impl TryFrom<ModuleDeclaration> for StructuralModuleDeclaration {
    type Error = Vec<StructuralViolation>;

    fn try_from(value: ModuleDeclaration) -> Result<Self, Self::Error> {
        let mut statements = Vec::new();
        let mut errors = Vec::new();
        for stmnt in value.value.statements {
            match stmnt {
                ModuleStatement::Error => statements.push(StructuralModuleStatement::Error),
                ModuleStatement::ImportStatement(import_stmt) => {
                    statements.push(StructuralModuleStatement::ImportStatement(import_stmt))
                }
                ModuleStatement::PortStatement(port_stmt) => {
                    if port_stmt.validate(&mut errors) {
                        statements.push(StructuralModuleStatement::PortStatement(port_stmt))
                    }
                }
                ModuleStatement::SignalDeclaration(sig_decl) => {
                    if sig_decl.validate(&mut errors) {
                        statements.push(StructuralModuleStatement::SignalDeclaration(sig_decl))
                    }
                }
                ModuleStatement::SignalInitialization(sig_init) => {
                    if sig_init.validate(&mut errors) {
                        statements.push(StructuralModuleStatement::SignalInitialization(sig_init))
                    }
                }
                ModuleStatement::RoutingStatement(route) => {
                    if route.validate(&mut errors) {
                        statements.push(StructuralModuleStatement::RoutingStatement(route))
                    }
                }
                ModuleStatement::ConstantStatement(c) => errors.push(StructuralViolation {
                    coordinate: c.coordinate.clone(),
                    value: "Constants are not allowed in structural IHDL"
                }),
                ModuleStatement::EntityStatement(entity) => {
                    if entity.validate(&mut errors) {
                        statements.push(StructuralModuleStatement::EntityStatement(entity))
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
            SynthType::Vector(vec) => vec.as_ref().validate(errors),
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
                                coordinate: bin.value.left.location().unwrap().clone(),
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
                                coordinate: bin.value.right.location().unwrap().clone(),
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
                    coordinate: self.value.bounds.location().unwrap().clone(),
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
                                            coordinate: b.value.left.location().unwrap().clone(),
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
                                            coordinate: b.value.left.location().unwrap().clone(),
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
                                coordinate: binop.value.right.location().unwrap().clone(),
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
                        coordinate: p.location().unwrap().clone(),
                        value: "Non-literal generic parameters are not allowed in Structural IHDL"
                    });
                    false
                }
            },
            _ => {
                errors.push(StructuralViolation {
                    coordinate: self.value.value.location().unwrap().clone(),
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
