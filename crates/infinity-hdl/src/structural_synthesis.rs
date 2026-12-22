// This is the final core of our entire pipeline, once we have gotten to this point, almost any
// weird thing should have been either normalized out or elaborated, and we are now left with
// essentially a bunch of syntactic sugared expressions and as normalized processes as possible
// and we are going to lower these both in the *exact* same step, as some of the logic for them
// needs to be done in tandem
//
// this cannot be implemented as a single forward pass unlike literally everything else
// because at the root level, for selection purposes we need to know for example whether certain
// signals are backdrive-able or if they should have their own buffer on them
//
// The rules for this that backdrive-able ones are signals that have a single reader in the place
// that is being back-driven, are not connected directly to any module input/output ports, and are
// either driven from a constant signal or a multinet compatible port on an instance (we can easily
// know this when our custom keywords are being used, but this will need to have information on all
// available modules and generic modules as well
//
// So then the basic pass on the global level (and that will be repeated in each procedural level)
// is to get every single signal and put the following information into a hashmap (signal,
// back-drive-capable)
//
// Note a signal being routed/aliased counts as a read of both sides of the aliasing - and if that
// makes either back-drive-incapable, then both get counted as back drive incapable
//
// First things now though will be to do a quick pass before this to get each modules port
// back-drive ability
//
// Which is now in a project
//
// So now we need to define all the "signals" what they are aliases of -- isn't this the same
// kind of lowering that was being done before
//
// to be *quite* honest, we can just overcorrect here like badly.

use crate::{
    module::GeneratedModule,
    project::Project,
    utilities::{CompileTimeValue, IndexSpec, ty_width},
};
use chumsky::container::Container;
use ihdl_common::{
    BitString,
    Coordinate,
    IhdlNumber,
    Locatable,
    Synthetic,
    ast::{
        Attribute,
        Attributed,
        AttributedModuleStatement,
        BinaryOp,
        BinaryOperation,
        Connection,
        ConnectionData,
        ConnectionType,
        EntityStatementData,
        Expression,
        Ident,
        ImportStatementData,
        ModuleDeclaration,
        ModuleStatement,
        Primary,
        RoutingData,
        SignalDeclarationData,
        SignalInitializationData,
        Ternary,
        UnaryOp,
        UnaryOperation,
    },
    get_error,
    utility::of_width,
};
use std::{collections::HashMap, rc::Rc};

pub struct ModuleGenerationContext<'a> {
    // The module generation context holds the project for now
    pub project: &'a mut Project,
    pub signals: Vec<HashMap<Rc<str>, u16>>, // Signals and their widths, in scoped format
    pub imports: HashMap<Rc<str>, (Rc<str>, Coordinate)>, /* A reversed list of imports from
                                              * paths to their in module names,
                                              * plus where the import first comes
                                              * from */
    pub templates: HashMap<Rc<str>, Rc<str>>, // This is the reverse map for imports
    pub statements: Vec<AttributedModuleStatement>, /* A list of statements that are being
                                               * output (sans imports which will be all
                                               * put at the top) */
    pub next_entity: HashMap<Rc<str>, usize>, // The RC is the entity prefix
    pub next_signal: HashMap<Rc<str>, usize>  // The RC is the signal prefix
}

fn common_width(w1: Option<u16>, w2: Option<u16>, default: Option<u16>) -> Option<u16> {
    match (w1, w2) {
        (Some(w1), Some(w2)) => Some(w1.min(w2)),
        (Some(w1), None) => Some(w1),
        (None, Some(w2)) => Some(w2),
        (None, None) => default
    }
}

fn no_connect(loc: &Coordinate) -> Expression {
    ().at(loc).into()
}

fn prefix_cat(prefix: &Rc<str>, cat: &'static str) -> Rc<str> {
    if prefix.is_empty() {
        Rc::from(cat)
    } else {
        Rc::from(format!("{}{}", prefix, cat))
    }
}

impl<'a> ModuleGenerationContext<'a> {
    pub fn new(project: &'a mut Project) -> Self {
        Self {
            project,
            signals: vec![HashMap::new()],
            imports: Default::default(),
            templates: Default::default(),
            statements: vec![],
            next_entity: Default::default(),
            next_signal: Default::default()
        }
    }
    pub fn import(&mut self, path: &Rc<str>, from: &Coordinate) -> Rc<str> {
        if self.imports.contains_key(path) {
            Rc::clone(&self.imports[path].0)
        } else {
            let imported_name = self
                .project
                .parser_state
                .intern(&path.as_ref().replace(".", "_"));
            self.add_import(path.clone(), imported_name.clone(), from);
            imported_name
        }
    }

    pub fn add_import(&mut self, path: Rc<str>, template: Rc<str>, from: &Coordinate) {
        self.imports
            .insert(path.clone(), (template.clone(), from.clone()));
        self.templates.insert(template, path);
    }
    pub fn get_entity(&mut self, prefix: Rc<str>) -> Rc<str> {
        let index = self
            .next_entity
            .entry(prefix.clone())
            .and_modify(|x| *x += 1)
            .or_insert(0)
            .clone();
        self.project
            .parser_state
            .intern(&format!("{prefix}__{index}"))
    }

