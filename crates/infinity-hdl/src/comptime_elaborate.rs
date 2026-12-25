// This implements pass 1 of the elaboration -- computing comptime values in a file and elaborating
// constants outwards

pub(crate) use crate::{project::Project, utilities::CompileTimeValue};
use ihdl_common::{
    BitString,
    Locatable,
    Synthetic,
    ast::{
        Attribute,
        Attributed,
        AttributedProcessStatement,
        BinaryOperation,
        Block,
        Expression,
        ForLoop,
        IfStatement,
        MatchStatement,
        ModuleDeclaration,
        ModuleStatement,
        Primary,
        ProcessData,
        ProcessStatement,
        SynthType,
        UnaryOperation,
        UnconditionalProcessStatement,
    },
    get_error,
    get_warning,
};
use itertools::Either;
use std::{collections::HashMap, rc::Rc};

pub struct Environment<'a> {
    pub parent: Option<&'a Environment<'a>>,
    pub members: HashMap<Rc<str>, CompileTimeValue>
}

impl<'a> Environment<'a> {
    pub fn get(&self, name: &str) -> Option<&CompileTimeValue> {
        if let Some(value) = self.members.get(name) {
            Some(value)
        } else if let Some(parent) = self.parent {
            parent.get(name)
        } else {
            None
        }
    }

