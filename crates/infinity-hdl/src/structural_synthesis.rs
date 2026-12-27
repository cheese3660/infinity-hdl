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
    generation::decoders::{DecoderReport, DefaultType},
    module::GeneratedModule,
    project::Project,
    utilities::{CompileTimeValue, IndexSpec, parallel_match, total_match, ty_width},
};
use chumsky::container::Seq;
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
        AttributedProcessStatement,
        BinaryOp,
        BinaryOperation,
        Block,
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
        Process,
        ProcessStatement,
        RoutingData,
        SignalDeclarationData,
        SignalInitializationData,
        Ternary,
        UnaryOp,
        UnaryOperation,
        UnconditionalProcessStatement,
    },
    get_error,
    utility::of_width,
};
use std::{
    collections::{HashMap, HashSet},
    iter::once,
    rc::Rc
};

pub struct ModuleGenerationContext<'a> {
    // The module generation context holds the project for now
    pub project: &'a mut Project,
    pub signals: HashMap<Rc<str>, u16>,
    pub renames: Vec<HashMap<Rc<str>, Expression>>, // Scoped signal renamings for processes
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

impl<'a> ModuleGenerationContext<'a> {
    pub fn new(project: &'a mut Project) -> Self {
        Self {
            project,
            signals: HashMap::new(),
            renames: vec![HashMap::new()],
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
            self.add_import(path.as_ref(), imported_name.as_ref(), from);
            imported_name
        }
    }

    pub fn add_import(
        &mut self,
        path: impl Into<String>,
        template: impl Into<String>,
        from: &Coordinate
    ) {
        let path = self.intern(path);
        let template = self.intern(template);
        self.imports
            .insert(path.clone(), (template.clone(), from.clone()));
        self.templates.insert(template, path);
    }
    pub fn get_entity(&mut self, prefix: impl Into<String>) -> Rc<str> {
        let into = prefix.into();
        let index = self
            .next_entity
            .entry(Rc::from(into.as_str()))
            .and_modify(|x| *x += 1)
            .or_insert(0)
            .clone();
        self.project
            .parser_state
            .intern(&format!("{into}__{index}"))
    }

    pub fn get_signal(&mut self, prefix: impl Into<String>, len: u16) -> Rc<str> {
        let into = prefix.into();
        let index = self
            .next_signal
            .entry(Rc::from(into.as_str()))
            .and_modify(|x| *x += 1)
            .or_insert(0)
            .clone();
        let result = self
            .project
            .parser_state
            .intern(&format!("{into}__{index}"));
        self.register_signal(&result, len);
        result
    }

    pub fn enter_scope(&mut self) {
        self.renames.push(HashMap::new());
    }

    pub fn leave_scope(&mut self) {
        assert!(self.renames.len() > 1);
        self.renames.pop();
    }

    pub fn register_signal(&mut self, signal: &Rc<str>, len: u16) {
        self.signals.insert(Rc::clone(signal), len);
    }

    pub fn set_rename(&mut self, name: Rc<str>, to: Expression) {
        assert!(self.renames.len() > 0);
        // println!("Adding rename for {name} -- {}", to.render());
        let top = self.renames.len() - 1;
        self.renames[top].insert(Rc::clone(&name), to);
    }

    pub fn get_actual_value(&self, mut signal: Rc<str>) -> Option<Expression> {
        for i in (0..self.renames.len()).rev() {
            match self.renames[i].get(&signal) {
                Some(result) => return Some(result.clone()),
                None => continue
            }
        }
        None
    }

    pub fn lookup_signal(&self, signal: &Rc<str>) -> Option<u16> {
        // let renamed = self.get_actual_name(signal.clone());
        self.signals.get(signal).copied()
    }

    // We really need an expression width primitive with a passed in target width like how
    // the structural lowerer does it -- meaning we need to be able to get port specs depending on
    // builtins or other user defined modules ... fuck