    pub fn get_signal(&mut self, prefix: &Rc<str>, len: u16) -> Rc<str> {
        let index = self
            .next_signal
            .entry(prefix.clone())
            .and_modify(|x| *x += 1)
            .or_insert(0)
            .clone();
        let result = self
            .project
            .parser_state
            .intern(&format!("{prefix}__{index}"));
        self.register_signal(Rc::clone(&result), len);
        result
    }

    pub fn enter_scope(&mut self) {
        self.signals.push(HashMap::new());
    }

    pub fn leave_scope(&mut self) {
        assert!(self.signals.len() > 1);
        self.signals.pop();
    }

    pub fn register_signal(&mut self, signal: Rc<str>, len: u16) {
        assert!(self.signals.len() > 0);
        let top = self.signals.len() - 1;
        self.signals[top].insert(Rc::clone(&signal), len);
    }

    pub fn lookup_signal(&self, signal: &Rc<str>) -> Option<u16> {
        for i in (0..self.signals.len()).rev() {
            match self.signals[i].get(signal) {
                Some(result) => return Some(*result),
                None => continue
            }
        }
        None
    }

    // We really need an expression width primitive with a passed in target width like how
    // the structural lowerer does it -- meaning we need to be able to get port specs depending on
    // builtins or other user defined modules ... fuck

    pub fn expr_width(&self, expr: &Expression, target_width: Option<u16>) -> Option<u16> {
        match expr {
            Expression::Primary(p) => match p {
                Primary::Identifier(i) => self.lookup_signal(&i),
                Primary::Number(n) => target_width,
                Primary::String(s) => Some(s.len() as u16),
                Primary::NoConnect(_) => target_width
            },
            Expression::Unary(u) => self.expr_width(&u.expr, target_width),
            Expression::Binary(b) => match &b.op {
                BinaryOperation::Index => {
                    let spec = IndexSpec::try_from(&b.right);
                    match spec {
                        Ok(is) => match is {
                            IndexSpec::DirectIndex(_) => Some(1),
                            IndexSpec::RangeIndex(from, to) => {
                                Some(((from.value - to.value) + 1) as u16)
                            }
                        },
                        Err(_) => target_width
                    }
                }
                BinaryOperation::Concatenate => {
                    let left = self.expr_width(&b.left, None);
                    let right = self.expr_width(&b.right, None);
                    match (left, right) {
                        (Some(left), Some(right)) => Some(left + right),
                        _ => target_width
                    }
                }
                _ => {
                    let left = self.expr_width(&b.left, None);
                    let right = self.expr_width(&b.right, None);
                    common_width(left, right, target_width)
                }
                BinaryOperation::Equate => Some(1),
                BinaryOperation::NotEquate => Some(1)
            },
            Expression::Ternary(tern) => match &tern.on_false {
                Some(on_false) => common_width(
                    self.expr_width(&tern.on_true, target_width),
                    self.expr_width(on_false, target_width),
                    target_width
                ),
                None => self.expr_width(&tern.on_true, target_width)
            },
            Expression::Cast(_) => unreachable!()
        }
    }

    fn add_sig_decl(&mut self, loc: &Coordinate, sig_name: Rc<str>, width: u16) {
        self.statements.push(
            SignalDeclarationData::new(sig_name.at(loc), of_width(width))
                .at(loc)
                .into()
        )
    }

    fn add_sig_init(&mut self, loc: &Coordinate, sig_name: Rc<str>, init: impl Into<Expression>) {
        self.statements
            .push(SignalInitializationData::new(sig_name, init).at(loc).into())
    }

    fn add_route(
        &mut self,
        loc: &Coordinate,
        left: impl Into<Expression>,
        right: impl Into<Expression>
    ) {
        self.statements
            .push(RoutingData::new(left, right).at(loc).into())
    }

    fn id(&mut self, id: &'static str, loc: &Coordinate) -> Ident {
        self.project.intern(id).at(loc)
    }

    fn peg_conn(&mut self, id: &'static str, conn: impl Into<Expression>) -> Connection {
        let conn_in = conn.into();
        let in_loc = conn_in.location();
        ConnectionData::new(
            ConnectionType::SingleNet,
            self.id(id, &conn_in.location()),
            conn_in
        )
        .at(&in_loc)
    }

    fn in_conn(&mut self, conn: impl Into<Expression>) -> Connection {
        let conn_in = conn.into();
        let in_loc = conn_in.location();
        ConnectionData::new(
            ConnectionType::SingleNet,
            self.id("In", &conn_in.location()),
            conn_in
        )
        .at(&in_loc)
    }

    fn a_conn(&mut self, conn: impl Into<Expression>) -> Connection {
        let conn_in = conn.into();
        let in_loc = conn_in.location();
        ConnectionData::new(
            ConnectionType::SingleNet,
            self.id("A", &conn_in.location()),
            conn_in
        )
        .at(&in_loc)
    }

