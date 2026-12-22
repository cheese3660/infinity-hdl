// This implements both parts of the vector normalization pipeline

use crate::{project::Project, utilities::IndexSpec};
use ihdl_common::{
    IhdlNumber,
    Locatable,
    Synthetic,
    ast::{
        BinaryOperation,
        Block,
        Expression,
        ModuleDeclaration,
        ModuleStatement,
        Primary,
        Process,
        ProcessStatement,
        SynthType,
        UnconditionalProcessStatement,
    },
};
use std::{collections::HashMap, rc::Rc};

#[derive(Default, Debug, Clone, Copy, Eq, PartialEq, Hash)]
pub struct VectorRemap {
    pub orig_from: IhdlNumber,
    pub new_from: IhdlNumber
}

// So what is the math that we have to do a remap
//
// Say we have 3:10 -> 7:0
//
// where would 4 go - It'd be 1 away in the delta direction from the from
//
// So to keep basically the same exact spot it'd go in the "6" position?

impl VectorRemap {
    pub fn remap_index(&self, index: IhdlNumber) -> IhdlNumber {
        let from_dist = index.abs_diff(self.orig_from);
        self.new_from - (from_dist as IhdlNumber)
    }
}

// So once again it has a "normalization context" lmao
pub struct VectorEnvironment<'a> {
    pub parent: Option<&'a VectorEnvironment<'a>>,
    pub symbols: HashMap<Rc<str>, VectorRemap>
}

impl VectorEnvironment<'_> {
    pub fn get_symbol(&self, sym: &Rc<str>) -> Option<VectorRemap> {
        match self.symbols.get(sym) {
            None => match self.parent {
                Some(v) => v.get_symbol(sym),
                None => None
            },
            Some(v) => Some(v.clone())
        }
    }

    pub fn normalize(&self, expr: &mut Expression, project: &mut Project) {
        match expr {
            Expression::Unary(un) => {
                self.normalize(&mut un.expr, project);
            }
            Expression::Binary(bin) => {
                self.normalize(&mut bin.left, project);
                self.normalize(&mut bin.right, project);
                match &bin.op {
                    BinaryOperation::Index => {
                        // First we normalize the indices
                        if let Expression::Primary(Primary::Identifier(ident)) = &bin.left
                            && let Some(remap) = self.get_symbol(&ident.value)
                        {
                            let Ok(index_spec) = IndexSpec::try_from(&bin.right) else {
                                return;
                            };
                            match index_spec {
                                IndexSpec::DirectIndex(dir) => {
                                    bin.right =
                                        remap.remap_index(dir.value).at(&dir.location()).into()
                                }
                                IndexSpec::RangeIndex(from, to) => {
                                    bin.right = Expression::range(
                                        remap.remap_index(from.value).at(&from.location()),
                                        remap.remap_index(to.value).at(&to.location())
                                    )
                                    .at(&bin.right.location())
                                    .into()
                                }
                            }
                        }
                        let Ok(index_spec) = IndexSpec::try_from(&bin.right) else {
                            return;
                        };

                        match index_spec {
                            IndexSpec::RangeIndex(from, to) if from.value < to.value => {
                                // Now we explode out into a concatenate expression
                                let combined = from.coordinate.union(&to.coordinate);

                                let all_indices = (from.value..=to.value)
                                    .map(|x| {
                                        Expression::from(
                                            Expression::index(bin.left.clone(), x.at(&combined))
                                                .at(&bin.left.location())
                                        )
                                    })
                                    .reduce(|left, right| {
                                        Expression::concat(left, right).at(&bin.coordinate).into()
                                    });

                                if let Some(all_indices) = all_indices {
                                    *expr = all_indices
                                }
                            }
                            _ => {}
                        }
                    }
                    _ => {}
                }
            }
            Expression::Ternary(tern) => {
                self.normalize(&mut tern.condition, project);
                self.normalize(&mut tern.on_true, project);
                match &mut tern.on_false {
                    Some(v) => self.normalize(v, project),
                    None => {}
                }
            }
            _ => {}
        }
    }
}

pub fn ty_to_remap(ty: &SynthType) -> VectorRemap {
    match ty {
        SynthType::Base(_) => VectorRemap {
            orig_from: 0,
            new_from: 0
        },
        SynthType::Vector(v) => {
            let Ok(IndexSpec::RangeIndex(from, to)) = IndexSpec::try_from(&v.bounds) else {
                return VectorRemap {
                    orig_from: 0,
                    new_from: 0
                };
            };

            let new_from = (from.value - to.value).abs();
            VectorRemap {
                orig_from: from.value,
                new_from
            }
        }
        SynthType::Array(_) => unreachable!()
    }
}

pub fn remap_ty(ty: &mut SynthType, vr: VectorRemap) {
    match ty {
        SynthType::Vector(v) => {
            v.bounds = Expression::range(
                vr.new_from.at(&v.coordinate),
                (0 as IhdlNumber).at(&v.coordinate)
            )
            .at(&v.coordinate)
            .into()
        }
        _ => {}
    }
}