    pub fn expr_width(&self, expr: &Expression, target_width: Option<u16>) -> Option<u16> {
        match expr {
            Expression::Primary(p) => match p {
                Primary::Identifier(i) => match self.get_actual_value(i.value.clone()) {
                    Some(s) => self.expr_width(&s, target_width),
                    None => self.lookup_signal(&i)
                },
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
                BinaryOperation::Equate => Some(1),
                BinaryOperation::NotEquate => Some(1),
                _ => {
                    let left = self.expr_width(&b.left, None);
                    let right = self.expr_width(&b.right, None);
                    common_width(left, right, target_width)
                }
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

    fn id(&mut self, id: impl Into<String>, loc: &Coordinate) -> Ident {
        self.intern(id).at(loc)
    }

    fn peg_conn(&mut self, id: impl Into<String>, conn: impl Into<Expression>) -> Connection {
        let conn_in = conn.into();
        let in_loc = conn_in.location();
        ConnectionData::new(
            ConnectionType::SingleNet,
            self.id(id, &conn_in.location()),
            conn_in
        )
        .at(&in_loc)
    }

    fn blotter_conn(&mut self, id: impl Into<String>, conn: impl Into<Expression>) -> Connection {
        let conn_in = conn.into();
        let in_loc = conn_in.location();
        ConnectionData::new(
            ConnectionType::MultiNet,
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
        prefix: impl Into<String>,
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
        prefix: impl Into<String>,
        driven_outs: Vec<Expression>,
        width: u16
    ) -> Expression {
        let prefix = prefix.into();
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
        self.add_entity(&in_loc, format!("{prefix}_BUF"), template, conns);
        out_sig.at(&in_loc).into()
    }
    fn lower_primary(
        &mut self,
        prim: &Primary,
        prefix: impl Into<String>,
        driven_outs: Vec<Expression>,
        width: u16
    ) -> Expression {
        match prim {
            Primary::Identifier(id) => {
                // First we need to check whether or not we have a renamed signal
                let og = self.get_actual_value(id.value.clone());
                if let Some(og) = og {
                    return self.lower_expression(&og, prefix, driven_outs, width);
                }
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
                    )
                    .eprint(&mut self.project.cache)
                    .unwrap();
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
        prefix: impl Into<String>,
        driven_outs: Vec<Expression>,
        width: u16
    ) -> Expression {
        let prefix = prefix.into();
        match &un.op {
            UnaryOperation::Not => {
                let lowered_in = self.lower_expression(&un.expr, &prefix, vec![], width);
                let in_loc = lowered_in.location();
                let out_sig = self.get_signal(&prefix, width);
                self.add_sig_decl(&in_loc, Rc::clone(&out_sig), width);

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
                self.add_entity(&in_loc, format!("{prefix}_NOT"), template, conns);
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
                    self.add_entity(&in_loc, format!("{prefix}_FBUF"), template, conns);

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
        prefix: impl Into<String>,
        driven_outs: Vec<Expression>,
        width: u16,
        computed_module: impl FnOnce(&mut Self, u16, BitString) -> Rc<GeneratedModule>
    ) -> Expression {
        let prefix = prefix.into();
        let op_width = computed.len() as u16;
        let out_sig = self.get_signal(&prefix, width);
        self.add_sig_decl(&loc, Rc::clone(&out_sig), width);
        let generated = computed_module(self, op_width, computed);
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
        prefix: impl Into<String>,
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

        let prefix = prefix.into();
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
                width,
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
                width,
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
                width,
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
                width,
                computed_module
            );
        }
        let out_sig = self.get_signal(&prefix, width);
        self.add_sig_decl(&loc, Rc::clone(&out_sig), width);
        let generated = generated_module(self, op_width);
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
        prefix: impl Into<String>,
        driven_outs: Vec<Expression>,
        width: u16
    ) -> Expression {
        let left_loc = bin.left.location();
        let right_loc = bin.right.location();
        let prefix = prefix.into();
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

                let resultant = match (&left_lowered, &right_lowered) {
                    (
                        Expression::Primary(Primary::String(l)),
                        Expression::Primary(Primary::String(r))
                    ) => Expression::from(r.append(l).at(&bin.coordinate)),
                    _ => Expression::from(
                        Expression::concat(left_lowered, right_lowered).at(&bin.coordinate)
                    )
                };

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
            BinaryOperation::And => {
                // We want to try and capture up to 4 conditions at once
                // and then once and anarchy is enabled up to infinite
                let mut all_ands = vec![&bin.left, &bin.right];
                // TODO: and-anarchy
                while all_ands.len() < 4 {
                    let split = all_ands
                        .iter()
                        .enumerate()
                        .find_map(|(i, expr)| match expr {
                            Expression::Binary(bin2) if bin2.op == BinaryOperation::And => {
                                Some((i, &bin2.left, &bin2.right))
                            }
                            _ => None
                        });
                    let Some((idx, left, right)) = split else {
                        break;
                    };
                    all_ands[idx] = left;
                    all_ands.push(right);
                }

                if all_ands.len() == 2 {
                    self.lower_symmetric(
                        bin.coordinate.clone(),
                        all_ands[0],
                        all_ands[1],
                        format!("{prefix}_AND"),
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
                    )
                } else {
                    let out_sig = self.get_signal(&prefix, width);
                    let lowered: Vec<Expression> = all_ands
                        .into_iter()
                        .map(|x| self.lower_expression(x, prefix.clone(), vec![], width))
                        .collect();
                    let out_conn = self.out_conn(out_sig.clone().at(&bin.coordinate));
                    let mut conns = lowered
                        .into_iter()
                        .enumerate()
                        .map(|(idx, x)| {
                            self.peg_conn(
                                format!("{}", char::from_u32('A' as u32 + idx as u32).unwrap()),
                                x
                            )
                        })
                        .chain(once(out_conn))
                        .collect::<Vec<_>>();
                    let generated_template = self
                        .project
                        .generators()
                        .and
                        .generate((width, (conns.len() - 1) as u16), self.project);
                    let template = self.import(generated_template.path(), &bin.coordinate);
                    for out in driven_outs {
                        conns.push(self.out_conn(out))
                    }
                    self.add_entity(&bin.coordinate, format!("{prefix}_AND"), template, conns);
                    out_sig.at(&bin.coordinate).into()
                }
            }
            BinaryOperation::Or => self.lower_symmetric(
                bin.coordinate.clone(),
                &bin.left,
                &bin.right,
                format!("{prefix}_OR"),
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
                format!("{prefix}_XOR"),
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
                    format!("{prefix}_EQ"),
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
                    format!("{prefix}_NEQ"),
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
        prefix: impl Into<String>,
        driven_outs: Vec<Expression>,
        width: u16
    ) -> Expression {
        let prefix = prefix.into();
        let out_sig = self.get_signal(&prefix, width);
        let condition = self.lower_expression(&tern.condition, &prefix, vec![], 1);
        let on_true = self.lower_expression(&tern.on_true, &prefix, vec![], width);
        self.add_sig_decl(&tern.coordinate, Rc::clone(&out_sig), width);
        match &tern.on_false {
            Some(on_false) => {
                let on_false = self.lower_expression(on_false, &prefix, vec![], width);
                if let (
                    Expression::Primary(Primary::String(t)),
                    Expression::Primary(Primary::String(f))
                ) = (&on_true, &on_false)
                {
                    let generated_template = self
                        .project
                        .generators()
                        .driven_constant
                        .generate((width, t.value.clone()), &mut self.project);
                    let template = self.import(&generated_template.path(), &tern.coordinate);
                    let mut conns: Vec<_> = driven_outs
                        .into_iter()
                        .map(|x| self.multiout_conn(x))
                        .collect();
                    conns.push(self.in_conn(condition));
                    conns.push(self.out_conn(out_sig.clone().at(&tern.coordinate)));
                    self.add_entity(
                        &tern.coordinate,
                        format!("{prefix}_DRV"),
                        template,
                        conns.clone()
                    );

                    let generated_template = self
                        .project
                        .generators()
                        .anti_driven_constant
                        .generate((width, f.value.clone()), &mut self.project);
                    let template = self.import(&generated_template.path(), &tern.coordinate);
                    self.add_entity(
                        &tern.coordinate,
                        format!("{prefix}_ADRV"),
                        template,
                        conns.clone()
                    );

                    return out_sig.at(&tern.coordinate).into();
                } else {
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
                    self.add_entity(&tern.coordinate, format!("{prefix}_PLEX"), template, conns);
                }
            }
            None => {
                if let Expression::Primary(Primary::String(s)) = on_true {
                    // Now we have to do a driven constant
                    let generated_template = self
                        .project
                        .generators()
                        .driven_constant
                        .generate((width, s.value), &mut self.project);
                    let template = self.import(&generated_template.path(), &tern.coordinate);
                    let mut conns: Vec<_> = driven_outs
                        .into_iter()
                        .map(|x| self.multiout_conn(x))
                        .collect();
                    conns.push(self.in_conn(condition));
                    conns.push(self.out_conn(out_sig.clone().at(&tern.coordinate)));
                    self.add_entity(&tern.coordinate, format!("{prefix}_DRV"), template, conns);
                    return out_sig.at(&tern.coordinate).into();
                } else {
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
                    self.add_entity(&tern.coordinate, format!("{prefix}_REL"), template, conns);
                }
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
        prefix: impl Into<String>,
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

    pub fn intern(&mut self, x: impl Into<String>) -> Rc<str> {
        self.project.intern(&x.into())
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
                    is.import_path.value.as_ref(),
                    is.name.value.as_ref(),
                    &is.coordinate
                );
            }
            ModuleStatement::PortStatement(ps) => {
                let width = ty_width(&ps.ty);
                context.register_signal(&ps.name.value.clone(), width);
                context.add_attributed(ps, attrs);
            }
            ModuleStatement::SignalDeclaration(sd) => {
                let width = ty_width(&sd.ty);
                context.register_signal(&sd.name.value.clone(), width);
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
                context.register_signal(&si.name.value.clone(), width);
                si.init = context.lower_expression(&si.init, si.name.value.as_ref(), vec![], width);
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
                rt.left = context.lower_expression(&rt.left, "__RT", vec![], width);
                rt.right = context.lower_expression(&rt.right, "__RT", vec![], width);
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
                        name.as_ref(),
                        vec![],
                        info.width
                    );
                }
                if skip {
                    continue;
                }
                context.add_attributed(es, attrs);
            }
            ModuleStatement::Process(p) => synthesize_process(p, &mut context),
            ModuleStatement::ConstantStatement(cs) => unreachable!(),
            ModuleStatement::Noop => {}
            ModuleStatement::Error => {}
        }
    }

    decl.statements = context.to_stmts();
}

struct RegisterContext {
    write_enable: Option<Rc<str>>,
    write_data: Rc<str>,
    read_data: Rc<str>,
    single_write: bool,
    location: Coordinate,
    width: u16
}

struct ProcessSynthesisContext {
    registers: HashMap<Rc<str>, RegisterContext>
}

struct RegisterCollectionInformation {
    read_data: Rc<str>,
    write_data: Rc<str>,
    location: Coordinate,
    needs_write_enable: bool,
    // A single write location means that wherever it is written does not need to be mux'd onto
    // the bus
    write_location_count: usize,
    initial_value: BitString,
    width: u16
}

fn decl_name(expr: &Expression) -> Option<Rc<str>> {
    match expr {
        Expression::Primary(Primary::Identifier(i)) => Some(i.value.clone()),
        _ => None
    }
}

fn collect_register_information(
    process: &Process,
    context: &mut ModuleGenerationContext
) -> HashMap<Rc<str>, RegisterContext> {
    // So what are we looking for right now?
    //
    // whether or not every register needs a write enable - which means checking all paths to see if
    // it is written
    //
    // and how many write locations in which it is written - to determine whether or not we need
    // to latch the register line

    let mut collected_map = HashMap::new();

    let lowered_sensitivity = match &process.sensitivity {
        Some(sensitivity) => {
            context.lower_expression(sensitivity, format!("{}_SENS", process.name), vec![], 1)
        }
        None => ().into()
    };

    // We can do this very simply within some scoping, even though we will have to jump over each of
    // thes scopes again context.enter_scope();
    for stmt in &process.body {
        match &stmt.original {
            UnconditionalProcessStatement::Routing(_) => { /* do nothing here */ }
            UnconditionalProcessStatement::RegisterDeclaration(rd) => {
                let width = ty_width(&rd.ty);
                // let prefix = context.intern(&format!("{}_{}", process.name, rd.name));
                let read_data =
                    context.get_signal(format!("{}_{}_R", process.name, rd.name), width);
                context.add_sig_decl(&rd.coordinate, read_data.clone(), width);
                let write_data =
                    context.get_signal(format!("{}_{}_W", process.name, rd.name), width);
                context.add_sig_decl(&rd.coordinate, write_data.clone(), width);
                let initial_value = BitString::dont_care(width as usize);
                let info = RegisterCollectionInformation {
                    read_data,
                    write_data,
                    location: rd.coordinate.clone(),
                    needs_write_enable: true,
                    write_location_count: 0,
                    initial_value,
                    width
                };
                collected_map.insert(rd.name.value.clone(), info);
            }
            UnconditionalProcessStatement::RegisterInitialization(ri) => {
                let width = context.expr_width(&ri.init, None);
                let Some(width) = width else {
                    get_error!(
                        ri.coordinate => "Cannot infer register size",
                        ri.init.location() => error("Cannot infer size of this signal")
                    )
                    .eprint(&mut context.project.cache)
                    .unwrap();
                    continue;
                };

                let prefix = context.intern(&format!("{}_{}", process.name, ri.name));
                let read_data =
                    context.get_signal(format!("{}_{}_R", process.name, ri.name), width);
                context.add_sig_decl(&ri.coordinate, read_data.clone(), width);
                let write_data =
                    context.get_signal(format!("{}_{}_W", process.name, ri.name), width);
                context.add_sig_decl(&ri.coordinate, write_data.clone(), width);
                let init = context.lower_expression(
                    &ri.init,
                    format!("{}_{}", process.name, ri.name),
                    vec![],
                    width
                );
                let initial_value = match init {
                    Expression::Primary(Primary::String(bs)) => bs.no_dc(),
                    _ => {
                        get_error!(
                            ri.coordinate => "Register initializer must be a constant bitstring",
                            ri.init.location() => error("Register initializer must be a constant bitstring")
                        ).eprint(&mut context.project.cache).unwrap();
                        continue;
                    }
                };
                let info = RegisterCollectionInformation {
                    read_data,
                    write_data,
                    location: ri.coordinate.clone(),
                    needs_write_enable: true,
                    write_location_count: 0,
                    initial_value,
                    width
                };
                collected_map.insert(ri.name.value.clone(), info);
            }
            UnconditionalProcessStatement::General(ps) => {
                update_register_information_top_level(&stmt.attrs, ps, &mut collected_map)
            }
        }
    }
    let mut result = HashMap::new();
    for (name, info) in collected_map {
        let prefix = context.intern(&format!("{}_{}", process.name, &name));
        let needs_we = info.needs_write_enable;
        let we = if needs_we {
            let we = context.get_signal(format!("{}_{name}_E", process.name), 1);
            context.add_sig_decl(&info.location, we.clone(), 1);
            Some(we)
        } else {
            None
        };

        let generated = context.project.generators().register.generate(
            (info.width, info.initial_value, needs_we),
            &mut context.project
        );

        let template = context.import(&generated.path(), &info.location);
        let mut conns = vec![
            context.in_conn(info.write_data.clone().at(&info.location)),
            context.out_conn(info.read_data.clone().at(&info.location)),
            context.peg_conn("Clock", lowered_sensitivity.clone()),
        ];
        if needs_we {
            conns.push(context.peg_conn("WE", we.clone().unwrap().at(&info.location)));
        }
        context.add_entity(
            &info.location,
            format!("{}_{name}", process.name),
            template,
            conns
        );
        result.insert(
            name,
            RegisterContext {
                write_enable: we,
                write_data: info.write_data,
                read_data: info.read_data,
                single_write: info.write_location_count < 2,
                location: info.location,
                width: info.width
            }
        );
    }

    result
}

fn update_register_information_top_level(
    attrs: &[Attribute],
    stmt: &ProcessStatement,
    collected: &mut HashMap<Rc<str>, RegisterCollectionInformation>
) {
    match &stmt {
        ProcessStatement::RegisterAssignment(ra) => {
            let Some(base) = decl_name(&ra.left) else {
                // We can through the error when actually lowering this on the second pass
                return;
            };
            collected.entry(base).and_modify(|x| {
                x.needs_write_enable = false;
                x.write_location_count += 1;
            });
        }
        ProcessStatement::IfStatement(_) | ProcessStatement::MatchStatement(_) => {
            let writes = collect_writes(attrs, stmt);
            for (reg, info) in writes {
                collected.entry(reg).and_modify(|x| {
                    if !info.partial {
                        x.needs_write_enable = false;
                    }
                    x.write_location_count += info.count
                });
            }
        }
        ProcessStatement::Block(b) => {
            for stmt in &b.value {
                update_register_information_top_level(&stmt.attrs, &stmt.original, collected);
            }
        }
        _ => {}
    }
}

// This information is for collecting the amount of writes
// to given registers in each block

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct WriteInformation {
    partial: bool,
    count: usize
}

impl Default for WriteInformation {
    fn default() -> Self {
        Self {
            partial: false,
            count: 1
        }
    }
}

impl WriteInformation {
    fn merge(&mut self, other: WriteInformation) {
        self.partial |= other.partial;
        self.count += other.count;
    }
}

fn common_keys(maps: &[HashMap<Rc<str>, WriteInformation>]) -> HashSet<Rc<str>> {
    let Some((first, rest)) = maps.split_first() else {
        return HashSet::new();
    };
    first
        .keys()
        .filter(|k| rest.iter().all(|m| m.contains_key(*k)))
        .map(|x| x.clone())
        .collect()
}

fn collect_writes(
    attrs: &[Attribute],
    stmt: &ProcessStatement
) -> HashMap<Rc<str>, WriteInformation> {
    let mut collected: HashMap<Rc<str>, WriteInformation> = HashMap::new();
    match stmt {
        ProcessStatement::RegisterAssignment(ra) => {
            let Some(base) = decl_name(&ra.left) else {
                // We can through the error when actually lowering this on the second pass
                return collected;
            };
            collected
                .entry(base)
                .and_modify(|x| x.count += 1)
                .or_insert(WriteInformation::default());
        }
        ProcessStatement::IfStatement(i) => {
            let mut branches = vec![
                collect_block_writes(&i.then),
                match &i.els {
                    Some(b) => collect_block_writes(b),
                    None => HashMap::new()
                },
            ];

            for (_, then) in &i.else_ifs {
                branches.push(collect_block_writes(&then));
            }

            let common_keys = common_keys(&branches);

            for branch in branches {
                for (k, mut v) in branch {
                    if !common_keys.contains(&k) {
                        v.partial = true
                    }
                    collected.entry(k).and_modify(|x| x.merge(v)).or_insert(v);
                }
            }
        }
        ProcessStatement::MatchStatement(m) => {
            // Quickly do a decoder report generation on this match statement
            // So that we know can more easily ellide any write statements
            let mut default = HashMap::new();
            let mut skip_default = total_match(attrs);
            let mut branches = Vec::new();
            let mut cases = Vec::new();

            for arm in &m.arms {
                if arm.conditions.is_empty() {
                    default = collect_block_writes(&arm.action);
                } else {
                    if !skip_default {
                        cases.push(
                            arm.conditions
                                .iter()
                                .filter_map(|x| {
                                    if let Expression::Primary(Primary::String(bs)) = x {
                                        Some(bs.value.clone())
                                    } else {
                                        None
                                    }
                                })
                                .collect::<Vec<_>>()
                        );
                    }
                    branches.push(collect_block_writes(&arm.action));
                }
            }
            if !skip_default {
                let bit_count = cases
                    .iter()
                    .map(|x| x.iter().map(|y| y.len()).max().unwrap_or(0))
                    .max()
                    .unwrap_or(0);
                let report = DecoderReport::make_report(
                    bit_count as u16,
                    cases,
                    parallel_match(attrs),
                    true
                );
                skip_default = match report.default_type {
                    DefaultType::NoDefault => true,
                    DefaultType::NandDefault => false
                }
            }

            if !skip_default {
                branches.push(default);
            }

            let common_keys = common_keys(&branches);

            for branch in branches {
                for (k, mut v) in branch {
                    if !common_keys.contains(&k) {
                        v.partial = true
                    }
                    collected.entry(k).and_modify(|x| x.merge(v)).or_insert(v);
                }
            }
        }
        ProcessStatement::Block(b) => {
            for (k, v) in collect_block_writes(b) {
                collected
                    .entry(k)
                    .and_modify(|x| {
                        x.merge(v);
                    })
                    .or_insert(v);
            }
        }
        _ => {}
    }
    collected
}

fn collect_block_writes(block: &Block) -> HashMap<Rc<str>, WriteInformation> {
    let mut collected: HashMap<Rc<str>, WriteInformation> = HashMap::new();
    for stmt in &block.value {
        for (k, v) in collect_writes(&stmt.attrs, &stmt.original) {
            collected
                .entry(k)
                .and_modify(|x| {
                    x.merge(v);
                })
                .or_insert(v);
        }
    }
    collected
}

// How are we going to handle variable assignments
// We need to keep track of some state table
// check when they have last been initialized
// and do a lazy phi chaining such that we
// don't

#[derive(Debug, Clone, Eq, PartialEq)]
enum VariableValue {
    Undriven,
    Constant(bool),
    Concrete(Rc<str>, u16)
}

#[derive(Debug, Clone)]
struct Variable {
    values: Vec<VariableValue>,
    last_update: Coordinate,
    width: u16
}

enum Merging {
    String(BitString),
    Signal { s: Rc<str>, low: u16, high: u16 }
}

impl Merging {
    fn to_expr(&self, location: &Coordinate) -> Expression {
        match self {
            Merging::String(s) => s.clone().at(location).into(),
            Merging::Signal { s, low, high } => Expression::index(
                s.clone().at(location),
                Expression::range(*high, *low).at(location)
            )
            .at(location)
            .into()
        }
    }
}

impl Variable {
    fn create_output(&self, location: &Coordinate) -> Expression {
        if self.values.len() == 0 {
            return no_connect(location);
        }

        let mut current_merge = match &self.values[0] {
            VariableValue::Undriven => Merging::String(BitString::from_binary("x")),
            VariableValue::Constant(s) => {
                Merging::String(BitString::from_binary(if *s { "1" } else { "0" }))
            }
            VariableValue::Concrete(sig, idx) => Merging::Signal {
                s: sig.clone(),
                low: *idx,
                high: *idx
            }
        };

        let mut current_expr = None;

        for i in 1..self.values.len() {
            match &self.values[i] {
                VariableValue::Undriven => match &mut current_merge {
                    Merging::String(s) => {
                        s.bits.push(false);
                        s.dont_care.push(true);
                    }
                    Merging::Signal { .. } => {
                        current_expr = Some(match current_expr {
                            Some(c) => Expression::concat(current_merge.to_expr(location), c)
                                .at(location)
                                .into(),
                            None => current_merge.to_expr(location)
                        });
                        current_merge = Merging::String(BitString::from_binary("x"));
                    }
                },
                VariableValue::Constant(ct) => match &mut current_merge {
                    Merging::String(s) => {
                        s.bits.push(*ct);
                        s.dont_care.push(false);
                    }
                    Merging::Signal { .. } => {
                        current_expr = Some(match current_expr {
                            Some(c) => Expression::concat(current_merge.to_expr(location), c)
                                .at(location)
                                .into(),
                            None => current_merge.to_expr(location)
                        });
                        current_merge =
                            Merging::String(BitString::from_binary(if *ct { "1" } else { "0" }));
                    }
                },
                VariableValue::Concrete(sig, idx) => match &mut current_merge {
                    Merging::Signal { s, low, high }
                        if s.as_ref() == sig.as_ref() && *idx == *high + 1 =>
                    {
                        *high += 1;
                    }
                    _ => {
                        current_expr = Some(match current_expr {
                            Some(c) => Expression::concat(current_merge.to_expr(location), c)
                                .at(location)
                                .into(),
                            None => current_merge.to_expr(location)
                        });
                        current_merge = Merging::Signal {
                            s: sig.clone(),
                            low: *idx,
                            high: *idx
                        }
                    }
                }
            }
        }

        match current_expr {
            Some(c) => Expression::concat(current_merge.to_expr(location), c)
                .at(location)
                .into(),
            None => current_merge.to_expr(location)
        }
    }
}

// FUCK THIS STUPID FUCKING LANGUAGE OH MY FUCKING GOD WHY CAN I NOT REPRESENT A TREE IN ANY
// OTHER FUCKING WAY
#[derive(Default)]
struct Scope {
    current_vars: HashMap<Rc<str>, Variable>,
    phi_updates: HashMap<Rc<str>, Variable>
}

struct ProcessEnvironment<'r> {
    scopes: Vec<Scope>,
    registers: &'r HashMap<Rc<str>, RegisterContext>,
    prefix: &'r Rc<str>
}

struct PhiNode {
    controls: Vec<Rc<str>>,
    selections: HashMap<Rc<str>, Vec<Variable>>
}

impl ProcessEnvironment<'_> {
    fn new<'r>(
        registers: &'r HashMap<Rc<str>, RegisterContext>,
        prefix: &'r Rc<str>
    ) -> ProcessEnvironment<'r> {
        ProcessEnvironment {
            scopes: vec![Scope::default()],
            registers,
            prefix
        }
    }