    fn b_conn(&mut self, conn: impl Into<Expression>) -> Connection {
        let conn_in = conn.into();
        let in_loc = conn_in.location();
        ConnectionData::new(
            ConnectionType::SingleNet,
            self.id("B", &conn_in.location()),
            conn_in
        )
        .at(&in_loc)
    }

    fn out_conn(&mut self, conn: impl Into<Expression>) -> Connection {
        let conn_in = conn.into();
        let in_loc = conn_in.location();
        ConnectionData::new(
            ConnectionType::SingleNet,
            self.id("Out", &conn_in.location()),
            conn_in
        )
        .at(&in_loc)
    }

    fn multiout_conn(&mut self, conn: impl Into<Expression>) -> Connection {
        let conn_in = conn.into();
        let in_loc = conn_in.location();
        ConnectionData::new(
            ConnectionType::MultiNet,
            self.id("Out", &conn_in.location()),
            conn_in
        )
        .at(&in_loc)
    }

    fn add_entity(
        &mut self,
        loc: &Coordinate,
        prefix: Rc<str>,
        template: Rc<str>,
        conns: impl IntoIterator<Item = Connection>
    ) {
        let entity = self.get_entity(prefix);
        let mut entity_data = EntityStatementData::new(entity, template);
        for conn in conns.into_iter() {
            entity_data.add_connection(conn);
        }
        self.statements.push(entity_data.at(loc).into());
    }

    pub fn add(&mut self, stmt: impl Into<AttributedModuleStatement>) {
        self.statements.push(stmt.into());
    }

    pub fn add_attributed(&mut self, stmt: impl Into<ModuleStatement>, attrs: Vec<Attribute>) {
        self.statements.push(Attributed {
            original: stmt.into(),
            attrs
        })
    }

    fn buffer_driver(
        &mut self,
        input: Expression,
        prefix: Rc<str>,
        driven_outs: Vec<Expression>,
        width: u16
    ) -> Expression {
        let in_loc = input.location();
        let out_sig = self.get_signal(&prefix, width);
        self.add_sig_decl(&input.location(), Rc::clone(&out_sig), width);

        let generated_buffer = self
            .project
            .generators()
            .buffer
            .generate(width, &mut self.project);

        let template = self.import(&generated_buffer.path(), &input.location());
        let mut conns: Vec<_> = driven_outs
            .into_iter()
            .map(|x| self.multiout_conn(x))
            .collect();
        conns.push(self.multiout_conn(out_sig.clone().at(&input.location())));
        conns.push(self.in_conn(input));
        self.add_entity(&in_loc, prefix_cat(&prefix, "_BUF"), template, conns);
        out_sig.at(&in_loc).into()
    }
    fn lower_primary(
        &mut self,
        prim: &Primary,
        prefix: Rc<str>,
        driven_outs: Vec<Expression>,
        width: u16
    ) -> Expression {
        match prim {
            Primary::Identifier(id) => {
                // First we need to validate whether or not *there* is a signal here -- because
                // like if there isn't then we give an error and return no-return
                let Some(in_width) = self.lookup_signal(&id.value) else {
                    get_error!(
                        id.coordinate => "Unknown signal",
                        id.coordinate => error("Unknown signal '{id}'")
                    )
                    .eprint(&mut self.project.cache)
                    .unwrap();
                    return no_connect(&id.coordinate);
                };

                if in_width != width {
                    get_error!(
                        id.coordinate => "Signal is of wrong width",
                        id.coordinate => error("Signal is of width {in_width}, expected {width}")
                    );
                    return no_connect(&id.coordinate);
                }

                if !driven_outs.is_empty() {
                    // In this case we need to provide a buffer connected to the aliased outputs
                    // and one that is multinet capable
                    self.buffer_driver(prim.clone().into(), prefix, driven_outs, width)
                } else {
                    prim.clone().into()
                }
            }
            Primary::Number(n) => {
                get_error!(
                    n.coordinate => "Unexpected number!",
                    n.coordinate => error("Unexpected number in signal expression")
                )
                .eprint(&mut self.project.cache)
                .unwrap();
                no_connect(&n.coordinate)
            }
            Primary::String(s) => {
                if s.len() != width as usize {
                    get_error!(
                        s.coordinate => "String is of wrong width",
                        s.coordinate => error("String is of width {}, expected {width}", s.len())
                    )
                    .eprint(&mut self.project.cache)
                    .unwrap();
                    return no_connect(&s.coordinate);
                }
                for drive in driven_outs {
                    self.add_route(&s.coordinate, drive, s.clone())
                }

                s.clone().into()
            }
            Primary::NoConnect(nc) => prim.clone().into()
        }
    }