    pub fn simplify(&self, expr: &mut Expression, project: &mut Project) {
        match expr {
            Expression::Primary(v) => match v {
                Primary::Identifier(i) => {
                    // We replace the expression with a new primary expression
                    if let Some(v) = self.get(i.as_ref()) {
                        *expr = v.expand(&expr.location())
                    }
                }
                _ => {
                    return;
                }
            },
            Expression::Unary(u) => {
                self.simplify(&mut u.expr, project);
                match &u.op {
                    UnaryOperation::Not => {
                        if let Ok(CompileTimeValue::String(str)) =
                            CompileTimeValue::try_from(&u.expr)
                        {
                            *expr = CompileTimeValue::String(str.not()).expand(&u.coordinate);
                        }
                    }
                    UnaryOperation::Buffer => match CompileTimeValue::try_from(&u.expr) {
                        Ok(v) => *expr = v.expand(&u.coordinate),
                        Err(()) => {}
                    }
                }
            }
            Expression::Binary(b) => {
                self.simplify(&mut b.left, project);
                self.simplify(&mut b.right, project);
                // So now we have to simplify a basic
                let left_loc = b.left.location();
                let right_loc = b.right.location();
                if let (Ok(left), Ok(right)) = (
                    CompileTimeValue::try_from(&b.left),
                    CompileTimeValue::try_from(&b.right)
                ) {
                    match &b.op {
                        BinaryOperation::Index => {
                            let CompileTimeValue::String(left) = left else {
                                let left_loc = b.left.location();
                                get_error!(
                                    b.coordinate => ("Expected string to be indexed into!"),
                                    left_loc => error("Expected this to be a string to be indexed into!")
                                ).eprint(&mut project.cache).unwrap();
                                return;
                            };

                            let right_loc = b.right.location();
                            match right {
                                CompileTimeValue::None => get_error!(
                                    b.coordinate => ("Attempting to index with no-connect value"),
                                    right_loc => error("Expected this to be a number or a range, not a no-connect value")
                                ).eprint(&mut project.cache).unwrap(),
                                CompileTimeValue::Number(n) => {
                                    let bs = left.index(n,n);
                                    *expr = CompileTimeValue::String(bs).expand(&b.coordinate);
                                }
                                CompileTimeValue::String(s) => get_error!(
                                    b.coordinate => ("Attempting to index with string value"),
                                    right_loc => error("Expected string to be indexed into!")
                                ).eprint(&mut project.cache).unwrap(),
                                CompileTimeValue::Range(t, d) => {
                                    let bs = left.index(t, d);
                                    *expr = CompileTimeValue::String(bs).expand(&b.coordinate);
                                }
                            }
                        }
                        BinaryOperation::Concatenate => {
                            if let (
                                CompileTimeValue::String(left),
                                CompileTimeValue::String(right)
                            ) = (left, right)
                            {
                                *expr = CompileTimeValue::String(left.concat(&right))
                                    .expand(&b.coordinate);
                            }
                        }
                        BinaryOperation::Alias => {
                            return;
                        }
                        BinaryOperation::And => {
                            if let (
                                CompileTimeValue::String(left),
                                CompileTimeValue::String(right)
                            ) = (left, right)
                            {
                                if left.len() != right.len() {
                                    get_error!(
                                        b.coordinate => "'and' expects both sides to be of the same length",
                                        left_loc => error("This is of length '{}'", left.len()),
                                        right_loc => error("This is of length '{}'", right.len())
                                    );
                                    return;
                                }
                                *expr = CompileTimeValue::String(left.and(&right))
                                    .expand(&b.coordinate);
                            }
                        }
                        BinaryOperation::Or => {
                            if let (
                                CompileTimeValue::String(left),
                                CompileTimeValue::String(right)
                            ) = (left, right)
                            {
                                if left.len() != right.len() {
                                    get_error!(
                                        b.coordinate => "'or' expects both sides to be of the same length",
                                        left_loc => error("This is of length '{}'", left.len()),
                                        right_loc => error("This is of length '{}'", right.len())
                                    );
                                    return;
                                }
                                *expr =
                                    CompileTimeValue::String(left.or(&right)).expand(&b.coordinate);
                            }
                        }
                        BinaryOperation::Xor => {
                            if let (
                                CompileTimeValue::String(left),
                                CompileTimeValue::String(right)
                            ) = (left, right)
                            {
                                if left.len() != right.len() {
                                    get_error!(
                                        b.coordinate => "'xor' expects both sides to be of the same length",
                                        left_loc => error("This is of length '{}'", left.len()),
                                        right_loc => error("This is of length '{}'", right.len())
                                    );
                                    return;
                                }
                                *expr = CompileTimeValue::String(left.xor(&right))
                                    .expand(&b.coordinate);
                            }
                        }
                        BinaryOperation::Equate => {
                            if let (
                                CompileTimeValue::String(left),
                                CompileTimeValue::String(right)
                            ) = (left, right)
                            {
                                if left.len() != right.len() {
                                    get_error!(
                                        b.coordinate => "'==' expects both sides to be of the same length",
                                        left_loc => error("This is of length '{}'", left.len()),
                                        right_loc => error("This is of length '{}'", right.len())
                                    );
                                    return;
                                }
                                let result = left.equal(&right);

                                if result {
                                    *expr = CompileTimeValue::String(BitString::from_binary("1"))
                                        .expand(&b.coordinate);
                                } else {
                                    *expr = CompileTimeValue::String(BitString::from_binary("0"))
                                        .expand(&b.coordinate);
                                }
                            }
                        }
                        BinaryOperation::NotEquate => {
                            if let (
                                CompileTimeValue::String(left),
                                CompileTimeValue::String(right)
                            ) = (left, right)
                            {
                                if left.len() != right.len() {
                                    get_error!(
                                        b.coordinate => "'!=' expects both sides to be of the same length",
                                        left_loc => error("This is of length '{}'", left.len()),
                                        right_loc => error("This is of length '{}'", right.len())
                                    );
                                    return;
                                }
                                let result = left.equal(&right);

                                if result {
                                    *expr = CompileTimeValue::String(BitString::from_binary("0"))
                                        .expand(&b.coordinate);
                                } else {
                                    *expr = CompileTimeValue::String(BitString::from_binary("1"))
                                        .expand(&b.coordinate);
                                }
                            }
                        }
                        BinaryOperation::Range => {
                            return; // Do nothing on a range - as it can already be made into it's own comptime value
                        }
                        BinaryOperation::Add => {
                            if let (
                                CompileTimeValue::Number(left),
                                CompileTimeValue::Number(right)
                            ) = (left, right)
                            {
                                *expr = CompileTimeValue::Number(left + right).expand(&b.coordinate)
                            }
                        }
                        BinaryOperation::Subtract => {
                            if let (
                                CompileTimeValue::Number(left),
                                CompileTimeValue::Number(right)
                            ) = (left, right)
                            {
                                *expr = CompileTimeValue::Number(left - right).expand(&b.coordinate)
                            }
                        }
                        BinaryOperation::Multiply => {
                            if let (
                                CompileTimeValue::Number(left),
                                CompileTimeValue::Number(right)
                            ) = (left, right)
                            {
                                *expr = CompileTimeValue::Number(left * right).expand(&b.coordinate)
                            }
                        }
                        BinaryOperation::Divide => {
                            if let (
                                CompileTimeValue::Number(left),
                                CompileTimeValue::Number(right)
                            ) = (left, right)
                            {
                                *expr = CompileTimeValue::Number(left / right).expand(&b.coordinate)
                            }
                        }
                        BinaryOperation::Modulo => {
                            if let (
                                CompileTimeValue::Number(left),
                                CompileTimeValue::Number(right)
                            ) = (left, right)
                            {
                                *expr = CompileTimeValue::Number(left % right).expand(&b.coordinate)
                            }
                        }
                    }
                }
            }
            Expression::Ternary(t) => {
                self.simplify(&mut t.on_true, project);
                self.simplify(&mut t.condition, project);
                t.on_false.as_mut().map(|x| self.simplify(x, project));

                if let Ok(x) = CompileTimeValue::try_from(&t.condition) {
                    let v = match x {
                        CompileTimeValue::None => false,
                        CompileTimeValue::Number(n) => n != 0,
                        CompileTimeValue::String(s) => s.bits[0] || s.dont_care[0],
                        CompileTimeValue::Range(a, b) => true
                    };

                    if v {
                        *expr = t.on_true.clone()
                    } else {
                        if let Some(on_false) = &t.on_false {
                            *expr = on_false.clone()
                        } else {
                            *expr = CompileTimeValue::None.expand(&t.coordinate);
                        }
                    }
                }
            }
            Expression::Cast(c) => {
                // *expr = c.orig.clone();
                self.simplify(&mut c.orig, project);
                get_warning!(c.coordinate => ("Casts are not handled yet!"), c.coordinate => warn("Casts are not implemented yet, this will just return the original value!")).eprint(&mut project.cache).unwrap();
                *expr = c.orig.clone();
            }
        }
    }
}