    fn enter(&mut self) {
        self.scopes.push(Scope::default());
    }

    fn leave(&mut self) -> HashMap<Rc<str>, Variable> {
        self.scopes.pop().unwrap().phi_updates
    }

    fn current_vars(&mut self) -> &mut HashMap<Rc<str>, Variable> {
        &mut self.scopes.last_mut().unwrap().current_vars
    }

    fn phi_updates(&mut self) -> &mut HashMap<Rc<str>, Variable> {
        &mut self.scopes.last_mut().unwrap().phi_updates
    }

    fn variable_values(
        &mut self,
        name: Rc<str>,
        width: u16,
        value: Expression,
        at: &Coordinate,
        context: &mut ModuleGenerationContext
    ) -> Vec<VariableValue> {
        let mut result = Vec::with_capacity(width as usize);
        match &value {
            Expression::Primary(Primary::NoConnect(_)) => {
                for i in 0..width {
                    result.push(VariableValue::Constant(false))
                }
            }
            Expression::Primary(Primary::String(bs)) => {
                for i in 0..bs.len() {
                    result.push(if bs.dont_care[i] {
                        VariableValue::Undriven
                    } else {
                        VariableValue::Constant(bs.bits[i])
                    });
                }
            }
            Expression::Primary(Primary::Identifier(id)) => {
                for i in 0..width {
                    result.push(VariableValue::Concrete(id.value.clone(), i))
                }
            }
            // Very nicely handle range based expressions
            Expression::Binary(bin)
                if bin.op == BinaryOperation::Index
                    && let Expression::Primary(Primary::Identifier(id)) = &bin.left
                    && let Ok(spec) = IndexSpec::try_from(&bin.right) =>
            {
                let base = match spec {
                    IndexSpec::DirectIndex(di) => di.value,
                    IndexSpec::RangeIndex(from, dt) => dt.value
                } as u16;
                for i in 0..width {
                    result.push(VariableValue::Concrete(id.value.clone(), i + base))
                }
            }
            // Do we want to destructure concatenated expressions here at some point
            value => {
                // Here we assume the expression has already been lowered
                let sig_name = context.get_signal(format!("{}_{name}", self.prefix), width);
                context.add_sig_init(at, sig_name.clone(), value.clone());
                for i in 0..width {
                    result.push(VariableValue::Concrete(sig_name.clone(), i))
                }
            }
        }
        result
    }