    fn lower_unary(
        &mut self,
        un: &UnaryOp,
        prefix: Rc<str>,
        driven_outs: Vec<Expression>,
        width: u16
    ) -> Expression {
        match &un.op {
            UnaryOperation::Not => {
                let lowered_in = self.lower_expression(&un.expr, prefix.clone(), vec![], width);
                let in_loc = lowered_in.location();
                let out_sig = self.get_signal(&prefix, width);

                let generated_not = self
                    .project
                    .generators()
                    .not
                    .generate(width, &mut self.project);

                let template = self.import(&generated_not.path(), &in_loc);

                let mut conns: Vec<_> = driven_outs
                    .into_iter()
                    .map(|x| self.multiout_conn(x))
                    .collect();
                conns.push(self.multiout_conn(out_sig.clone().at(&in_loc)));
                conns.push(self.in_conn(lowered_in));
                self.add_entity(&in_loc, prefix_cat(&prefix, "_NOT"), template, conns);
                out_sig.at(&in_loc).into()
            }
            UnaryOperation::Buffer => {
                if driven_outs.is_empty() {
                    // We lower the input here
                    let lowered_in = self.lower_expression(&un.expr, prefix.clone(), vec![], width);
                    let in_loc = lowered_in.location();
                    let out_sig = self.get_signal(&prefix, width);
                    self.add_sig_decl(&in_loc, Rc::clone(&out_sig), width);
                    let generated_fast_buffer = self
                        .project
                        .generators()
                        .fast_buffer
                        .generate(width, &mut self.project);

                    let template = self.import(&generated_fast_buffer.path(), &in_loc);
                    let conns = [
                        self.in_conn(lowered_in),
                        self.out_conn(out_sig.clone().at(&in_loc))
                    ];
                    self.add_entity(&in_loc, prefix_cat(&prefix, "_FBUF"), template, conns);

                    out_sig.at(&in_loc).into()
                } else {
                    // Since we are specifically driving outputs here, a buffer will already be
                    // made for all outputs (because we don't want to back drive either)
                    // therefore this is the best way
                    self.lower_expression(&un.expr, prefix.clone(), driven_outs, width)
                }
            }
        }
    }

    fn lower_symmetric_computed(
        &mut self,
        loc: Coordinate,
        a: Expression,
        computed: BitString,
        prefix: Rc<str>,
        driven_outs: Vec<Expression>,
        computed_module: impl FnOnce(&mut Self, u16, BitString) -> Rc<GeneratedModule>
    ) -> Expression {
        let width = computed.len() as u16;
        let out_sig = self.get_signal(&prefix, width);
        self.add_sig_decl(&loc, Rc::clone(&out_sig), width);
        let generated = computed_module(self, width, computed);
        let template = self.import(&generated.path(), &loc);
        let mut conns: Vec<_> = driven_outs
            .into_iter()
            .map(|x| self.multiout_conn(x))
            .collect();
        conns.push(self.multiout_conn(out_sig.clone().at(&loc)));
        conns.push(self.in_conn(a));
        self.add_entity(&loc, prefix, template, conns);
        out_sig.at(&loc).into()
    }

    fn lower_symmetric(
        &mut self,
        loc: Coordinate,
        left: &Expression,
        right: &Expression,
        prefix: Rc<str>,
        driven_outs: Vec<Expression>,
        width: u16,
        detect_width: bool,
        generated_module: impl FnOnce(&mut Self, u16) -> Rc<GeneratedModule>,
        computed_module: impl FnOnce(&mut Self, u16, BitString) -> Rc<GeneratedModule>
    ) -> Expression {
        let op_width = if detect_width {
            match (self.expr_width(left, None), self.expr_width(right, None)) {
                (Some(left_width), Some(right_width)) => {
                    if left_width == right_width {
                        left_width
                    } else {
                        get_error!(
                            loc => "Mismatched symmetric operation widths!",
                            left.location() => error("This signal has width {left_width}"),
                            right.location() => error("This signal has width {right_width}")
                        )
                        .eprint(&mut self.project.cache)
                        .unwrap();
                        return no_connect(&loc);
                    }
                }
                (Some(left_width), None) => left_width,
                (None, Some(right_width)) => right_width,
                (None, None) => {
                    get_error!(loc => "Cannot determine symmetric operation widths!", left.location() => error("This signal has unknown width"), right.location() => error("This signal has unknown width")).eprint(&mut self.project.cache).unwrap();
                    return no_connect(&loc);
                }
            }
        } else {
            width
        };

        let left_lowered = self.lower_expression(left, prefix.clone(), vec![], op_width);
        let right_lowered = self.lower_expression(right, prefix.clone(), vec![], op_width);

        // Quickly do our "computed" checks
        if let Expression::Primary(Primary::String(bs)) = &left_lowered {
            return self.lower_symmetric_computed(
                loc,
                right_lowered,
                bs.value.clone(),
                prefix,
                driven_outs,
                computed_module
            );
        }
        if let Expression::Primary(Primary::String(bs)) = &right_lowered {
            return self.lower_symmetric_computed(
                loc,
                left_lowered,
                bs.value.clone(),
                prefix,
                driven_outs,
                computed_module
            );
        }
        if let Expression::Primary(Primary::NoConnect(_)) = &left_lowered {
            return self.lower_symmetric_computed(
                loc,
                right_lowered,
                BitString::dont_care(width as usize),
                prefix,
                driven_outs,
                computed_module
            );
        }
        if let Expression::Primary(Primary::NoConnect(_)) = &right_lowered {
            return self.lower_symmetric_computed(
                loc,
                left_lowered,
                BitString::dont_care(width as usize),
                prefix,
                driven_outs,
                computed_module
            );
        }
        let out_sig = self.get_signal(&prefix, width);
        self.add_sig_decl(&loc, Rc::clone(&out_sig), width);
        let generated = generated_module(self, width);
        let template = self.import(&generated.path(), &loc);
        let mut conns: Vec<_> = driven_outs
            .into_iter()
            .map(|x| self.multiout_conn(x))
            .collect();
        conns.push(self.multiout_conn(out_sig.clone().at(&loc)));
        conns.push(self.a_conn(left_lowered));
        conns.push(self.b_conn(right_lowered));
        self.add_entity(&loc, prefix, template, conns);
        out_sig.at(&loc).into()
    }

