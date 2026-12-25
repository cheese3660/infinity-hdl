use crate::{project::Project, utilities::IndexSpec};
use ihdl_common::{
    Coordinate,
    IhdlNumber,
    Locatable,
    Synthetic,
    ast::{
        Attributed,
        AttributedModuleStatement,
        AttributedUnconditionalProcessStatement,
        BinaryOperation,
        Block,
        Expression,
        ModuleDeclaration,
        ModuleStatement,
        Primary,
        Process,
        ProcessStatement,
        RegisterDeclarationData,
        RegisterInitializationData,
        RoutingData,
        SignalDeclarationData,
        SignalInitializationData,
        SynthType,
        UnconditionalProcessStatement,
        VariableAssignmentData,
        VariableDeclarationData,
        VariableInitializationData,
    },
    get_error,
};
use itertools::Itertools;
use logos::Source;
use smallvec::SmallVec;
use std::{collections::HashMap, rc::Rc};

// This is just going to be an array of symbols and their known array dimensions.
pub struct ArrayEnvironment<'a> {
    pub parent: Option<&'a ArrayEnvironment<'a>>,
    // Outside in for index order on the vec btw
    pub symbols: HashMap<Rc<str>, SmallVec<[u16; 4]>> /* Optimize for the common case of a
                                                       * small amount of dimensions, only allow
                                                       * up to a u16 per array dimension --
                                                       * anything bigger really needs to go
                                                       * into ram components once we add those
                                                       * to the builtin library as otherwise
                                                       * those files are going to get long */
}

fn arity_to_string(arity: &[u16]) -> String {
    let mut result = "[".to_string();
    for (i, a) in arity.iter().copied().enumerate() {
        result += a.to_string().as_str();
        if i != arity.len() - 1 {
            result += ",";
        }
    }
    result + "]"
}

enum IteratorOrTemplate {
    Iterator {
        name: Rc<str>,
        dimensions: Vec<IndexSpec>,
        remaining_dims: usize
    },
    Template {
        template: Expression,
        leaves: Vec<Rc<str>>
    }
}