    fn introduce(
        &mut self,
        name: Rc<str>,
        width: u16,
        value: Expression,
        at: &Coordinate,
        context: &mut ModuleGenerationContext
    ) {
        let values = self.variable_values(name.clone(), width, value, at, context);
        let var = Variable {
            values,
            last_update: at.clone(),
            width
        };
        context.set_rename(name.clone(), var.create_output(&at));
        self.current_vars().insert(name, var);
    }

    fn update(
        &mut self,
        at: Coordinate,
        var: Rc<str>,
        range: Option<(u16, u16)>, // The range is a "from/downto"
        expr: Expression,
        context: &mut ModuleGenerationContext
    ) {
        let Some(mut og) = self.get(&var) else {
            get_error!(
                at => "Unknown variable",
                at => error("Unknown variable {var}")
            )
            .eprint(&mut context.project.cache)
            .unwrap();
            return;
        };

        let (from, downto) = match range {
            Some((from, to)) => (from, to),
            None => (og.width - 1, 0)
        };

        let true_width = (from - downto) + 1;
        let repl = self.variable_values(var.clone(), true_width, expr, &at, context);

        if from as usize >= og.values.len() {
            get_error!(
                at => "Variable width mismatch",
                at => error("Variable width mismatch")
            )
            .eprint(&mut context.project.cache)
            .unwrap();
            return;
        }

        og.values.splice((downto as usize)..=(from as usize), repl);
        context.set_rename(var.clone(), og.create_output(&at));
        og.last_update = at;

        // So now we have to get information on this if it uses a range
        if self.current_vars().contains_key(&var) {
            // We just update our current variable with it
            self.current_vars().insert(var.clone(), og);
        } else {
            self.phi_updates().insert(var.clone(), og);
        }
    }