    fn lower_binary(
        &mut self,
        bin: &BinaryOp,
        prefix: Rc<str>,
        driven_outs: Vec<Expression>,
        width: u16
    ) -> Expression {
        let left_loc = bin.left.location();
        let right_loc = bin.right.location();
        match &bin.op {
            BinaryOperation::Index => {
                let Ok(spec) = IndexSpec::try_from(&bin.right) else {
                    get_error!(
                        right_loc => "Invalid indexer!",
                        right_loc => error("This is not a valid indexing expression, expected a range or number")
                    ).eprint(&mut self.project.cache).unwrap();
                    return no_connect(&bin.coordinate);
                };

                let min_width = match &spec {
                    IndexSpec::DirectIndex(di) => (di.value + 1) as u16,
                    IndexSpec::RangeIndex(f, d) => (f.value + 1) as u16
                };

                if spec.width() != width as IhdlNumber {
                    get_error!(
                        bin.coordinate => "Mismatched width",
                        right_loc => error("This index gives a width of {} when the expected width is {}", spec.width(), width)
                    ).eprint(&mut self.project.cache).unwrap();
                    return no_connect(&bin.coordinate);
                }

                let Some(left_width) = self.expr_width(&bin.left, Some(min_width)) else {
                    get_error!(
                        left_loc => "Cannot determine width!",
                        bin.left.location() => error("Cannot determine the width of this expression for indexing!")
                    ).eprint(&mut self.project.cache).unwrap();
                    return no_connect(&bin.coordinate);
                };

                if left_width < min_width {
                    get_error!(
                        right_loc => "Index out of bounds",
                        right_loc => error("Index {} out of bounds!", min_width - 1),
                        left_loc => note("Signal has width {}", left_width)
                    )
                    .eprint(&mut self.project.cache)
                    .unwrap();
                    return no_connect(&bin.coordinate);
                };

                let left_lowered =
                    self.lower_expression(&bin.left, prefix.clone(), vec![], left_width);
                let resultant = Expression::index(left_lowered, bin.right.clone())
                    .at(&bin.coordinate)
                    .into();
                if driven_outs.is_empty() {
                    resultant
                } else {
                    self.buffer_driver(resultant, prefix, driven_outs, width)
                }
            }
            BinaryOperation::Concatenate => {
                // So this is where we have to handle some length shenanigans, isn't it?
                let lhs_width = self.expr_width(&bin.left, None);
                let rhs_width = self.expr_width(&bin.right, None);
                let (lhs_width, rhs_width) = match (lhs_width, rhs_width) {
                    (Some(lhs_width), Some(rhs_width)) => {
                        if lhs_width + rhs_width != width {
                            // Give error message here
                            get_error!(
                                bin.coordinate => "Concatenated width mismatch",
                                bin.coordinate => error("Concatenated width of {} not expected width of {width}", lhs_width + rhs_width),
                                bin.left.location() => note("Signal has width {lhs_width}"),
                                bin.right.location() => note("Signal has width {rhs_width}")
                            ).eprint(&mut self.project.cache).unwrap();
                            return no_connect(&bin.coordinate);
                        }
                        (lhs_width, rhs_width)
                    }
                    (Some(lhs_width), None) => {
                        if lhs_width > width {
                            get_error!(
                                bin.coordinate => "Concatenated width mismatch",
                                bin.left.location() => error("Single signal width of {lhs_width} greater than expected width of {width}")
                            ).eprint(&mut self.project.cache).unwrap();
                            return no_connect(&bin.coordinate);
                        }
                        (lhs_width, width - lhs_width)
                    }
                    (None, Some(rhs_width)) => {
                        if rhs_width > width {
                            get_error!(
                                bin.coordinate => "Concatenated width mismatch",
                                bin.right.location() => error("Single signal width of {rhs_width} greater than expected width of {width}")
                            ).eprint(&mut self.project.cache).unwrap();
                            return no_connect(&bin.coordinate);
                        }
                        (width - rhs_width, rhs_width)
                    }
                    (None, None) => {
                        get_error!(
                            bin.coordinate => "Cannot determine concatenated width",
                            bin.coordinate => error("Cannot determine concatenated width"),
                            bin.right.location() => error("Signal has indeterminate width"),
                            bin.left.location() => error("Signal has indeterminate width")
                        )
                        .eprint(&mut self.project.cache)
                        .unwrap();
                        return no_connect(&bin.coordinate);
                    }
                };
                let left_lowered =
                    self.lower_expression(&bin.left, prefix.clone(), vec![], lhs_width);
                let right_lowered =
                    self.lower_expression(&bin.right, prefix.clone(), vec![], rhs_width);
                let resultant = Expression::index(left_lowered, right_lowered)
                    .at(&bin.coordinate)
                    .into();
                if driven_outs.is_empty() {
                    resultant
                } else {
                    self.buffer_driver(resultant, prefix, driven_outs, width)
                }
            }
            BinaryOperation::Alias => {
                let left_lowered = self.lower_expression(&bin.left, prefix.clone(), vec![], width);
                let right_lowered =
                    self.lower_expression(&bin.right, prefix.clone(), vec![], width);
                let resultant = Expression::alias(left_lowered, right_lowered)
                    .at(&bin.coordinate)
                    .into();
                if driven_outs.is_empty() {
                    resultant
                } else {
                    // We can do a buffer_driver here as all driven places don't actually have
                    // "feed-back" paths, and the signals themselves are still aliased together
                    self.buffer_driver(resultant, prefix, driven_outs, width)
                }
            }
            BinaryOperation::And => self.lower_symmetric(
                bin.coordinate.clone(),
                &bin.left,
                &bin.right,
                prefix_cat(&prefix, "_AND"),
                driven_outs,
                width,
                false,
                |this, width| {
                    this.project
                        .generators()
                        .and
                        .generate((width, 2), &mut this.project)
                },
                |this, width, computed| {
                    this.project
                        .generators()
                        .computed_and
                        .generate((width, computed), &mut this.project)
                }
            ),
            BinaryOperation::Or => self.lower_symmetric(
                bin.coordinate.clone(),
                &bin.left,
                &bin.right,
                prefix_cat(&prefix, "_OR"),
                driven_outs,
                width,
                false,
                |this, width| {
                    this.project
                        .generators()
                        .or
                        .generate(width, &mut this.project)
                },
                |this, width, computed| {
                    this.project
                        .generators()
                        .computed_or
                        .generate((width, computed), &mut this.project)
                }
            ),
            BinaryOperation::Xor => self.lower_symmetric(
                bin.coordinate.clone(),
                &bin.left,
                &bin.right,
                prefix_cat(&prefix, "_XOR"),
                driven_outs,
                width,
                false,
                |this, width| {
                    this.project
                        .generators()
                        .xor
                        .generate(width, &mut this.project)
                },
                |this, width, computed| {
                    this.project
                        .generators()
                        .computed_xor
                        .generate((width, computed), &mut this.project)
                }
            ),
            BinaryOperation::Equate => {
                if width != 1 {
                    get_error!(bin.coordinate => "Mismatched widths", bin.coordinate => error("`==` always returns width 1, expected was {width}")).eprint(&mut self.project.cache).unwrap();
                    return no_connect(&bin.coordinate);
                }
                self.lower_symmetric(
                    bin.coordinate.clone(),
                    &bin.left,
                    &bin.right,
                    prefix_cat(&prefix, "_EQ"),
                    driven_outs,
                    1,
                    true,
                    |this, width| {
                        this.project
                            .generators()
                            .equate
                            .generate(width, &mut this.project)
                    },
                    |this, width, computed| {
                        this.project
                            .generators()
                            .computed_equate
                            .generate((width, computed), &mut this.project)
                    }
                )
            }
            BinaryOperation::NotEquate => {
                if width != 1 {
                    get_error!(bin.coordinate => "Mismatched widths", bin.coordinate => error("`!=` always returns width 1, expected was {width}")).eprint(&mut self.project.cache).unwrap();
                    return no_connect(&bin.coordinate);
                }
                self.lower_symmetric(
                    bin.coordinate.clone(),
                    &bin.left,
                    &bin.right,
                    prefix_cat(&prefix, "_NEQ"),
                    driven_outs,
                    1,
                    true,
                    |this, width| {
                        this.project
                            .generators()
                            .not_equate
                            .generate(width, &mut this.project)
                    },
                    |this, width, computed| {
                        this.project
                            .generators()
                            .computed_not_equate
                            .generate((width, computed), &mut this.project)
                    }
                )
            }
            BinaryOperation::Range => {
                get_error!(
                    bin.coordinate => "Unsupported operation",
                    bin.coordinate => error("':' is not supported for lowering!")
                )
                .eprint(&mut self.project.cache)
                .unwrap();
                no_connect(&bin.coordinate)
            }
            BinaryOperation::Add => {
                get_error!(
                    bin.coordinate => "Unsupported operation",
                    bin.coordinate => error("'+' is not supported for lowering!")
                )
                .eprint(&mut self.project.cache)
                .unwrap();
                no_connect(&bin.coordinate)
            }
            BinaryOperation::Subtract => {
                get_error!(
                    bin.coordinate => "Unsupported operation",
                    bin.coordinate => error("'-' is not supported for lowering!")
                )
                .eprint(&mut self.project.cache)
                .unwrap();
                no_connect(&bin.coordinate)
            }
            BinaryOperation::Multiply => {
                get_error!(
                    bin.coordinate => "Unsupported operation",
                    bin.coordinate => error("'*' is not supported for lowering!")
                )
                .eprint(&mut self.project.cache)
                .unwrap();
                no_connect(&bin.coordinate)
            }
            BinaryOperation::Divide => {
                get_error!(
                    bin.coordinate => "Unsupported operation",
                    bin.coordinate => error("'/' is not supported for lowering!")
                )
                .eprint(&mut self.project.cache)
                .unwrap();
                no_connect(&bin.coordinate)
            }
            BinaryOperation::Modulo => {
                get_error!(
                    bin.coordinate => "Unsupported operation",
                    bin.coordinate => error("'%' is not supported for lowering!")
                )
                .eprint(&mut self.project.cache)
                .unwrap();
                no_connect(&bin.coordinate)
            }
        }
    }