pub fn vector_normalize_module(module: &mut ModuleDeclaration, project: &mut Project) {
    let mut env = VectorEnvironment {
        parent: None,
        symbols: HashMap::new()
    };
    for stmt in &mut module.statements {
        for attr in &mut stmt.attrs {
            for arg in &mut attr.args {
                env.normalize(arg, project);
            }
        }
        match &mut stmt.original {
            ModuleStatement::PortStatement(ps) => {
                let vr = ty_to_remap(&ps.ty);
                env.symbols.insert(Rc::clone(&ps.name), vr);
                remap_ty(&mut ps.ty, vr);
            }
            ModuleStatement::SignalDeclaration(sd) => {
                let vr = ty_to_remap(&sd.ty);
                env.symbols.insert(Rc::clone(&sd.name), vr);
                remap_ty(&mut sd.ty, vr);
            }
            ModuleStatement::SignalInitialization(si) => {
                env.normalize(&mut si.init, project);
            }
            ModuleStatement::RoutingStatement(r) => {
                env.normalize(&mut r.left, project);
                env.normalize(&mut r.right, project);
            }
            ModuleStatement::EntityStatement(e) => {
                for conn in &mut e.connections {
                    env.normalize(&mut conn.connection, project);
                }
            }
            ModuleStatement::Process(p) => {
                match &mut p.sensitivity {
                    Some(sens) => env.normalize(sens, project),
                    None => {}
                }
                vector_normalize_process(p, project, &mut env);
            }
            _ => {}
        }
    }
}

pub fn vector_normalize_process(
    process: &mut Process,
    project: &mut Project,
    env: &VectorEnvironment
) {
    let mut env = VectorEnvironment {
        parent: Some(env),
        symbols: HashMap::new()
    };
    for stmt in &mut process.body {
        for attr in &mut stmt.attrs {
            for arg in &mut attr.args {
                env.normalize(arg, project);
            }
        }

        match &mut stmt.original {
            UnconditionalProcessStatement::Routing(r) => {
                env.normalize(&mut r.left, project);
                env.normalize(&mut r.right, project);
            }
            UnconditionalProcessStatement::RegisterDeclaration(rd) => {
                let vr = ty_to_remap(&rd.ty);
                env.symbols.insert(Rc::clone(&rd.name), vr);
                remap_ty(&mut rd.ty, vr);
            }
            UnconditionalProcessStatement::RegisterInitialization(ri) => {
                env.normalize(&mut ri.init, project);
            }
            UnconditionalProcessStatement::General(stmt) => {
                vector_normalize_process_statement(stmt, project, &mut env)
            }
        }
    }
}

pub fn vector_normalize_process_statement(
    stmt: &mut ProcessStatement,
    project: &mut Project,
    env: &mut VectorEnvironment
) {
    match stmt {
        ProcessStatement::VariableDeclaration(vd) => {
            let vr = ty_to_remap(&vd.ty);
            env.symbols.insert(Rc::clone(&vd.name), vr);
            remap_ty(&mut vd.ty, vr);
        }
        ProcessStatement::VariableInitialization(vi) => {
            env.normalize(&mut vi.init, project);
        }
        ProcessStatement::VariableAssignment(va) => {
            env.normalize(&mut va.left, project);
            env.normalize(&mut va.right, project);
        }
        ProcessStatement::RegisterAssignment(ra) => {
            env.normalize(&mut ra.left, project);
            env.normalize(&mut ra.right, project);
        }
        ProcessStatement::IfStatement(i) => {
            env.normalize(&mut i.condition, project);
            vector_normalize_block(&mut i.then, project, env);
            for (c, t) in &mut i.else_ifs {
                env.normalize(c, project);
                vector_normalize_block(t, project, env);
            }
            match &mut i.els {
                Some(els) => vector_normalize_block(els, project, env),
                None => {}
            }
        }
        ProcessStatement::MatchStatement(m) => {
            env.normalize(&mut m.condition, project);
            for arm in &mut m.arms {
                for c in &mut arm.conditions {
                    env.normalize(c, project);
                }
                vector_normalize_block(&mut arm.action, project, env);
            }
        }
        ProcessStatement::Block(b) => vector_normalize_block(b, project, env),
        _ => {}
    }
}

pub fn vector_normalize_block(block: &mut Block, project: &mut Project, env: &VectorEnvironment) {
    let mut env = VectorEnvironment {
        parent: Some(env),
        symbols: HashMap::new()
    };
    for stmt in &mut block.value {
        for attr in &mut stmt.attrs {
            for arg in &mut attr.args {
                env.normalize(arg, project);
            }
        }
        vector_normalize_process_statement(&mut stmt.original, project, &mut env);
    }
}