    fn update_from(
        &mut self,
        at: Coordinate,
        var: Rc<str>,
        mut og: Variable,
        context: &mut ModuleGenerationContext
    ) {
        context.set_rename(var.clone(), og.create_output(&at));
        og.last_update = at;
        if self.current_vars().contains_key(&var) {
            // We just update our current variable with it
            self.current_vars().insert(var.clone(), og);
        } else {
            self.phi_updates().insert(var.clone(), og);
        }
    }

    fn get(&self, name: &Rc<str>) -> Option<Variable> {
        for i in (0..self.scopes.len()).rev() {
            match self.scopes[i].current_vars.get(name) {
                Some(x) => return Some(x.clone()),
                None => {}
            }
            match self.scopes[i].phi_updates.get(name) {
                Some(x) => return Some(x.clone()),
                None => {}
            }
        }
        None
    }

    fn phi(&mut self, at: &Coordinate, node: PhiNode, context: &mut ModuleGenerationContext) {
        // So now we have to do crazy stuff
        for (name, values) in node.selections {
            let mut cur_var = self.get(&name).unwrap();
            for i in 0..cur_var.width as usize {
                if values.iter().all(|v| v.values[i] == values[0].values[i]) {
                    // This is a very simple phi passthrough and we just update it in the
                    // next step
                    cur_var.values[i] = values[0].values[i].clone();
                    continue;
                }

                let resultant_sub_signal =
                    context.get_signal(format!("{}_{name}_PHI", self.prefix), 1);
                context.add_sig_decl(at, resultant_sub_signal.clone(), 1);
                for (value, control) in values.iter().zip(node.controls.iter()) {
                    match &value.values[i] {
                        VariableValue::Constant(true) => {
                            let generated_template = context
                                .project
                                .generators()
                                .driven_constant
                                .generate((1, BitString::from_binary("1")), context.project);
                            let template = context.import(&generated_template.path(), at);
                            let conns = [
                                context.in_conn(control.clone().at(at)),
                                context.out_conn(resultant_sub_signal.clone().at(at))
                            ];
                            context.add_entity(
                                at,
                                format!("{}_{name}_PHI", self.prefix),
                                template,
                                conns
                            );
                        }
                        VariableValue::Concrete(sig, idx) => {
                            let generated_template = context
                                .project
                                .generators()
                                .and
                                .generate((1, 2), context.project);
                            let template = context.import(&generated_template.path(), at);
                            let conns = [
                                context.a_conn(control.clone().at(at)),
                                context.b_conn(Expression::index(sig.clone().at(at), *idx).at(at)),
                                context.out_conn(resultant_sub_signal.clone().at(at))
                            ];
                            context.add_entity(
                                at,
                                format!("{}_{name}_PHI", self.prefix),
                                template,
                                conns
                            );
                        }
                        _ => continue
                    }
                }
                cur_var.values[i] = VariableValue::Concrete(resultant_sub_signal, 0);
            }
            self.update_from(at.clone(), name, cur_var, context);
        }
    }
}