    fn lower_ternary(
        &mut self,
        tern: &Ternary,
        prefix: Rc<str>,
        driven_outs: Vec<Expression>,
        width: u16
    ) -> Expression {
        let out_sig = self.get_signal(&prefix, width);
        let condition = self.lower_expression(&tern.condition, prefix.clone(), vec![], 1);
        let on_true = self.lower_expression(&tern.on_true, prefix.clone(), vec![], width);
        self.add_sig_decl(&tern.coordinate, Rc::clone(&out_sig), width);
        match &tern.on_false {
            Some(on_false) => {
                let on_false = self.lower_expression(on_false, prefix.clone(), vec![], width);
                let generated_template = self
                    .project
                    .generators()
                    .plexer
                    .generate(width, &mut self.project);

                let template = self.import(&generated_template.path(), &tern.coordinate);
                let conns = [
                    self.peg_conn("True", on_true),
                    self.peg_conn("False", on_false),
                    self.peg_conn("Select", condition),
                    self.b_conn(out_sig.clone().at(&tern.coordinate))
                ];
                self.add_entity(
                    &tern.coordinate,
                    prefix_cat(&prefix.clone(), "_PLEX"),
                    template,
                    conns
                );
            }
            None => {
                let generated_template = self
                    .project
                    .generators()
                    .relay
                    .generate(width, &mut self.project);

                let template = self.import(&generated_template.path(), &tern.coordinate);
                let conns = [
                    self.a_conn(on_true),
                    self.b_conn(out_sig.clone().at(&tern.coordinate)),
                    self.peg_conn("Gate", condition)
                ];
                self.add_entity(
                    &tern.coordinate,
                    prefix_cat(&prefix.clone(), "_REL"),
                    template,
                    conns
                );
            }
        }

        if driven_outs.is_empty() {
            out_sig.at(&tern.coordinate).into()
        } else {
            self.buffer_driver(
                out_sig.at(&tern.coordinate).into(),
                prefix,
                driven_outs,
                width
            )
        }
    }