impl ArrayEnvironment<'_> {
    pub fn get_sym_dimensions(&self, sym: &Rc<str>) -> Option<SmallVec<[u16; 4]>> {
        match self.symbols.get(sym) {
            None => match self.parent {
                Some(v) => v.get_sym_dimensions(sym),
                None => None
            },
            Some(v) => Some(v.clone())
        }
    }

    // We are going to replace any errored out indices with `no-connects` eventually
    pub fn simplify_index(
        &self,
        loc: &Coordinate,
        mut left: &Expression,
        index: &Expression,
        project: &mut Project
    ) -> Option<Expression> {
        // We need to first figure out our outside in indexing

        let mut indices = Vec::new();
        let Ok(first_spec) = IndexSpec::try_from(index) else {
            return None;
        };
        indices.push(first_spec);

        loop {
            match left {
                Expression::Primary(Primary::Identifier(ident)) => {
                    // Now this is where we have all the indices
                    let Some(dimensions) = self.get_sym_dimensions(ident) else {
                        return None;
                    };

                    indices.reverse();
                    if Some(dimensions.len()) != IndexSpec::rank(indices.as_slice()) {
                        return None;
                    }
                    let indices = IndexSpec::indices(indices.as_slice());

                    let mut s = ident.value.as_ref().to_string();
                    s += "__at";

                    let mut invalid = false;
                    for (i, dim) in dimensions.iter().cloned().enumerate() {
                        let (index, iloc) = indices[i].clone();
                        if index < 0 || index >= (dim as IhdlNumber) {
                            invalid = true;
                            get_error!(
                                iloc => "Array index out of bounds!",
                                iloc => error("Array index {index} out of bounds, expected [0,{dim})")
                            ).eprint(&mut project.cache).unwrap();
                        }
                        s += index.to_string().as_str();
                        if i != dimensions.len() - 1 {
                            s.push('_');
                        }
                    }
                    if invalid {
                        return Some(().at(loc).into());
                    }

                    return Some(project.parser_state.intern(&s).at(loc).into());
                }
                Expression::Binary(bin) => match &bin.op {
                    BinaryOperation::Index => {
                        left = &bin.left;

                        let Ok(next_spec) = IndexSpec::try_from(&bin.right) else {
                            return None;
                        };
                        indices.push(next_spec);
                    }
                    _ => return None
                },
                _ => return None
            }
        }
        None
    }

    // This is the pre-explosion simplification, it basically has 2 goals
    // to replace static references with name__at0_0 for example (using dunders because we should
    // warn on people writing identifiers with __ in a prior compilation at some point as we are
    // reserving those for internal identifiers :3
    //
    // NOTE: This currently won't handle stuff liek
    pub fn pre_explode_simplify(&self, expr: &mut Expression, project: &mut Project) {
        match expr {
            Expression::Primary(_) => { /* Do nothing here */ }
            Expression::Unary(un) => {
                self.pre_explode_simplify(&mut un.expr, project);
            }
            Expression::Binary(bin) => {
                // First we want to simplify all the relative left/right values
                self.pre_explode_simplify(&mut bin.left, project);
                self.pre_explode_simplify(&mut bin.right, project);
                let left_loc = bin.left.location();
                let right_loc = bin.right.location();
                match &bin.op {
                    BinaryOperation::Index => {
                        if let Some(replacement) =
                            self.simplify_index(&bin.coordinate, &bin.left, &bin.right, project)
                        {
                            *expr = replacement;
                        }
                    }
                    BinaryOperation::Equate | BinaryOperation::NotEquate => {
                        let is_neq = matches!(bin.op, BinaryOperation::NotEquate);
                        let left_arity = self.validate_array_arity(&bin.left, project);
                        let right_arity = self.validate_array_arity(&bin.right, project);
                        let (Some(left_arity), Some(right_arity)) = (left_arity, right_arity)
                        else {
                            *expr = ihdl_common::BitString::from_binary("0")
                                .at(&bin.coordinate)
                                .into();
                            return;
                        };
                        if left_arity != right_arity {
                            get_error!(
                                bin.coordinate => "Mismatched array arities for binary operation",
                                left_loc => error("This has array arity: {}", arity_to_string(left_arity.as_ref())),
                                right_loc => error("This has array arity: {}", arity_to_string(right_arity.as_ref()))
                            )
                                .eprint(&mut project.cache)
                                .unwrap();
                            *expr = ihdl_common::BitString::from_binary("0")
                                .at(&bin.coordinate)
                                .into();
                            return;
                        }
                        if !left_arity.is_empty() {
                            let left_exploded = self.explode_expr(&bin.left, project);
                            let right_exploded = self.explode_expr(&bin.right, project);
                            if left_exploded.is_none() || right_exploded.is_none() {
                                return;
                            }
                            let (mut left_exploded, mut right_exploded) =
                                (left_exploded.unwrap(), right_exploded.unwrap());

                            if let (Some(mut left_current), Some(mut right_current)) =
                                (left_exploded.next(), right_exploded.next())
                            {
                                for (next_left, next_right) in left_exploded.zip(right_exploded) {
                                    left_current = Expression::concat(left_current, next_left)
                                        .at(&left_loc)
                                        .into();
                                    right_current = Expression::concat(right_current, next_right)
                                        .at(&right_loc)
                                        .into();
                                }
                                *expr = if is_neq {
                                    Expression::not_equate(left_current, right_current)
                                } else {
                                    Expression::equate(left_current, right_current)
                                }
                                .at(&bin.coordinate)
                                .into();
                            } else {
                                let bit = if is_neq { "0" } else { "1" };
                                *expr = ihdl_common::BitString::from_binary(bit)
                                    .at(&bin.coordinate)
                                    .into();
                            }
                        }
                    }
                    _ => {}
                }
            }
            Expression::Ternary(tern) => {
                self.pre_explode_simplify(&mut tern.on_true, project);
                self.pre_explode_simplify(&mut tern.condition, project);
                if let Some(on_false) = &mut tern.on_false {
                    self.pre_explode_simplify(on_false, project);
                }
            }
            Expression::Cast(_) => { /* Casts are not being emitted any more at this point right now */
            }
        }
    }

    pub fn validate_array_arity(
        &self,
        expr: &Expression,
        project: &mut Project
    ) -> Option<SmallVec<[u16; 4]>> {
        match expr {
            Expression::Primary(Primary::Identifier(ident)) => {
                if let Some(dimensions) = self.get_sym_dimensions(ident) {
                    Some(dimensions)
                } else {
                    Some(SmallVec::new())
                }
            }
            Expression::Primary(_) => Some(SmallVec::new()),
            Expression::Unary(un) => {
                let orig = self.validate_array_arity(&un.expr, project);
                match orig {
                    Some(v) => {
                        if v.len() > 0 {
                            let orig_loc = un.expr.location();
                            get_error!(un.coordinate => "Attempting unary operation on array!", orig_loc => error("This has array arity {}", arity_to_string(v.as_ref()))).eprint(&mut project.cache).unwrap();
                            None
                        } else {
                            Some(v)
                        }
                    }
                    None => None
                }
            }
            Expression::Binary(bin) => {
                let left_arity = self.validate_array_arity(&bin.left, project);
                let right_arity = self.validate_array_arity(&bin.right, project);
                let Some(left_arity) = left_arity else {
                    return None;
                };
                let Some(right_arity) = right_arity else {
                    return None;
                };
                let left_loc = bin.left.location();
                let right_loc = bin.right.location();
                match &bin.op {
                    BinaryOperation::Index => match &bin.right {
                        Expression::Primary(Primary::Number(num)) => {
                            if left_arity.len() == 0 {
                                return Some(left_arity);
                            }
                            if num.value < 0 || num.value >= (left_arity[0] as IhdlNumber) {
                                get_error!(num.coordinate => "Index out of range", num.coordinate => error("Index {num} out of range"), left_loc => note("This has array arity: {}", arity_to_string(left_arity.as_ref()))).eprint(&mut project.cache).unwrap();
                                return None;
                            }
                            Some(SmallVec::from_slice(&left_arity[1..]))
                        }
                        Expression::Binary(bin2) => match &bin2.op {
                            BinaryOperation::Range => {
                                if left_arity.len() == 0 {
                                    return Some(left_arity);
                                }
                                let (
                                    Expression::Primary(Primary::Number(from)),
                                    Expression::Primary(Primary::Number(downto))
                                ) = (&bin2.left, &bin2.right)
                                else {
                                    get_error!(bin2.coordinate => "Invalid index expression!", bin2.coordinate => error("Invalid index expression, both sides of a range must be known integer values")).eprint(&mut project.cache).unwrap();
                                    return None;
                                };

                                if from.value < 0 || from.value >= (left_arity[0] as IhdlNumber) {
                                    let left_loc = bin.left.location();
                                    get_error!(from.coordinate => "Index out of range", from.coordinate => error("Index {from} out of range"), left_loc => note("This has array arity: {}", arity_to_string(left_arity.as_ref()))).eprint(&mut project.cache).unwrap();
                                    return None;
                                }

                                if downto.value < 0 || downto.value >= (left_arity[0] as IhdlNumber)
                                {
                                    let left_loc = bin.left.location();
                                    get_error!(downto.coordinate => "Index out of range", downto.coordinate => error("Index {downto} out of range"), left_loc => note("This has array arity: {}", arity_to_string(left_arity.as_ref()))).eprint(&mut project.cache).unwrap();
                                    return None;
                                }

                                let mut cloned = left_arity.clone();
                                cloned[0] = ((from.value - downto.value).abs() + 1) as u16;
                                Some(cloned)
                            }
                            _ => {
                                get_error!(
                                    bin2.coordinate => "Invalid index expression!",
                                    bin2.coordinate => error("Invalid index expression, only known integer literals and ranges can be used to index!")
                                ).eprint(&mut project.cache).unwrap();
                                None
                            }
                        },
                        _ => {
                            get_error!(
                                    bin.coordinate => "Invalid index expression!",
                                    bin.coordinate => error("Invalid index expression, only known integer literals and ranges can be used to index!")
                                ).eprint(&mut project.cache).unwrap();
                            None
                        }
                    },
                    BinaryOperation::Equate | BinaryOperation::NotEquate => {
                        if left_arity != right_arity {
                            get_error!(bin.coordinate => "Mismatched array arities for (in)equality", left_loc => error("This has array arity: {}", arity_to_string(left_arity.as_ref())), right_loc => error("This has array arity: {}", arity_to_string(right_arity.as_ref()))).eprint(&mut project.cache).unwrap();
                            None
                        } else {
                            Some(SmallVec::new())
                        }
                    }
                    _ => {
                        // We assert the 2 arities are equal here
                        if left_arity.len() > 0 || right_arity.len() > 0 {
                            get_error!(bin.coordinate => "Attempting binary operation (other than equality/inequality) between 2 arrays", left_loc => error("This has array arity: {}", arity_to_string(left_arity.as_ref())), right_loc => error("This has array arity: {}", arity_to_string(right_arity.as_ref()))).eprint(&mut project.cache).unwrap();
                            None
                        } else {
                            Some(SmallVec::new())
                        }
                    }
                }
            }
            Expression::Ternary(tern) => {
                let true_arity = self.validate_array_arity(&tern.on_true, project);
                if true_arity.is_none() {
                    return None;
                }
                let true_arity = true_arity.unwrap();
                if true_arity.len() > 0 {
                    let true_loc = tern.on_true.location();
                    get_error!(tern.coordinate => "Attempting to do a ternary operation over arrays", true_loc => error("This has array arity: {}", arity_to_string(true_arity.as_ref()))).eprint(&mut project.cache).unwrap();
                    return None;
                };
                match &tern.on_false {
                    Some(on_false) => {
                        let false_arity = self.validate_array_arity(&on_false, project);
                        if false_arity.is_none() {
                            return None;
                        }
                        let false_arity = false_arity.unwrap();
                        if false_arity.len() > 0 {
                            let false_loc = on_false.location();
                            get_error!(tern.coordinate => "Attempting to do a ternary operation over arrays", false_loc => error("This has array arity: {}", arity_to_string(false_arity.as_ref()))).eprint(&mut project.cache).unwrap();
                            None
                        } else {
                            Some(false_arity)
                        }
                    }
                    None => Some(true_arity)
                }
            }
            Expression::Cast(_) => None
        }
    }

    // How do we do this?
    // primary is our leaf node, everything else gets rejected, and everything has been validated
    // up until this point
    // meaning we go down to our primary, and we go upwards, and once we are at our uppermost point

    fn create_leaves(
        &self,
        name: &Rc<str>,
        // Inside out
        indices: &[IndexSpec],
        project: &mut Project
    ) -> Option<Vec<Rc<str>>> {
        let dims = self.get_sym_dimensions(name).unwrap();

        let mut dim_indices: Vec<Vec<usize>> = dims
            .iter()
            .map(|&len| (0..len as usize).collect())
            .collect();

        let mut cur_dim = 0;
        let mut invalid = false;

        for spec in indices {
            if cur_dim >= dims.len() {
                break;
            }
            let available = dim_indices[cur_dim].len() as IhdlNumber;
            match spec {
                IndexSpec::RangeIndex(from, to) => {
                    if from.value < 0 || from.value >= available {
                        invalid = true;
                        get_error!(
                        from.coordinate => "Array slice bound out of range!",
                        from.coordinate => error("Slice start {} out of bounds, expected [0,{})", from.value, available)
                    )
                            .eprint(&mut project.cache)
                            .unwrap();
                    }
                    if to.value < 0 || to.value >= available {
                        invalid = true;
                        get_error!(
                        to.coordinate => "Array slice bound out of range!",
                        to.coordinate => error("Slice end {} out of bounds, expected [0,{})", to.value, available)
                    )
                            .eprint(&mut project.cache)
                            .unwrap();
                    }
                    if !invalid {
                        let f = from.value as usize;
                        let t = to.value as usize;
                        dim_indices[cur_dim] = if f <= t {
                            dim_indices[cur_dim][f..=t].to_vec()
                        } else {
                            (t..=f).rev().map(|idx| dim_indices[cur_dim][idx]).collect()
                        };
                    }
                }

                IndexSpec::DirectIndex(i) => {
                    if i.value < 0 || i.value >= available {
                        invalid = true;
                        get_error!(
                        i.coordinate => "Array index out of bounds!",
                        i.coordinate => error("Array index {} out of bounds, expected [0,{})", i.value, available)
                    )
                            .eprint(&mut project.cache)
                            .unwrap();
                    }
                    if !invalid {
                        let chosen = dim_indices[cur_dim][i.value as usize];
                        dim_indices[cur_dim] = vec![chosen];
                    }
                    cur_dim += 1;
                }
            }
        }

        if invalid {
            return None;
        }
        let mut leaves = Vec::new();
        let mut prefix = format!("{name}__at");
        cartesian_product(&dim_indices, 0, &mut prefix, &mut leaves, project);
        leaves.reverse();
        Some(leaves)
    }
    fn dive_expr(&self, expr: &Expression, project: &mut Project) -> Option<IteratorOrTemplate> {
        match expr {
            Expression::Primary(Primary::Identifier(i)) => match self.get_sym_dimensions(i) {
                Some(dims) => Some(IteratorOrTemplate::Iterator {
                    name: Rc::clone(&i.value),
                    dimensions: vec![],
                    remaining_dims: dims.len()
                }),
                None => None
            },
            Expression::Binary(bin) => match &bin.op {
                BinaryOperation::Index => {
                    let left_dive = self.dive_expr(&bin.left, project)?;
                    match left_dive {
                        IteratorOrTemplate::Iterator {
                            name,
                            mut dimensions,
                            mut remaining_dims
                        } => {
                            let spec = IndexSpec::try_from(&bin.right).ok()?;
                            match &spec {
                                IndexSpec::DirectIndex(_) => remaining_dims -= 1,
                                IndexSpec::RangeIndex(_, _) => {}
                            }
                            dimensions.push(spec);
                            if remaining_dims == 0 {
                                let leaves = self.create_leaves(&name, &dimensions, project)?;
                                Some(IteratorOrTemplate::Template {
                                    template: project
                                        .parser_state
                                        .intern("__array_leaf__")
                                        .at(&bin.coordinate)
                                        .into(),
                                    leaves
                                })
                            } else {
                                Some(IteratorOrTemplate::Iterator {
                                    name,
                                    dimensions,
                                    remaining_dims
                                })
                            }
                        }
                        IteratorOrTemplate::Template { template, leaves } => {
                            let new = Expression::index(template, bin.right.clone())
                                .at(&expr.location())
                                .into();
                            Some(IteratorOrTemplate::Template {
                                template: new,
                                leaves
                            })
                        }
                    }
                }
                _ => None
            },
            _ => None
        }
    }

    pub fn explode_expr(&self, expr: &Expression, project: &mut Project) -> Option<ArrayIterator> {
        match self.dive_expr(expr, project) {
            Some(spec) => match spec {
                IteratorOrTemplate::Iterator {
                    name,
                    dimensions,
                    remaining_dims
                } => {
                    let leaves = self.create_leaves(&name, &dimensions, project)?;
                    Some(ArrayIterator {
                        terms: leaves,
                        template: project
                            .parser_state
                            .intern("__array_leaf__")
                            .at(&expr.location())
                            .into()
                    })
                }
                IteratorOrTemplate::Template { template, leaves } => Some(ArrayIterator {
                    terms: leaves,
                    template
                })
            },
            None => None
        }
    }
}