fn synthesize_process_statement(
    stmt: AttributedProcessStatement,
    env: &mut ProcessEnvironment,
    activation: Option<Rc<str>>, /* This is a signal that determines whether or not this
                                  * statement is active */
    reg_writes: &mut Vec<Rc<str>>,
    context: &mut ModuleGenerationContext
) {
    match stmt.original {
        ProcessStatement::VariableDeclaration(vdecl) => {
            let width = ty_width(&vdecl.ty);
            env.introduce(
                vdecl.name.value.clone(),
                width,
                BitString::dont_care(width as usize).into(),
                &vdecl.coordinate,
                context
            );
        }
        ProcessStatement::VariableInitialization(vi) => {
            let width = context.expr_width(&vi.init, None);
            let Some(width) = width else {
                get_error!(
                   vi.coordinate => "Cannot infer register size",
                   vi.init.location() => error("Cannot infer size of this signal")
                )
                .eprint(&mut context.project.cache)
                .unwrap();
                return;
            };
            let lowered = context.lower_expression(
                &vi.init,
                format!("{}_{}", env.prefix, vi.name),
                vec![],
                width
            );
            env.introduce(
                vi.name.value.clone(),
                width,
                lowered,
                &vi.coordinate,
                context
            );
        }
        ProcessStatement::VariableAssignment(va) => {
            let (name, range) = match &va.value.left {
                Expression::Primary(Primary::Identifier(id)) => (id.value.clone(), None),
                Expression::Binary(bin)
                    if bin.op == BinaryOperation::Index
                        && let Expression::Primary(Primary::Identifier(id)) = &bin.left
                        && let Ok(spec) = IndexSpec::try_from(&bin.right) =>
                {
                    (
                        id.value.clone(),
                        Some(match spec {
                            IndexSpec::DirectIndex(d) => (d.value as u16, d.value as u16),
                            IndexSpec::RangeIndex(f, d) => (f.value as u16, d.value as u16)
                        })
                    )
                }
                left => {
                    // TODO: Enforce this in the AST.
                    let left_loc = left.location();
                    get_error!(
                        left_loc => "Invalid assignment for variable assignment operator '='",
                        left_loc => error("Expected variable name, or variable slice")
                    )
                    .eprint(&mut context.project.cache)
                    .unwrap();
                    return;
                }
            };
            // TODO: Better errors here
            let width = match range {
                Some((f, d)) => (f - d) + 1,
                None => {
                    let Some(var) = env.get(&name) else {
                        get_error!(
                            va.coordinate => "Unknown variable!",
                            va.coordinate => error("Unknown variable '{name}'")
                        )
                        .eprint(&mut context.project.cache)
                        .unwrap();
                        return;
                    };
                    var.width
                }
            };

            let assigner = context.lower_expression(
                &va.right,
                format!("{}_{name}", env.prefix),
                vec![],
                width
            );
            env.update(va.coordinate, name, range, assigner, context);
        }
        ProcessStatement::RegisterAssignment(ra) => {
            let Expression::Primary(Primary::Identifier(id)) = &ra.left else {
                get_error!(
                    ra.left.location() => "Invalid register assignment lvalue",
                    ra.left.location() => error("Invalid register assignment lvalue")
                );
                return;
            };

            let Some(r_info) = env.registers.get(&id.value) else {
                get_error!(
                    id.coordinate => "Unknown register",
                    id.location() => error("Unknown register '{id}'")
                );
                return;
            };

            let width = r_info.width;
            let assigner =
                context.lower_expression(&ra.right, format!("{}_{id}", env.prefix), vec![], width);

            let assigner = match activation {
                Some(a) if !r_info.single_write => context.lower_expression(
                    &Expression::from(Expression::ternary(assigner, a, None::<Expression>)),
                    format!("{}_{id}", env.prefix),
                    vec![],
                    width
                ),
                _ => assigner
            };

            context.add(
                RoutingData::new(r_info.write_data.clone().at(&ra.coordinate), assigner)
                    .at(&ra.coordinate)
            );
            if let Some(v) = &r_info.write_enable {
                reg_writes.push(v.clone());
            }
        }
        ProcessStatement::IfStatement(r#if) => {
            let mut activation_signals = vec![None; r#if.else_ifs.len() + 2];
            let mut phis = vec![HashMap::new(); r#if.else_ifs.len() + 2];
            let mut writes = vec![Vec::new(); r#if.else_ifs.len() + 2];
            let mut conditions = Vec::with_capacity(r#if.else_ifs.len() + 1);
            if collect_block_writes(&r#if.then).len() > 0 {
                let sig = context.get_signal(format!("{}_WGATE", env.prefix), 1);
                context.add_sig_decl(&r#if.then.coordinate, sig.clone(), 1);
                activation_signals[0] = Some(sig);
            }
            phis[0] = synthesize_block(
                r#if.value.then,
                env,
                activation_signals[0].clone(),
                &mut writes[0],
                context
            );
            conditions.push(r#if.value.condition);
            for (i, (cond, then)) in r#if.value.else_ifs.into_iter().enumerate() {
                if collect_block_writes(&then).len() > 0 {
                    let sig = context.get_signal(format!("{}_WGATE", env.prefix), 1);
                    context.add_sig_decl(&then.coordinate, sig.clone(), 1);
                    activation_signals[i + 1] = Some(sig);
                }
                phis[i + 1] = synthesize_block(
                    then,
                    env,
                    activation_signals[i + 1].clone(),
                    &mut writes[i + 1],
                    context
                );
                conditions.push(cond);
            }

            // Let's make sure to synthesize the else if it does not exist
            if let Some(r#else) = r#if.value.els {
                let idx = activation_signals.len() - 1;
                if collect_block_writes(&r#else).len() > 0 {
                    let sig = context.get_signal(format!("{}_WGATE", env.prefix), 1);
                    context.add_sig_decl(&r#else.coordinate, sig.clone(), 1);
                    activation_signals[idx] = Some(sig);
                }
                phis[idx] = synthesize_block(
                    r#else,
                    env,
                    activation_signals[idx].clone(),
                    &mut writes[idx],
                    context
                );
            }
            // // So now we need to go through each condition and actually make them proper
            // let compiled_conditions = conditions.into_iter().map(|x| context.lower_expression()
            // ).collect::<Vec<_>>();
            // So now we need to go through each condition one by one, and make a signal that
            // properly encodes the condition -- and adding the not of the prior signals into the
            // and gate
            let mut selection_signals = Vec::new();
            let mut inverse_selection_signals: Vec<Rc<str>> = Vec::new();
            for (idx, cond) in conditions.into_iter().enumerate() {
                let mut and: Option<Expression> = None;
                for sel in inverse_selection_signals.iter() {
                    and = match and {
                        Some(x) => Some(
                            Expression::and(x, sel.clone().at(&cond.location()))
                                .at(&cond.location())
                                .into()
                        ),
                        None => Some(sel.clone().at(&cond.location()).into())
                    }
                }
                let loc = cond.location();
                let cond = match and {
                    Some(x) => Expression::and(cond, x).at(&loc).into(),
                    None => cond
                };
                let control_sig = context.get_signal(format!("{}_IF", env.prefix), 1);
                let inv_control_sig = context.get_signal(format!("{}_NIF", env.prefix), 1);
                // context.add_sig_decl(&cond.location(), control_sig.clone(), 1);

                let mut driven_outs = vec![];
                if activation_signals[idx].is_some() || !writes[idx].is_empty() {
                    match &activation {
                        Some(activation) => {
                            let generated_template = context
                                .project
                                .generators()
                                .and
                                .generate((1, 2), context.project);
                            let template =
                                context.import(generated_template.path(), &cond.location());
                            let mut sub_conns = vec![
                                context.a_conn(control_sig.clone().at(&cond.location())),
                                context.b_conn(activation.clone().at(&cond.location())),
                            ];
                            for w in writes[idx].iter() {
                                sub_conns.push(context.out_conn(w.clone().at(&cond.location())));
                            }
                            if let Some(a) = &activation_signals[idx] {
                                sub_conns.push(context.out_conn(a.clone().at(&cond.location())));
                            }
                            context.add_entity(
                                &cond.location(),
                                format!("{}_ACTIVE", env.prefix),
                                template,
                                sub_conns
                            );
                        }
                        None => {
                            for w in writes[idx].iter() {
                                driven_outs.push(Expression::from(w.clone().at(&cond.location())));
                            }
                            if let Some(a) = &activation_signals[idx] {
                                driven_outs.push(Expression::from(a.clone().at(&cond.location())));
                            }
                        }
                    }
                }

                let lowered =
                    context.lower_expression(&cond, format!("{}_IF", env.prefix), driven_outs, 1);
                context.add_sig_init(&cond.location(), control_sig.clone(), lowered);
                let invert = Expression::not(control_sig.clone().at(&cond.location()))
                    .at(&cond.location())
                    .into();
                let lowered =
                    context.lower_expression(&invert, format!("{}_NIF", env.prefix), vec![], 1);
                context.add_sig_init(&cond.location(), inv_control_sig.clone(), lowered);
                selection_signals.push(control_sig);
                inverse_selection_signals.push(inv_control_sig);
            }

            let control_sig = context.get_signal(format!("{}_ELSE", env.prefix), 1);
            let mut cond: Expression = inverse_selection_signals[0]
                .clone()
                .at(&r#if.coordinate)
                .into();
            for sig in inverse_selection_signals.iter().skip(1) {
                cond = Expression::and(cond, sig.clone().at(&r#if.coordinate))
                    .at(&r#if.coordinate)
                    .into();
            }
            let idx = activation_signals.len() - 1;
            let mut driven_outs = vec![];
            if activation_signals[idx].is_some() || !writes[idx].is_empty() {
                match &activation {
                    Some(activation) => {
                        let generated_template = context
                            .project
                            .generators()
                            .and
                            .generate((1, 2), context.project);
                        let template = context.import(generated_template.path(), &r#if.coordinate);
                        let mut sub_conns = vec![
                            context.a_conn(control_sig.clone().at(&r#if.coordinate)),
                            context.b_conn(activation.clone().at(&r#if.coordinate)),
                        ];
                        for w in writes[idx].iter() {
                            sub_conns.push(context.out_conn(w.clone().at(&r#if.coordinate)));
                        }
                        if let Some(a) = &activation_signals[idx] {
                            sub_conns.push(context.out_conn(a.clone().at(&r#if.coordinate)));
                        }
                        context.add_entity(
                            &r#if.coordinate,
                            format!("{}_ACTIVE", env.prefix),
                            template,
                            sub_conns
                        );
                    }
                    None => {
                        for w in writes[idx].iter() {
                            driven_outs.push(Expression::from(w.clone().at(&r#if.coordinate)));
                        }
                        if let Some(a) = &activation_signals[idx] {
                            driven_outs.push(Expression::from(a.clone().at(&r#if.coordinate)));
                        }
                    }
                }
            }
            let lowered =
                context.lower_expression(&cond, format!("{}_IF", env.prefix), driven_outs, 1);
            context.add_sig_init(&cond.location(), control_sig.clone(), lowered);
            selection_signals.push(control_sig);

            let true_phis = phis
                .iter()
                .flat_map(|x| x.keys().cloned())
                .collect::<HashSet<_>>();
            let mut phi_branches = HashMap::new();
            for phi in true_phis {
                let mut variants = vec![env.get(&phi).unwrap(); phis.len()];
                for (i, p) in phis.iter().enumerate() {
                    match p.get(&phi) {
                        Some(x) => variants[i] = x.clone(),
                        None => continue
                    }
                }
                phi_branches.insert(phi, variants);
            }
            env.phi(
                &r#if.coordinate,
                PhiNode {
                    controls: selection_signals,
                    selections: phi_branches
                },
                context
            );
        }
        ProcessStatement::MatchStatement(m) => {
            let mut default = HashMap::new();
            let skip_default = total_match(&stmt.attrs);
            let mut branches = Vec::new();
            let mut cases = Vec::new();

            for arm in &m.arms {
                if arm.conditions.is_empty() {
                    default = collect_block_writes(&arm.action);
                } else {
                    cases.push(
                        arm.conditions
                            .iter()
                            .filter_map(|x| {
                                if let Expression::Primary(Primary::String(bs)) = x {
                                    Some(bs.value.clone())
                                } else {
                                    let x_loc = x.location();
                                    get_error!(
                                        x_loc => "Unexpected match arm condition",
                                        x_loc => error("Unexpected match arm condition - all match arm conditions must be literals")
                                    ).eprint(&mut context.project.cache).unwrap();
                                    None
                                }
                            })
                            .collect::<Vec<_>>()
                    );
                    branches.push(collect_block_writes(&arm.action));
                }
            }
            let bit_count = cases
                .iter()
                .map(|x| x.iter().map(|y| y.len()).max().unwrap_or(0))
                .max()
                .unwrap_or(0);
            let report = DecoderReport::make_report(
                bit_count as u16,
                cases,
                parallel_match(&stmt.attrs),
                !skip_default
            );

            let has_default = report.default_type != DefaultType::NoDefault;
            let mut default_activation = None::<Rc<str>>;
            let mut default_phis = HashMap::new();
            let mut default_writes = Vec::new();
            // These are only necessary if a register is being written to in a given block
            let mut activation_signals = vec![None; report.true_codes.len()];
            let mut phis = vec![HashMap::new(); report.true_codes.len()];
            let mut writes = vec![Vec::new(); report.true_codes.len()];
            for (i, arm) in m.value.arms.into_iter().enumerate() {
                // We need an activation signal if we are writing
                // let needs_activation_signal = collect_block_writes(&arm.action).len() > 0;
                let active = if collect_block_writes(&arm.action).len() > 0 {
                    let sig = context.get_signal(format!("{}_WGATE", env.prefix), 1);
                    context.add_sig_decl(&arm.coordinate, sig.clone(), 1);
                    Some(sig)
                } else {
                    None::<Rc<str>>
                };

                if arm.conditions.is_empty() {
                    if i < report.true_codes.len() {
                        get_error!(
                            arm.coordinate => "Unexpected early default branch!",
                            arm.coordinate => error("Unexpected early default branch, all default branches must be the last branch in a match!")
                        )
                            .eprint(&mut context.project.cache)
                            .unwrap();
                        return;
                    }
                    default_phis = synthesize_block(
                        arm.value.action,
                        env,
                        active.clone(),
                        &mut default_writes,
                        context
                    );
                    default_activation = active;
                } else {
                    phis[i] = synthesize_block(
                        arm.value.action,
                        env,
                        active.clone(),
                        &mut writes[i],
                        context
                    );
                    activation_signals[i] = active;
                }
            }

            let true_phis = phis
                .iter()
                .flat_map(|x| x.keys().cloned())
                .chain(default_phis.keys().cloned())
                .collect::<HashSet<_>>();

            let mut control_sigs = vec![];
            for _ in 0..writes.len() {
                let sig = context.get_signal(format!("{}_CASE", env.prefix), 1);
                context.add_sig_decl(&m.coordinate, sig.clone(), 1);
                control_sigs.push(sig);
            }
            if has_default {
                let sig = context.get_signal(format!("{}_DFLT", env.prefix), 1);
                context.add_sig_decl(&m.coordinate, sig.clone(), 1);
                control_sigs.push(sig);
            }
            let mut phi_branches = HashMap::new();
            for phi in true_phis {
                let mut variants = vec![env.get(&phi).unwrap(); phis.len()];
                for (i, p) in phis.iter().enumerate() {
                    match p.get(&phi) {
                        Some(x) => variants[i] = x.clone(),
                        None => continue
                    }
                }
                if has_default {
                    match default_phis.get(&phi) {
                        Some(x) => variants.push(x.clone()),
                        None => variants.push(env.get(&phi).unwrap())
                    }
                }
                phi_branches.insert(phi, variants);
            }
            let width = report.width;

            // So now we just put this together
            let generated_template = context
                .project
                .generators()
                .decoder
                .generate(report, context.project);
            let template = context.import(generated_template.path(), &m.coordinate);
            let condition = context.lower_expression(
                &m.value.condition,
                format!("{}_MATCH", env.prefix),
                vec![],
                width
            );
            let mut conns = vec![context.peg_conn("Select", condition)];
            for (i, sig) in control_sigs.iter().enumerate() {
                if has_default && i == control_sigs.len() - 1 {
                    conns.push(context.blotter_conn("Default", sig.clone().at(&m.coordinate)))
                } else {
                    conns.push(
                        context.blotter_conn(format!("Case{i}"), sig.clone().at(&m.coordinate))
                    )
                }
            }
            for (i, writes) in writes.iter().enumerate().filter(|(_, x)| !x.is_empty()) {
                match &activation {
                    Some(s) => {
                        // We drive an and gate here

                        let generated_template = context
                            .project
                            .generators()
                            .and
                            .generate((1, 2), context.project);
                        let template = context.import(generated_template.path(), &m.coordinate);
                        let mut sub_conns = vec![
                            context.a_conn(control_sigs[i].clone().at(&m.coordinate)),
                            context.b_conn(s.clone().at(&m.coordinate)),
                            // context.out_conn(current.clone().at(&m.coordinate))
                        ];
                        for w in writes {
                            sub_conns.push(context.multiout_conn(w.clone().at(&m.coordinate)))
                        }
                        if let Some(a) = &activation_signals[i] {
                            sub_conns.push(context.multiout_conn(a.clone().at(&m.coordinate)));
                        }
                        context.add_entity(
                            &m.coordinate,
                            format!("{}_ACTIVE", env.prefix),
                            template,
                            sub_conns
                        );
                    }
                    None => {
                        for w in writes {
                            conns.push(
                                context
                                    .blotter_conn(format!("Case{i}"), w.clone().at(&m.coordinate))
                            )
                        }
                        if let Some(a) = &activation_signals[i] {
                            conns.push(
                                context
                                    .blotter_conn(format!("Case{i}"), a.clone().at(&m.coordinate))
                            );
                        }
                    }
                }
            }

            for (i, activations) in activation_signals.iter().enumerate() {
                let Some(current) = activations else {
                    continue;
                };
                if !writes[i].is_empty() {
                    // The previous loop already set up our activation signals
                    continue;
                }
                match &activation {
                    Some(s) => {
                        // So now we need to drive this with a custom activation signal
                        let generated_template = context
                            .project
                            .generators()
                            .and
                            .generate((1, 2), context.project);
                        let template = context.import(generated_template.path(), &m.coordinate);
                        let sub_conns = [
                            context.a_conn(control_sigs[i].clone().at(&m.coordinate)),
                            context.b_conn(s.clone().at(&m.coordinate)),
                            context.out_conn(current.clone().at(&m.coordinate))
                        ];
                        context.add_entity(
                            &m.coordinate,
                            format!("{}_ACTIVE", env.prefix),
                            template,
                            sub_conns
                        );
                    }
                    None => conns.push(
                        context.blotter_conn(format!("Case{i}"), current.clone().at(&m.coordinate))
                    )
                }
            }

            if !default_writes.is_empty() {
                match &activation {
                    Some(s) => {
                        // We drive an and gate here

                        let generated_template = context
                            .project
                            .generators()
                            .and
                            .generate((1, 2), context.project);
                        let template = context.import(generated_template.path(), &m.coordinate);
                        let mut sub_conns = vec![
                            context.a_conn(
                                control_sigs[control_sigs.len() - 1]
                                    .clone()
                                    .at(&m.coordinate)
                            ),
                            context.b_conn(s.clone().at(&m.coordinate)),
                            // context.out_conn(current.clone().at(&m.coordinate))
                        ];
                        for w in default_writes {
                            sub_conns.push(context.multiout_conn(w.clone().at(&m.coordinate)))
                        }
                        if let Some(a) = &default_activation {
                            sub_conns.push(context.multiout_conn(a.clone().at(&m.coordinate)));
                        }
                        context.add_entity(
                            &m.coordinate,
                            format!("{}_ACTIVE", env.prefix),
                            template,
                            sub_conns
                        );
                    }
                    None => {
                        for w in default_writes {
                            conns.push(context.blotter_conn("Default", w.clone().at(&m.coordinate)))
                        }
                        if let Some(a) = &default_activation {
                            conns
                                .push(context.blotter_conn("Default", a.clone().at(&m.coordinate)));
                        }
                    }
                }
            } else if let Some(current) = default_activation {
                match &activation {
                    Some(s) => {
                        // So now we need to drive this with a custom activation signal
                        let generated_template = context
                            .project
                            .generators()
                            .and
                            .generate((1, 2), context.project);
                        let template = context.import(generated_template.path(), &m.coordinate);
                        let sub_conns = [
                            context.a_conn(
                                control_sigs[control_sigs.len() - 1]
                                    .clone()
                                    .at(&m.coordinate)
                            ),
                            context.b_conn(s.clone().at(&m.coordinate)),
                            context.out_conn(current.clone().at(&m.coordinate))
                        ];
                        context.add_entity(
                            &m.coordinate,
                            format!("{}_ACTIVE", env.prefix),
                            template,
                            sub_conns
                        );
                    }
                    None => conns.push(
                        context.blotter_conn(format!("Default"), current.clone().at(&m.coordinate))
                    )
                }
            }

            context.add_entity(
                &m.coordinate,
                format!("{}_MATCH", env.prefix),
                template,
                conns
            );

            // Finally let's just lay out the phi node after doing all that
            env.phi(
                &m.coordinate,
                PhiNode {
                    controls: control_sigs,
                    selections: phi_branches
                },
                context
            );
        }
        ProcessStatement::Block(blk) => {
            let to_update = synthesize_block(blk, env, activation, reg_writes, context);
            // Now that we have all the phi updates here, lets have some fun :3
            for (k, v) in to_update {
                env.update_from(Coordinate::default(), k, v, context);
            }
        }
        ProcessStatement::Error => { /* Do nothing here */ }
        ProcessStatement::Empty => { /* Do nothing here */ }
        ProcessStatement::ConstantStatement(_) => unreachable!(),
        ProcessStatement::ForLoop(_) => unreachable!()
    }
}

fn synthesize_block<'p>(
    blk: Block,
    env: &mut ProcessEnvironment,
    activation: Option<Rc<str>>, /* This is a signal that determines whether or not this
                                  * statement is active */
    reg_writes: &mut Vec<Rc<str>>,
    context: &mut ModuleGenerationContext
) -> HashMap<Rc<str>, Variable> {
    env.enter();
    context.enter_scope();
    for stmt in blk.value {
        synthesize_process_statement(stmt, env, activation.clone(), reg_writes, context);
    }

    context.leave_scope();
    env.leave()
}

// Time for the genuine hell procedural synthesis will be, this goes all the way at the bottom
pub fn synthesize_process(process: Process, context: &mut ModuleGenerationContext) {
    // Let's first collect the registers
    let register_info = collect_register_information(&process, context);
    context.enter_scope();
    for (k, v) in register_info.iter() {
        context.set_rename(k.clone(), v.read_data.clone().at(&v.location).into());
    }
    let name = process.value.name;
    let mut env = ProcessEnvironment::new(&register_info, &name.value);

    for stmt in process.value.body.into_iter() {
        match stmt.original {
            UnconditionalProcessStatement::Routing(mut rt) => {
                // We lower this like we'd lower any normal routing statement?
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
                rt.left = context.lower_expression(&rt.left, "__RT", vec![], width);
                rt.right = context.lower_expression(&rt.right, "__RT", vec![], width);
                context.add_attributed(rt, stmt.attrs);
            }
            UnconditionalProcessStatement::RegisterDeclaration(_) => {
                // All registers have already been hdled
                continue;
            }
            UnconditionalProcessStatement::RegisterInitialization(_) => {
                // All registers have already been handled
                continue;
            }
            UnconditionalProcessStatement::General(g) => {
                let attributed = AttributedProcessStatement {
                    attrs: stmt.attrs,
                    original: g
                };
                let mut reg_writes = Vec::new();
                synthesize_process_statement(attributed, &mut env, None, &mut reg_writes, context);
                for rw in reg_writes {
                    context.add(RoutingData::new(rw, BitString::from_binary("1")))
                }
            }
        }
    }
    context.leave_scope();
}