    // So now we need to start lowering an expression
    pub fn lower_expression(
        &mut self,
        expr: &Expression,
        prefix: Rc<str>,
        driven_outs: Vec<Expression>, /* driven_outs is a separate set of outputs rather than
                                       * just the expressions output */
        width: u16
    ) -> Expression {
        // This will return an expression representing the expressions result
        // (It returns an expression such that constructs the local lowerer knows about are kept :3)
        match expr {
            Expression::Primary(p) => self.lower_primary(p, prefix, driven_outs, width),
            Expression::Unary(u) => self.lower_unary(u, prefix, driven_outs, width),
            Expression::Binary(b) => self.lower_binary(b, prefix, driven_outs, width),
            Expression::Ternary(t) => self.lower_ternary(t, prefix, driven_outs, width),
            Expression::Cast(_) => unreachable!() /* By now certainly all casts have been lowered
                                                   * properly */
        }
    }

    pub fn to_stmts(mut self) -> Vec<AttributedModuleStatement> {
        let mut result = Vec::new();
        for (path, (template, loc)) in self.imports {
            result.push(ImportStatementData::new(path, template).at(&loc).into());
        }
        result.append(&mut self.statements);
        result
    }
}

// Now we have everything but the module analysis ready, so we can go to doing a first pass
// complete import over literally everything :3