// BTW -- what operations should we actually allow between 2 arrays?
//
// All of them, and from there we create an iterator for the expressions on both sides vis-a-vis
//
// Routing and what not

pub struct ArrayIterator {
    // How will this work, we will use special AST IDENT nodes for __0, __1, __2, __3,
    // __arr_3 etc... to build up an entire expression

    // These are the dimensions of the array that is being iterated here
    // pub dimensions: SmallVec<[u16; 4]>,

    // Then these are each of the stacks to be popped for the array iteration
    pub terms: Vec<Rc<str>>,

    // Then this is the template for the iterator
    pub template: Expression
}

fn interpolate_expression(template: &mut Expression, term: &Rc<str>) {
    match template {
        Expression::Primary(Primary::Identifier(i)) => {
            if i.as_ref() == "__array_leaf__"
            // In case somebody does something very stupid
            {
                i.value = Rc::clone(term);
            }
        }
        Expression::Primary(_) => {
            // Do nothing in this case as it's already as simple as possible
        }
        Expression::Unary(un) => interpolate_expression(&mut un.expr, term),
        Expression::Binary(bin) => {
            interpolate_expression(&mut bin.left, term);
            interpolate_expression(&mut bin.right, term);
        }
        Expression::Ternary(tern) => {
            interpolate_expression(&mut tern.on_true, term);
            interpolate_expression(&mut tern.condition, term);
            if let Some(on_false) = &mut tern.on_false {
                interpolate_expression(on_false, term);
            }
        }
        Expression::Cast(_) => { /* Casts should not be emitted at this point */ }
    }
}