pub fn constant_fold_module(module: &mut ModuleDeclaration, project: &mut Project) {
    let mut env = Environment {
        parent: None,
        members: HashMap::new()
    };

    for stmt in &mut module.statements {
        constant_fold_attributes(&mut stmt.attrs, &mut env, project);

        match &mut stmt.original {
            ModuleStatement::Error => continue,
            ModuleStatement::ImportStatement(_) => continue,
            ModuleStatement::PortStatement(ps) => {
                constant_fold_synth_type(&mut ps.ty, &mut env, project)
            }
            ModuleStatement::SignalDeclaration(sd) => {
                constant_fold_synth_type(&mut sd.ty, &mut env, project)
            }
            ModuleStatement::SignalInitialization(si) => env.simplify(&mut si.init, project),
            ModuleStatement::RoutingStatement(r) => {
                env.simplify(&mut r.left, project);
                env.simplify(&mut r.right, project);
            }
            ModuleStatement::ConstantStatement(c) => {
                env.simplify(&mut c.value.value, project);
                let ct = CompileTimeValue::try_from(&c.value.value);
                match ct {
                    Ok(v) => {
                        env.members.insert(c.name.value.clone(), v);
                    }
                    Err(()) => {
                        get_error!(c.coordinate => "Constant must have compile time known value!", c.value.value.location() => error("Value of this is not knowable at compile time!")).eprint(&mut project.cache).unwrap();
                    }
                }
                *stmt = Attributed {
                    attrs: vec![],
                    original: ModuleStatement::Noop
                }
            }
            ModuleStatement::EntityStatement(es) => {
                for g in es.generics.iter_mut() {
                    env.simplify(&mut g.value.value, project);
                }
                for c in es.connections.iter_mut() {
                    env.simplify(&mut c.connection, project);
                }
            }
            ModuleStatement::Process(p) => {
                constant_fold_process(&mut p.value, &mut env, project);
            }
            ModuleStatement::Noop => continue
        }
    }
}

pub fn constant_fold_attributes(
    attributes: &mut [Attribute],
    env: &mut Environment,
    project: &mut Project
) {
    for attribute in attributes {
        for expr in attribute.args.iter_mut() {
            env.simplify(expr, project);
        }
    }
}

pub fn constant_fold_synth_type(ty: &mut SynthType, env: &mut Environment, project: &mut Project) {
    match ty {
        SynthType::Base(_) => return,
        SynthType::Vector(v) => {
            env.simplify(&mut v.value.bounds, project);
        }
        SynthType::Array(a) => {
            env.simplify(&mut a.length, project);
            constant_fold_synth_type(&mut a.base, env, project);
        }
    }
}

pub fn constant_fold_process(proc: &mut ProcessData, env: &mut Environment, project: &mut Project) {
    if let Some(sense) = &mut proc.sensitivity {
        env.simplify(sense, project);
    }
    let mut child_env = Environment {
        parent: Some(env),
        members: HashMap::new()
    };

    for stmt in proc.body.iter_mut() {
        constant_fold_attributes(&mut stmt.attrs, &mut child_env, project);
        match &mut stmt.original {
            UnconditionalProcessStatement::Routing(r) => {
                env.simplify(&mut r.left, project);
                env.simplify(&mut r.right, project);
            }
            UnconditionalProcessStatement::RegisterDeclaration(rd) => {
                constant_fold_synth_type(&mut rd.ty, &mut child_env, project);
            }
            UnconditionalProcessStatement::RegisterInitialization(ri) => {
                child_env.simplify(&mut ri.init, project)
            }
            UnconditionalProcessStatement::General(g) => {
                constant_fold_general_statement(g, &mut child_env, project)
            }
        }
    }
}