pub fn synthesize_module(decl: &mut ModuleDeclaration, project: &mut Project) {
    // We are going to rebuild this module one at a time
    let mut context = ModuleGenerationContext::new(project);
    let og_stmts = std::mem::take(&mut decl.statements);

    for stmt in og_stmts {
        let Attributed {
            original: stmt,
            attrs
        } = stmt;

        match stmt {
            ModuleStatement::ImportStatement(is) => {
                context.add_import(
                    is.import_path.value.clone(),
                    is.name.value.clone(),
                    &is.coordinate
                );
            }
            ModuleStatement::PortStatement(ps) => {
                let width = ty_width(&ps.ty);
                context.register_signal(ps.name.value.clone(), width);
                context.add_attributed(ps, attrs);
            }
            ModuleStatement::SignalDeclaration(sd) => {
                let width = ty_width(&sd.ty);
                context.register_signal(sd.name.value.clone(), width);
                context.add_attributed(sd, attrs);
            }
            ModuleStatement::SignalInitialization(mut si) => {
                let width = context.expr_width(&si.init, None);
                let Some(width) = width else {
                    get_error!(
                        si.coordinate => "Cannot infer signal width",
                        si.init.location() => error("Cannot infer width of this expression"))
                    .eprint(&mut context.project.cache)
                    .unwrap();
                    continue;
                };
                si.init = context.lower_expression(&si.init, si.name.value.clone(), vec![], width);
                context.add_attributed(si, attrs);
            }
            ModuleStatement::RoutingStatement(mut rt) => {
                let (left_width, right_width) = (
                    context.expr_width(&rt.left, None),
                    context.expr_width(&rt.right, None)
                );
                let width = match (left_width, right_width) {
                    (Some(left_width), Some(right_width)) => {
                        if left_width == right_width {
                            left_width
                        } else {
                            get_error!(
                                rt.coordinate => "Mismatched routing widths!",
                                rt.left.location() => error("Signal is of width {left_width}"),
                                rt.right.location() => error("Signal is of width {right_width}")
                            )
                            .eprint(&mut context.project.cache)
                            .unwrap();
                            continue;
                        }
                    }
                    (Some(left_width), None) => left_width,
                    (None, Some(right_width)) => right_width,
                    (None, None) => {
                        get_error!(
                            rt.coordinate => "Cannot infer routing width",
                            rt.left.location() => error("Cannot infer width of this signal"),
                            rt.right.location() => error("Cannot infer width of this signal")
                        )
                        .eprint(&mut context.project.cache)
                        .unwrap();
                        continue;
                    }
                };
                let prefix = context.project.intern("__RT");
                rt.left = context.lower_expression(&rt.left, prefix.clone(), vec![], width);
                rt.right = context.lower_expression(&rt.right, prefix, vec![], width);
                context.add_attributed(rt, attrs);
            }
            ModuleStatement::EntityStatement(mut es) => {
                let template = context.templates.get(&es.template.value).cloned();
                let Some(template) = template else {
                    get_error!(
                        es.coordinate => "Unknown template!",
                        es.template.coordinate => error("Unknown template {}", es.template),
                    )
                    .eprint(&mut context.project.cache)
                    .unwrap();
                    continue;
                };
                let generics = es
                    .generics
                    .iter()
                    .map(|g| {
                        (
                            g.name.value.clone(),
                            CompileTimeValue::try_from(&g.value.value)
                        )
                    })
                    .collect::<HashMap<_, _>>();
                let mut skip = false;
                for (n, g) in generics.iter() {
                    if g.is_err() {
                        get_error!(
                            es.coordinate => "Improper generic parameter",
                            es.coordinate => error("Parameter {n} cannot be interpreted as a compile time value")
                        ).eprint(&mut context.project.cache).unwrap();
                        skip = true;
                    }
                }
                if skip {
                    continue;
                }
                let generics = generics.into_iter().map(|(x, y)| (x, y.unwrap())).collect();
                let port_specs = context.project.get_port_information(&template, &generics);
                let Some(port_specs) = port_specs else {
                    get_error!(
                        es.coordinate => "Unknown module",
                        es.template.coordinate => error("Unknown module {template}"),
                    )
                    .eprint(&mut context.project.cache)
                    .unwrap();
                    continue;
                };
                skip = false;
                let name = es.name.value.clone();
                let loc = es.coordinate.clone();
                for connection in &mut es.connections {
                    let Some(info) = port_specs.get(&connection.name.value).clone() else {
                        get_error!(
                            loc => "Unknown port",
                            connection.name.coordinate => error("Unknown port '{}'", connection.name),
                        )
                        .eprint(&mut context.project.cache)
                        .unwrap();
                        skip = true;
                        break;
                    };

                    connection.connection = context.lower_expression(
                        &connection.connection,
                        name.clone(),
                        vec![],
                        info.width
                    );
                }
                if skip {
                    continue;
                }
                context.add_attributed(es, attrs);
            }
            ModuleStatement::Process(p) => {
                todo!("Process synthesis is not yet implemented!")
            }
            ModuleStatement::ConstantStatement(cs) => unreachable!(),
            ModuleStatement::Noop => {}
            ModuleStatement::Error => {}
        }
    }

    decl.statements = context.to_stmts();
}