impl Iterator for ArrayIterator {
    type Item = Expression;

    fn next(&mut self) -> Option<Self::Item> {
        let cur_term = self.terms.pop()?;
        let mut copy = self.template.clone();
        interpolate_expression(&mut copy, &cur_term);
        Some(copy)
    }
}

fn cartesian_product(
    dim_indices: &[Vec<usize>],
    depth: usize,
    buf: &mut String,
    out: &mut Vec<Rc<str>>,
    project: &mut Project
) {
    if depth == dim_indices.len() {
        out.push(project.parser_state.intern(buf));
        return;
    }

    let saved_len = buf.len();
    for &idx in &dim_indices[depth] {
        if depth > 0 {
            buf.push('_');
        }
        buf.push_str(&idx.to_string());
        cartesian_product(&dim_indices, depth + 1, buf, out, project);
        buf.truncate(saved_len);
    }
}

fn ty_arity(ty: &SynthType, project: &mut Project) -> SmallVec<[u16; 4]> {
    match ty {
        SynthType::Base(_) => SmallVec::new(),
        SynthType::Vector(_) => SmallVec::new(),
        SynthType::Array(a) => {
            let base = ty_arity(&a.base, project);
            match &a.length {
                Expression::Primary(Primary::Number(number)) => {
                    if let Ok(len) = u16::try_from(number.value) {
                        let mut next = SmallVec::new();
                        next.push(len);
                        next.extend(base);
                        next
                    } else {
                        get_error!(number.coordinate => "Array length out of bounds", number.coordinate => error("Array length {number} out of bounds, it must be in [0,65535]")).eprint(&mut project.cache).unwrap();
                        SmallVec::new()
                    }
                }
                _ => {
                    let len_loc = a.length.location();
                    get_error!(
                        a.coordinate => "Unknown length",
                        len_loc => error("This is not compile time known, array lengths must be compile time known.")
                    ).eprint(&mut project.cache).unwrap();
                    SmallVec::new()
                }
            }
        }
    }
}