pub fn constant_fold_general_statement(
    stmt: &mut ProcessStatement,
    env: &mut Environment,
    project: &mut Project
) {
    match stmt {
        ProcessStatement::Error => return,
        ProcessStatement::VariableDeclaration(vd) => {
            constant_fold_synth_type(&mut vd.ty, env, project);
        }
        ProcessStatement::VariableInitialization(vi) => {
            env.simplify(&mut vi.init, project);
        }
        ProcessStatement::ConstantStatement(c) => {
            env.simplify(&mut c.value.value, project);
            let ct = CompileTimeValue::try_from(&c.value.value);
            match ct {
                Ok(v) => {
                    env.members.insert(c.name.value.clone(), v);
                }
                Err(()) => {
                    get_error!(c.coordinate => "Constant must have compile time known value!", c.value.value.location() => error("Value of this is not knowable at compile time!")).eprint(&mut project.cache).unwrap();
                }
            }

            *stmt = ProcessStatement::Empty
        }
        ProcessStatement::VariableAssignment(va) => {
            env.simplify(&mut va.left, project);
            env.simplify(&mut va.right, project);
        }
        ProcessStatement::RegisterAssignment(ra) => {
            env.simplify(&mut ra.left, project);
            env.simplify(&mut ra.right, project);
        }
        ProcessStatement::IfStatement(i) => {
            constant_fold_if(i, env, project);
        }
        ProcessStatement::MatchStatement(m) => {
            constant_fold_match(m, env, project);
        }
        ProcessStatement::ForLoop(fl) => {
            *stmt = constant_fold_for(fl, env, project);
        }
        ProcessStatement::Block(blk) => constant_fold_block(blk, env, project),
        ProcessStatement::Empty => {}
    }
}

// TODO: We want to do dead code elimination here at some point :3
pub fn constant_fold_if(
    if_statement: &mut IfStatement,
    env: &mut Environment,
    project: &mut Project
) {
    env.simplify(&mut if_statement.condition, project);
    constant_fold_block(&mut if_statement.then, env, project);
    for else_if in if_statement.else_ifs.iter_mut() {
        env.simplify(&mut else_if.0, project);
        constant_fold_block(&mut else_if.1, env, project);
    }
    if let Some(els) = &mut if_statement.els {
        constant_fold_block(els, env, project);
    }
}

pub fn constant_fold_match(
    match_statement: &mut MatchStatement,
    env: &mut Environment,
    project: &mut Project
) {
    env.simplify(&mut match_statement.condition, project);
    for arm in match_statement.arms.iter_mut() {
        for cond in arm.conditions.iter_mut() {
            env.simplify(cond, project);
        }
        constant_fold_block(&mut arm.action, env, project);
    }
}

pub fn constant_fold_for(
    for_loop: &mut ForLoop,
    env: &mut Environment,
    project: &mut Project
) -> ProcessStatement {
    let mut new_body: Vec<AttributedProcessStatement> = Vec::new();
    env.simplify(&mut for_loop.range, project);
    let rloc = for_loop.range.location().clone();
    let Ok(v) = CompileTimeValue::try_from(&for_loop.range) else {
        get_error!(rloc => "Non compile time known range!", rloc => error("Value of this range is not knowable at compile time!")).eprint(&mut project.cache).unwrap();
        return ProcessStatement::Error;
    };

    let CompileTimeValue::Range(low, high) = v else {
        get_error!(for_loop.coordinate => "Range expected for for loop range", rloc => error("Expected range here!")).eprint(&mut project.cache).unwrap();
        return ProcessStatement::Error;
    };

    let range = if low >= high {
        Either::Left((high..=low).rev())
    } else {
        Either::Right(low..=high)
    };
    for i in range {
        let mut child_env = Environment {
            parent: Some(env),
            members: HashMap::new()
        };
        child_env
            .members
            .insert(for_loop.variable.value.clone(), CompileTimeValue::Number(i));
        let mut cloned_block = for_loop.body.clone();
        for stmt in &mut cloned_block.iter_mut() {
            constant_fold_attributes(&mut stmt.attrs, &mut child_env, project);
            constant_fold_general_statement(&mut stmt.original, &mut child_env, project);
        }
        new_body.push(ProcessStatement::Block(cloned_block).into());
    }

    ProcessStatement::Block(new_body.at(&for_loop.coordinate))
}

pub fn constant_fold_block(block: &mut Block, env: &mut Environment, project: &mut Project) {
    let mut child_env = Environment {
        parent: Some(env),
        members: HashMap::new()
    };
    for stmt in &mut block.iter_mut() {
        constant_fold_attributes(&mut stmt.attrs, &mut child_env, project);
        constant_fold_general_statement(&mut stmt.original, &mut child_env, project);
    }
}