fn base_most_ty(ty: &SynthType) -> SynthType {
    match ty {
        SynthType::Array(a) => base_most_ty(&a.base),
        _ => ty.clone()
    }
}

fn explode_definition_names(name: &Rc<str>, arity: &[u16], project: &mut Project) -> Vec<Rc<str>> {
    if arity.is_empty() {
        return vec![Rc::clone(name)];
    }
    let dim_indices: Vec<Vec<usize>> = arity
        .iter()
        .map(|&len| (0..len as usize).collect())
        .collect();
    let mut leaves = Vec::new();
    let mut prefix = format!("{name}__at");
    cartesian_product(&dim_indices, 0, &mut prefix, &mut leaves, project);
    leaves
}

pub fn explode_module(module: &mut ModuleDeclaration, project: &mut Project) {
    let mut environment = ArrayEnvironment {
        parent: None,
        symbols: Default::default()
    };
    module.statements = module
        .statements
        .iter()
        .flat_map(|x| explode_module_statement(x, project, &mut environment))
        .collect();
}

pub fn explode_module_statement(
    stmt: &AttributedModuleStatement,
    project: &mut Project,
    env: &mut ArrayEnvironment
) -> Vec<AttributedModuleStatement> {
    let Attributed { original, attrs } = stmt;

    let mut result: Vec<ModuleStatement> = Vec::new();

    match original {
        ModuleStatement::PortStatement(ps) => {
            let port_arity = ty_arity(&ps.ty, project);
            if !port_arity.is_empty() {
                get_error!(
                    ps.coordinate => "Port arrays are not supported yet!",
                    ps.ty.location() => error("Port arrays are not supported yet!")
                )
                .eprint(&mut project.cache)
                .unwrap();
            } else {
                result.push(ModuleStatement::PortStatement(ps.clone()));
            }
        }
        ModuleStatement::SignalDeclaration(sd) => {
            let arity = ty_arity(&sd.ty, project);
            if arity.is_empty() {
                result.push(original.clone())
            } else {
                env.symbols.insert(Rc::clone(&sd.name.value), arity.clone());
                let names = explode_definition_names(&sd.name.value, &arity, project);
                let base = base_most_ty(&sd.ty);
                for name in names {
                    result.push(
                        SignalDeclarationData::new(name.at(&sd.name.coordinate), base.clone())
                            .at(&sd.coordinate)
                            .into()
                    )
                }
            }
        }
        ModuleStatement::SignalInitialization(si) => {
            let mut clone = si.clone();
            env.pre_explode_simplify(&mut clone.init, project);
            let arity = env.validate_array_arity(&clone.init, project);
            match arity {
                Some(arity) => {
                    if arity.is_empty() {
                        result.push(clone.into());
                    } else {
                        env.symbols.insert(Rc::clone(&si.name.value), arity.clone());
                        let names = explode_definition_names(&si.name.value, &arity, project);
                        let explosion = env.explode_expr(&clone.init, project);
                        match explosion {
                            Some(exp) => {
                                for (name, init) in names.into_iter().zip(exp) {
                                    result.push(
                                        SignalInitializationData::new(
                                            name.at(&si.name.coordinate),
                                            init
                                        )
                                        .at(&si.coordinate)
                                        .into()
                                    )
                                }
                            }
                            None => { /* We drop this here */ }
                        }
                    }
                }
                None => { /* We don't explode this */ }
            }
        }
        ModuleStatement::RoutingStatement(route) => {
            let mut clone = route.clone();
            env.pre_explode_simplify(&mut clone.left, project);
            env.pre_explode_simplify(&mut clone.right, project);
            let left_arity = env.validate_array_arity(&clone.left, project);
            let right_arity = env.validate_array_arity(&clone.right, project);
            if let (Some(left_arity), Some(right_arity)) = (left_arity, right_arity) {
                if left_arity == right_arity {
                    if left_arity.is_empty() {
                        result.push(clone.into());
                    } else {
                        let left_explode = env.explode_expr(&clone.left, project);
                        let right_explode = env.explode_expr(&clone.right, project);
                        if let (Some(left_explode), Some(right_explode)) =
                            (left_explode, right_explode)
                        {
                            for (left, right) in left_explode.zip(right_explode) {
                                result.push(
                                    RoutingData::new(left, right).at(&route.coordinate).into()
                                )
                            }
                        }
                    }
                } else {
                    get_error!(route.coordinate => "Mismatched arity on routing array",
                        route.left.location() => error("This has array arity: {}", arity_to_string(&left_arity)),
                        route.right.location() => error("This has array arity: {}", arity_to_string(&right_arity))).eprint(&mut project.cache).unwrap();
                }
            }
        }
        ModuleStatement::EntityStatement(es) => {
            let mut clone = es.clone();

            for connection in &mut clone.connections {
                env.pre_explode_simplify(&mut connection.connection, project);
                let connection_arity = env.validate_array_arity(&connection.connection, project);
                if let Some(connection_arity) = connection_arity
                    && connection_arity.len() > 0
                {
                    get_error!(
                        connection.coordinate => "Array connections are not yet supported!",
                        connection.connection.location() => error("This has array arity: {}", arity_to_string(&connection_arity))
                    ).eprint(&mut project.cache).unwrap();
                    return vec![];
                }
            }

            result.push(clone.into());
        }
        ModuleStatement::Process(ps) => result.push(explode_process(ps, project, env).into()),
        _ => result.push(original.clone())
    }

    result
        .into_iter()
        .map(|original| Attributed {
            original,
            attrs: attrs.clone()
        })
        .collect()
}

pub fn explode_process(
    process: &Process,
    project: &mut Project,
    env: &mut ArrayEnvironment
) -> Process {
    let mut clone = process.clone();
    match &mut clone.sensitivity {
        Some(sensitivity) => env.pre_explode_simplify(sensitivity, project),
        None => {}
    }

    let mut new_env = ArrayEnvironment {
        parent: Some(env),
        symbols: HashMap::new()
    };

    clone.body = clone
        .body
        .iter()
        .flat_map(|x| explode_unconditional_process_statement(x, project, &mut new_env))
        .collect();

    clone
}

pub fn explode_unconditional_process_statement(
    stmt: &AttributedUnconditionalProcessStatement,
    project: &mut Project,
    env: &mut ArrayEnvironment
) -> Vec<AttributedUnconditionalProcessStatement> {
    let Attributed { original, attrs } = stmt;

    let mut result: Vec<UnconditionalProcessStatement> = Vec::new();

    match original {
        UnconditionalProcessStatement::Routing(route) => {
            let mut clone = route.clone();
            env.pre_explode_simplify(&mut clone.left, project);
            env.pre_explode_simplify(&mut clone.right, project);
            let left_arity = env.validate_array_arity(&clone.left, project);
            let right_arity = env.validate_array_arity(&clone.right, project);
            if let (Some(left_arity), Some(right_arity)) = (left_arity, right_arity) {
                if left_arity == right_arity {
                    if left_arity.is_empty() {
                        result.push(clone.into());
                    } else {
                        let left_explode = env.explode_expr(&clone.left, project);
                        let right_explode = env.explode_expr(&clone.right, project);
                        if let (Some(left_explode), Some(right_explode)) =
                            (left_explode, right_explode)
                        {
                            for (left, right) in left_explode.zip(right_explode) {
                                result.push(
                                    RoutingData::new(left, right).at(&route.coordinate).into()
                                )
                            }
                        }
                    }
                } else {
                    get_error!(route.coordinate => "Mismatched arity on routing array",
                        route.left.location() => error("This has array arity: {}", arity_to_string(&left_arity)),
                        route.right.location() => error("This has array arity: {}", arity_to_string(&right_arity))).eprint(&mut project.cache).unwrap();
                }
            }
        }
        UnconditionalProcessStatement::RegisterDeclaration(rd) => {
            let arity = ty_arity(&rd.ty, project);
            if arity.is_empty() {
                result.push(original.clone())
            } else {
                env.symbols.insert(Rc::clone(&rd.name.value), arity.clone());
                let names = explode_definition_names(&rd.name.value, &arity, project);
                let base = base_most_ty(&rd.ty);
                for name in names {
                    result.push(
                        RegisterDeclarationData::new(name.at(&rd.name.coordinate), base.clone())
                            .at(&rd.coordinate)
                            .into()
                    )
                }
            }
        }
        UnconditionalProcessStatement::RegisterInitialization(ri) => {
            let mut clone = ri.clone();
            env.pre_explode_simplify(&mut clone.init, project);
            let arity = env.validate_array_arity(&clone.init, project);
            match arity {
                Some(arity) => {
                    if arity.is_empty() {
                        result.push(clone.into());
                    } else {
                        env.symbols.insert(Rc::clone(&ri.name.value), arity.clone());
                        let names = explode_definition_names(&ri.name.value, &arity, project);
                        let explosion = env.explode_expr(&clone.init, project);
                        match explosion {
                            Some(exp) => {
                                for (name, init) in names.into_iter().zip(exp) {
                                    result.push(
                                        RegisterInitializationData::new(
                                            name.at(&ri.name.coordinate),
                                            init
                                        )
                                        .at(&ri.coordinate)
                                        .into()
                                    )
                                }
                            }
                            None => { /* We drop this here */ }
                        }
                    }
                }
                None => { /* We don't explode this */ }
            }
        }
        UnconditionalProcessStatement::General(g) => result.extend(
            explode_process_statement(g, project, env)
                .into_iter()
                .map(|x| x.into())
        )
    }

    result
        .into_iter()
        .map(|original| Attributed {
            original,
            attrs: attrs.clone()
        })
        .collect()
}

pub fn explode_process_statement(
    stmt: &ProcessStatement,
    project: &mut Project,
    env: &mut ArrayEnvironment
) -> Vec<ProcessStatement> {
    let mut result: Vec<ProcessStatement> = Vec::new();

    match stmt {
        ProcessStatement::VariableDeclaration(vd) => {
            let arity = ty_arity(&vd.ty, project);
            if arity.is_empty() {
                result.push(stmt.clone())
            } else {
                env.symbols.insert(Rc::clone(&vd.name.value), arity.clone());
                let names = explode_definition_names(&vd.name.value, &arity, project);
                let base = base_most_ty(&vd.ty);
                for name in names {
                    result.push(
                        VariableDeclarationData::new(name.at(&vd.name.coordinate), base.clone())
                            .at(&vd.coordinate)
                            .into()
                    )
                }
            }
        }
        ProcessStatement::VariableInitialization(vi) => {
            let mut clone = vi.clone();
            env.pre_explode_simplify(&mut clone.init, project);
            let arity = env.validate_array_arity(&clone.init, project);
            match arity {
                Some(arity) => {
                    if arity.is_empty() {
                        result.push(clone.into());
                    } else {
                        env.symbols.insert(Rc::clone(&vi.name.value), arity.clone());
                        let names = explode_definition_names(&vi.name.value, &arity, project);
                        let explosion = env.explode_expr(&clone.init, project);
                        match explosion {
                            Some(exp) => {
                                for (name, init) in names.into_iter().zip(exp) {
                                    result.push(
                                        VariableInitializationData::new(
                                            name.at(&vi.name.coordinate),
                                            init
                                        )
                                        .at(&vi.coordinate)
                                        .into()
                                    )
                                }
                            }
                            None => { /* We drop this here */ }
                        }
                    }
                }
                None => { /* We don't explode this */ }
            }
        }
        ProcessStatement::VariableAssignment(va) => {
            let mut clone = va.clone();
            env.pre_explode_simplify(&mut clone.left, project);
            env.pre_explode_simplify(&mut clone.right, project);
            let left_arity = env.validate_array_arity(&clone.left, project);
            let right_arity = env.validate_array_arity(&clone.right, project);
            if let (Some(left_arity), Some(right_arity)) = (left_arity, right_arity) {
                if left_arity == right_arity {
                    if left_arity.is_empty() {
                        result.push(clone.into());
                    } else {
                        let left_explode = env.explode_expr(&clone.left, project);
                        let right_explode = env.explode_expr(&clone.right, project);
                        if let (Some(left_explode), Some(right_explode)) =
                            (left_explode, right_explode)
                        {
                            for (left, right) in left_explode.zip(right_explode) {
                                result.push(
                                    VariableAssignmentData::new(left, right)
                                        .at(&va.coordinate)
                                        .into()
                                )
                            }
                        }
                    }
                } else {
                    get_error!(va.coordinate => "Mismatched arity on variable assignment array",
                        va.left.location() => error("This has array arity: {}", arity_to_string(&left_arity)),
                        va.right.location() => error("This has array arity: {}", arity_to_string(&right_arity))).eprint(&mut project.cache).unwrap();
                }
            }
        }
        ProcessStatement::RegisterAssignment(ra) => {
            let mut clone = ra.clone();
            env.pre_explode_simplify(&mut clone.left, project);
            env.pre_explode_simplify(&mut clone.right, project);
            let left_arity = env.validate_array_arity(&clone.left, project);
            let right_arity = env.validate_array_arity(&clone.right, project);
            if let (Some(left_arity), Some(right_arity)) = (left_arity, right_arity) {
                if left_arity == right_arity {
                    if left_arity.is_empty() {
                        result.push(clone.into());
                    } else {
                        let left_explode = env.explode_expr(&clone.left, project);
                        let right_explode = env.explode_expr(&clone.right, project);
                        if let (Some(left_explode), Some(right_explode)) =
                            (left_explode, right_explode)
                        {
                            for (left, right) in left_explode.zip(right_explode) {
                                result.push(
                                    VariableAssignmentData::new(left, right)
                                        .at(&ra.coordinate)
                                        .into()
                                )
                            }
                        }
                    }
                } else {
                    get_error!(ra.coordinate => "Mismatched arity on register assignment array",
                        ra.left.location() => error("This has array arity: {}", arity_to_string(&left_arity)),
                        ra.right.location() => error("This has array arity: {}", arity_to_string(&right_arity))).eprint(&mut project.cache).unwrap();
                }
            }
        }
        ProcessStatement::IfStatement(i) => {
            let mut clone = i.clone();
            env.pre_explode_simplify(&mut clone.condition, project);
            clone.then = explode_block(&clone.then, project, env);
            for (con, then) in clone.else_ifs.iter_mut() {
                env.pre_explode_simplify(con, project);
                *then = explode_block(then, project, env);
            }
            if let Some(els) = &mut clone.els {
                *els = explode_block(&els, project, env);
            }
            result.push(clone.into());
        }
        ProcessStatement::MatchStatement(ms) => {
            let mut clone = ms.clone();
            env.pre_explode_simplify(&mut clone.condition, project);
            for arm in clone.arms.iter_mut() {
                for cond in arm.conditions.iter_mut() {
                    env.pre_explode_simplify(cond, project);
                }
                arm.action = explode_block(&arm.action, project, env);
            }
            result.push(clone.into());
        }
        ProcessStatement::ForLoop(_) => { /* For loops have been unrolled by this point so just skip them */
        }
        ProcessStatement::Block(b) => result.push(explode_block(b, project, env).into()),
        _ => result.push(stmt.clone())
    }

    result
}

pub fn explode_block(block: &Block, project: &mut Project, env: &mut ArrayEnvironment) -> Block {
    let mut v = Vec::new();
    let mut child_env = ArrayEnvironment {
        parent: Some(env),
        symbols: Default::default()
    };

    for stmt in block.value.iter() {
        let Attributed { original, attrs } = stmt;

        for result in explode_process_statement(original, project, &mut child_env) {
            v.push(Attributed {
                original: result,
                attrs: attrs.clone()
            });
        }
    }

    v.at(&block.coordinate)
}
