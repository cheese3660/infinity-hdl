use crate::{
    module::{GenericResolutionError, Module, PortLocation, StructuralModule, StructuralPort},
    netlist::{LocalNetId, LocalNetMember, merge_nets},
    project::{CircularDependency, ModuleImportError, Project},
    world_builder::BaseWorld,
};
use chumsky::container::Container;
use ihdl_common::{
    Coordinate,
    Locatable,
    ast::{
        Attribute,
        Attributed,
        BinaryOperation,
        Connection,
        ConnectionData,
        ConnectionType,
        EntityStatement,
        EntityStatementData,
        Expression,
        GenericParameter,
        GenericParameterData,
        Ident,
        ImportStatement,
        ImportStatementData,
        PortDir,
        PortStatement,
        PortStatementData,
        Primary,
        RoutingStatement,
        SignalDeclaration,
        SignalDeclarationData,
        SignalInitialization,
        SignalInitializationData,
        SynthType,
    },
    get_error,
    structural::{StructuralModuleDeclaration, StructuralModuleStatement},
};
use logos::Source;
use smallvec::SmallVec;
use std::{collections::HashMap, rc::Rc};

// What is the goal of this?
// To lower stuff into their first form that is all the modules local nets
pub(crate) struct LocalLoweringContext<'a, C: BaseWorld> {
    project: &'a mut Project<C>,
    tree: Rc<StructuralModuleDeclaration>,
    name: Rc<str>,
    imports: HashMap<Rc<str>, Rc<Module<C>>>,
    // The coordinate is to track down multiple instantiation cases
    instantiations: HashMap<Rc<str>, (Rc<str>, HashMap<Rc<str>, u16>, Coordinate)>,
    local_nets: Vec<Vec<LocalNetMember>>,
    ports: Vec<StructuralPort>,
    // We always save local_net_id 0 for the `one` net

    // This contains a list of all named signals as they are being tracked
    named_signals: HashMap<Rc<str>, Vec<LocalNetId>>,
    circ_deps: Vec<CircularDependency>,
    definitions: HashMap<Rc<str>, Coordinate>
}

impl<'a, C: BaseWorld> LocalLoweringContext<'a, C> {
    fn new(
        project: &'a mut Project<C>,
        tree: Rc<StructuralModuleDeclaration>,
        name: Rc<str>
    ) -> Self {
        Self {
            project,
            tree,
            name,
            imports: HashMap::new(),
            instantiations: HashMap::new(),
            local_nets: vec![vec![LocalNetMember::One]],
            ports: vec![],
            named_signals: HashMap::new(),
            circ_deps: Vec::new(),
            definitions: HashMap::new()
        }
    }

    fn handle_import(&mut self, stmt: &ImportStatement) {
        let ImportStatement {
            coordinate,
            value:
                ImportStatementData {
                    import_path,
                    name: Ident { value: name, .. }
                }
        } = stmt;
        let (result, mut circ_deps) = self.project.resolve_module(Rc::clone(import_path));
        match result {
            Ok(o) => {
                // TODO: Handle duplicate import aliases
                self.imports.insert(stmt.name.value.clone(), Rc::clone(&o));
            }
            Err(e) => match e {
                ModuleImportError::ModuleNotFound => {
                    get_error!(
                        coordinate => "Module not found",
                        coordinate => error("Module '{import_path}' not found!"))
                    .eprint(&mut self.project.cache)
                    .unwrap();
                }
                ModuleImportError::CircularDependency => {
                    if import_path.as_ref() == self.name.as_ref() {
                        get_error!(
                            coordinate => "Circular dependency",
                            coordinate => error("Importing '{import_path}' would cause a circular dependency")
                        )
                            .eprint(&mut self.project.cache)
                            .unwrap();
                    } else {
                        self.circ_deps.push(CircularDependency {
                            name: Rc::clone(import_path),
                            import_path: vec![coordinate.clone()]
                        })
                    }
                }
            }
        }

        for mut circ_dep in circ_deps {
            if circ_dep.name.as_ref() == self.name.as_ref() {
                let mut builder = coordinate.start_error("Circular dependency").with_label(
                    coordinate.error_addendum(
                        format!("Importing '{import_path}' would cause a circular dependency"),
                        0
                    )
                );

                let mut order = 1;
                while circ_dep.import_path.len() > 0 {
                    let latest = circ_dep.import_path.pop().unwrap();
                    builder = builder.with_label(latest.note_addendum("Imported from here", order));
                    order += 1;
                }
                builder.finish().eprint(&mut self.project.cache).unwrap();
            } else {
                circ_dep.import_path.push(coordinate.clone());
                self.circ_deps.push(circ_dep);
            }
        }
    }

    fn get_range_bounds(&mut self, node: &Expression) -> (u16, u16) {
        // This does require a bit more work after the AST move
        match node {
            Expression::Primary(Primary::Number(n)) => match u16::try_from(n.value) {
                Ok(v) => (v, v),
                Err(_) => {
                    get_error!(n.coordinate => "Out of range integer", n.coordinate => error("{} is out of range for a port width", n.value)).eprint(&mut self.project.cache).unwrap();
                    (0, 0)
                }
            },
            Expression::Binary(b) => match b.op {
                BinaryOperation::Range => match (&b.left, &b.right) {
                    (
                        Expression::Primary(Primary::Number(from)),
                        Expression::Primary(Primary::Number(down_to))
                    ) => {
                        let from = match u16::try_from(from.value) {
                            Ok(v) => v,
                            Err(_) => {
                                get_error!(from.coordinate => "Out of range integer", from.coordinate => error("{} is out of range for a port width", from.value)).eprint(&mut self.project.cache).unwrap();
                                0
                            }
                        };
                        let down_to = match u16::try_from(down_to.value) {
                            Ok(v) => v,
                            Err(_) => {
                                get_error!(down_to.coordinate => "Out of range integer", down_to.coordinate => error("{} is out of range for a port width", down_to.value)).eprint(&mut self.project.cache).unwrap();
                                0
                            }
                        };
                        (from, down_to)
                    }
                    _ => unreachable!()
                },
                _ => unreachable!()
            },
            _ => unreachable!() // Unreachable as structural validation would've prevented this
        }
    }

    fn get_type_size(&mut self, node: &SynthType) -> u16 {
        match node {
            SynthType::Base(_) => 1,
            SynthType::Vector(v) => {
                let (from, down_to) = self.get_range_bounds(&v.bounds);
                if down_to != 0 {
                    get_error!(
                        v.coordinate => "Unsupported range",
                        v.coordinate => error ("Structural IHDL only supports ranges down to
                        0"))
                    .eprint(&mut self.project.cache)
                    .unwrap();
                }
                // Return from + 1 in case there is an error
                from + 1
            }
            SynthType::Array(_) => unreachable!()
        }
    }

    fn check_duplicate(&mut self, loc: &Coordinate, name: &Rc<str>) -> bool {
        if let Some(c) = self.definitions.get(name) {
            get_error!(
                loc => "Duplicate definition",
                loc => error("Duplicate definition: '{name}'"),
                c => note("'{name}' was originally defined here")
            )
            .eprint(&mut self.project.cache)
            .unwrap();
            true
        } else {
            false
        }
    }

    fn get_attribute_number(&mut self, attr: &Attribute) -> Option<i32> {
        if attr.args.len() == 0 {
            None
        } else if attr.args.len() > 1 {
            get_error!(
                attr.coordinate => "Unexpected number of arguments to a port location attribute",
                attr.coordinate => error("Got {} arguments for the port location attribute '{}', expected 1", attr.args.len(), attr.name)
            )
            .eprint(&mut self.project.cache)
            .unwrap();
            None
        } else {
            match &attr.args[0] {
                Expression::Primary(Primary::Number(n)) => match i32::try_from(n.value) {
                    Ok(v) => Some(v),
                    Err(e) => {
                        get_error!(
                            n.coordinate => "Argument out of bounds for a port location attribute",
                            n.coordinate => error("Argument {} out of bounds for the port location attribute '{}'", n.value, attr.name)
                        )
                        .eprint(&mut self.project.cache)
                        .unwrap();
                        None
                    }
                },
                v => {
                    let v_loc = v.location();
                    get_error!(
                        v_loc => "Expected integer literal for port location attribute",
                        attr.location() => error("Expected integer literal for port location attribute '{}'", attr.name)
                    )
                    .eprint(&mut self.project.cache)
                    .unwrap();
                    None
                }
            }
        }
    }

    fn get_port_location(&mut self, attrs: &[Attribute]) -> PortLocation {
        for attr in attrs {
            match attr.name.value.as_ref() {
                "left" => return PortLocation::Left(self.get_attribute_number(attr)),
                "right" => return PortLocation::Right(self.get_attribute_number(attr)),
                "top" => return PortLocation::Top(self.get_attribute_number(attr)),
                "bottom" => return PortLocation::Bottom(self.get_attribute_number(attr)),
                _ => continue
            }
        }
        PortLocation::Auto
    }

    fn get_port_multinet(&mut self, attrs: &[Attribute]) -> bool {
        attrs.iter().any(|x| x.name.value.as_ref() == "multinet")
    }

    fn handle_port(&mut self, port_stmt: &PortStatement, attrs: &[Attribute]) {
        let PortStatement {
            coordinate,
            value:
                PortStatementData {
                    direction,
                    name:
                        Ident {
                            value: name,
                            coordinate: name_loc
                        },
                    ty
                }
        } = port_stmt;
        if self.check_duplicate(name_loc, name) {
            return;
        }

        self.definitions.insert(name.clone(), coordinate.clone());
        let loc = self.get_port_location(attrs);
        let multinet = self.get_port_multinet(attrs);

        if multinet && direction.value != PortDir::Out {
            let attr = attrs
                .iter()
                .filter(|x| x.name.value.as_ref() == "multinet")
                .collect::<Vec<_>>()[0];
            get_error!(
                coordinate => "Only out ports can be multinet",
                attr.coordinate => error("#[multinet] found on non-out port"),
                direction.coordinate => note("Port is defined as '{direction}'")
            )
            .eprint(&mut self.project.cache)
            .unwrap();
        }

        let size = self.get_type_size(ty);
        // Now let's create size local nets
        let mut nets = vec![];
        for i in 0..size {
            nets.push(LocalNetId(self.local_nets.len()));
            self.local_nets.push(vec![LocalNetMember::Port {
                name: Rc::clone(name),
                bit: i
            }]);
        }
        self.named_signals.insert(name.clone(), nets);
        self.ports.push(StructuralPort {
            name: Rc::clone(name),
            definition_location: coordinate.clone(),
            direction: direction.value,
            size,
            location: loc,
            allow_multi_net: multinet
        })
    }

    fn handle_signal(&mut self, ty: &SignalDeclaration) {
        let SignalDeclaration {
            coordinate,
            value:
                SignalDeclarationData {
                    name:
                        Ident {
                            value: name,
                            coordinate: name_loc
                        },
                    ty
                }
        } = ty;
        if self.check_duplicate(name_loc, name) {
            return;
        }
        self.definitions.insert(name.clone(), coordinate.clone());
        let size = self.get_type_size(ty);
        let mut nets = vec![];
        for _ in 0..size {
            nets.push(LocalNetId(self.local_nets.len()));
            self.local_nets.push(vec![]);
        }
        self.named_signals.insert(name.clone(), nets);
    }

    // How do we want to handle expressions with an explicit `*`, especially where they can make
    // a range ambiguous
    // I think we can just disallow concat'ing with `*` except if we have an explicit target size
    // That would make sense for the concatenation - and only at the top level then

    fn alias(
        &mut self,
        loc: &Coordinate,
        left: &Expression,
        right: &Expression,
        target_size: Option<u16>
    ) -> Option<Vec<Option<LocalNetId>>> {
        let lhs_handled = self.handle_expression(left, None);
        let rhs_handled = self.handle_expression(
            right,
            match &lhs_handled {
                Some(v) => Some(v.len() as u16),
                None => None
            }
        );

        match (lhs_handled, rhs_handled) {
            (Some(a), Some(b)) => {
                if a.len() != b.len() {
                    get_error!(
                        loc => "Cannot alias signals of different lengths",
                        left.location() => error("Signal has length {}", a.len()),
                        right.location() => error("Signal has length {}", b.len())
                    )
                    .eprint(&mut self.project.cache)
                    .unwrap();
                    // Since this is undefined, returning the first one is valid
                    Some(a)
                } else {
                    // Atomic merge time!
                    // Some(self.merge_all_nets(a, b))
                    Some(merge_nets(
                        &mut self.local_nets,
                        a.as_slice(),
                        b.as_slice(),
                        |to, from| {
                            to.append(from);
                        },
                        |remap| {
                            for v in self.named_signals.values_mut() {
                                for id in v.iter_mut() {
                                    *id = remap[id.0];
                                }
                            }
                        }
                    ))
                }
            }
            (Some(a), None) => Some(a),
            (None, Some(b)) => Some(b),
            (None, None) => match target_size {
                Some(ts) => Some(vec![None; ts as usize]),
                None => {
                    get_error!(
                        loc => "Cannot alias 2 no connects without known target length",
                        left.location() => error("No connect"),
                        right.location() => error("No connect")
                    )
                    .eprint(&mut self.project.cache)
                    .unwrap();
                    None
                }
            }
        }
    }

    fn handle_expression(
        &mut self,
        expr: &Expression,
        target_size: Option<u16>
    ) -> Option<Vec<Option<LocalNetId>>> {
        // let loc = expr.coordinate.clone();
        let loc = expr.location();

        match expr {
            Expression::Primary(Primary::Identifier(i)) => {
                if let Some(nets) = self.named_signals.get(i.as_ref()) {
                    Some(nets.iter().map(|x| Some(LocalNetId(x.0))).collect())
                } else {
                    get_error!(
                        loc => "Unknown signal",
                        loc => error("Unknown signal '{i}'")
                    )
                    .eprint(&mut self.project.cache)
                    .unwrap();
                    match target_size {
                        Some(s) => Some(vec![None; s as usize]),
                        None => None
                    }
                }
            }
            Expression::Primary(Primary::String(bs)) => Some({
                let mut vec = Vec::new();
                for i in 0..bs.bits.len() {
                    if bs.bits[i] && !bs.dont_care[i] {
                        vec.push(Some(LocalNetId(0)));
                    } else {
                        vec.push(None);
                    }
                }
                vec
            }),
            Expression::Primary(Primary::NoConnect(_)) => match target_size {
                Some(s) => Some(vec![None; s as usize]),
                None => None
            },
            Expression::Binary(binop) => match binop.op {
                BinaryOperation::Index => {
                    let range = &binop.right;
                    let (mut from, mut down_to) = self.get_range_bounds(range);
                    if down_to > from {
                        get_error!(
                                loc => "Reversed indexing",
                                range.location() => error("{down_to} > {from} which is in reverse order")
                            )
                            .eprint(&mut self.project.cache)
                            .unwrap();
                        // Let's swap the order here after reporting the error
                        (down_to, from) = (from, down_to)
                    };
                    let base_signal = self.handle_expression(&binop.left, Some(from + 1));
                    match base_signal {
                        Some(b) => {
                            if from >= b.len() as u16 {
                                get_error!(
                                    loc => "Vector index out of range",
                                    range.location() => error("Vector index {from} out of range"),
                                    binop.left.location() => note("This has range [{}:0]", b.len() - 1)
                                )
                                    .eprint(&mut self.project.cache)
                                    .unwrap();
                            }
                            if down_to >= b.len() as u16 {
                                get_error!(
                                loc => "Vector index out of range",
                                    range.location() => error("Vector index {down_to} out of range"),
                                    binop.left.location() => note("This has range [{}:0]", b.len() - 1)
                            )
                                    .eprint(&mut self.project.cache)
                                    .unwrap();
                            }
                            // In this case let's just pretend to extend the vector so that this is
                            // the only error
                            let in_range_downto = down_to.min((b.len() - 1) as u16);
                            let in_range_from = from.min((b.len() - 1) as u16);
                            let mut subvec =
                                b[in_range_downto as usize..=in_range_from as usize].to_vec();
                            while subvec.len() < ((from - down_to) + 1) as usize {
                                subvec.push(None);
                            }
                            Some(subvec)
                        }
                        None => {
                            // Unreachable as we pass in a target size for the vector so we should
                            // Just be getting a range always
                            unreachable!()
                        }
                    }
                }
                BinaryOperation::Concatenate => {
                    let lhs_handled = self.handle_expression(&binop.left, None);
                    let rhs_handled = self.handle_expression(&binop.right, None);

                    match (lhs_handled, rhs_handled) {
                        (Some(a), Some(mut b)) => {
                            b.extend(a);
                            Some(b)
                        }
                        (Some(mut a), None) => match target_size {
                            Some(ts) => {
                                while a.len() < ts as usize {
                                    // We insert at the beginning because A is in the upper bits
                                    // here
                                    a.insert(0, None)
                                }
                                Some(a)
                            }
                            None => {
                                get_error!(
                                loc => "Cannot concatenate with no connect without known target size",
                                binop.right.location() => error("No connect"),
                                binop.left.location() => note("Known signal")
                            )
                                    .eprint(&mut self.project.cache)
                                    .unwrap();
                                None
                            }
                        },
                        (None, Some(mut b)) => match target_size {
                            Some(ts) => {
                                while b.len() < ts as usize {
                                    // We insert at the beginning here
                                    b.push(None)
                                }
                                Some(b)
                            }
                            None => {
                                get_error!(
                                loc => "Cannot concatenate with no connect without known target size",
                                binop.left.location() => error("No connect"),
                                binop.right.location() => note("Known signal")
                            )
                                    .eprint(&mut self.project.cache)
                                    .unwrap();
                                None
                            }
                        },
                        (None, None) => match target_size {
                            Some(s) => Some(vec![None; s as usize]),
                            None => None
                        }
                    }
                }
                BinaryOperation::Alias => {
                    self.alias(&binop.coordinate, &binop.left, &binop.right, target_size)
                }
                _ => unreachable!()
            },
            _ => unreachable!()
        }
    }

    fn handle_inferred_signal(&mut self, inferred: &SignalInitialization) {
        let SignalInitialization {
            coordinate,
            value:
                SignalInitializationData {
                    name:
                        Ident {
                            value: name,
                            coordinate: name_loc
                        },
                    init
                }
        } = inferred;
        if self.check_duplicate(name_loc, name) {
            return;
        }
        let from_signals = self.handle_expression(init, None);
        let Some(to_store) = from_signals else {
            get_error!(
                coordinate => "Cannot infer signal type",
                init.location() => error("This signal does not have a set size")
            )
            .eprint(&mut self.project.cache)
            .unwrap();
            return;
        };
        self.definitions.insert(name.clone(), coordinate.clone());
        // self.named_signals.insert(name.clone(), to_store);
        // Now we have to assign a net id to each one that wasn't stored, as it may indeed become
        // connected somewhere
        let mut result = Vec::new();
        for i in to_store {
            match i {
                Some(v) => result.push(v),
                None => {
                    result.push(LocalNetId(self.local_nets.len()));
                    self.local_nets.push(vec![]);
                }
            }
        }
        self.named_signals.insert(name.clone(), result);
    }

    fn handle_routing(&mut self, routing: &RoutingStatement) {
        self.alias(&routing.coordinate, &routing.left, &routing.right, None);
    }

    fn handle_generics(
        &mut self,
        generics: &Vec<GenericParameter>
    ) -> HashMap<Rc<str>, (u16, Coordinate)> {
        let mut map: HashMap<Rc<str>, (u16, Coordinate)> = HashMap::new();
        for generic in generics {
            let GenericParameter {
                coordinate,
                value:
                    GenericParameterData {
                        name,
                        value: Expression::Primary(Primary::Number(value))
                    }
            } = generic
            else {
                unreachable!()
            };

            let value = match u16::try_from(value.value) {
                Ok(v) => v,
                Err(_) => {
                    get_error!(
                        value.coordinate => "Out of range generic parameter",
                        value.coordinate => error("{} is out of range for a generic parameter!", value)
                    ).eprint(&mut self.project.cache).unwrap();
                    continue;
                }
            };

            if let Some((_, old_loc)) = map.get(name.as_ref()) {
                get_error!(
                    coordinate => "Duplicate generic",
                    coordinate => error("Duplicate generic parameter '{name}'"),
                    old_loc => note("'{name}' was originally supplied here")
                )
                .eprint(&mut self.project.cache)
                .unwrap();
                continue;
            }

            map.insert(name.value.clone(), (value, generic.coordinate.clone()));
        }
        map
    }

    // This handles the core part of parsing a connection in this system
    fn handle_connections(
        &mut self,
        connections: &Vec<Connection>,
        get_size: impl Fn(&Rc<str>) -> Option<u16>,
        allow_multi: impl Fn(&Rc<str>) -> bool,
        on_no_port: impl Fn(&mut Self, &Rc<str>, (&Coordinate, &Coordinate, &Coordinate)),
        on_disallowed_multi: impl Fn(&mut Self, &Rc<str>, (&Coordinate, &Coordinate, &Coordinate)),
        on_mismatched_size: impl Fn(&mut Self, &Rc<str>, u16, (&Coordinate, &Coordinate, &Coordinate))
    ) -> Vec<(Rc<str>, Vec<Option<LocalNetId>>, bool)> {
        let mut result = Vec::with_capacity(connections.len());
        let mut map: HashMap<Rc<str>, Coordinate> = HashMap::new();
        for connection in connections.iter() {
            let Connection {
                coordinate,
                value:
                    ConnectionData {
                        ty,
                        name:
                            Ident {
                                value: name,
                                coordinate: name_loc
                            },
                        connection
                    }
            } = connection;

            let first = if let Some(old_loc) = map.insert(name.clone(), name_loc.clone()) {
                if *ty != ConnectionType::MultiNet {
                    get_error!(
                        coordinate => "Duplicate connection",
                        coordinate => error("Duplicate connection for '{name}'"),
                        old_loc => note("'{name}' was originally connected here")
                    )
                    .eprint(&mut self.project.cache)
                    .unwrap();
                    continue;
                } else {
                    false
                }
            } else {
                true
            };

            let locations = (coordinate, name_loc, &connection.location());

            // Swap around these 2 lines because
            // allow_multi has an invariant insofar as the port exists first
            let Some(size) = get_size(name) else {
                on_no_port(self, name, locations);
                continue;
            };

            if *ty == ConnectionType::MultiNet && !allow_multi(name) {
                on_disallowed_multi(self, name, locations);
                continue;
            };

            let values = if let Some(values) = self.handle_expression(connection, Some(size)) {
                values
            } else {
                vec![None; size as usize]
            };

            if values.len() != size as usize {
                on_mismatched_size(self, name, values.len() as u16, locations);
                continue;
            }

            result.push((Rc::clone(name), values, !first));
        }
        result
    }

    fn handle_instantiation(
        &mut self,
        // loc: Coordinate,
        // name: &Rc<str>,
        // module: &Rc<str>,
        // generics: &Vec<Node>,
        // connections: &Vec<Node>
        stmt: &EntityStatement
    ) {
        let EntityStatement {
            coordinate,
            value:
                EntityStatementData {
                    name:
                        Ident {
                            value: name,
                            coordinate: name_loc
                        },
                    template:
                        Ident {
                            value: module,
                            coordinate: module_loc
                        },
                    generics,
                    connections
                }
        } = stmt;

        // First we check if there already is an instantiation with this name
        if let Some((_, _, old_loc)) = self.instantiations.get(name) {
            get_error!(
                coordinate => "Duplicate instantiation",
                name_loc => error("Duplicate instantiation of '{name}'"),
                old_loc => note("'{name}' was already instantiated here")
            )
            .eprint(&mut self.project.cache)
            .unwrap();
            return;
        }
        // Then we check if the module is actually correct
        let Some(template) = self.imports.get(module) else {
            get_error!(
                coordinate => "Unknown module",
                module_loc => error("Unknown module: '{module}'")
            )
            .eprint(&mut self.project.cache)
            .unwrap();
            return;
        };
        let template = Rc::clone(template);

        let combined_generics = self.handle_generics(generics);
        let generics = combined_generics
            .iter()
            .map(|(x, (y, z))| (Rc::clone(x), *y))
            .collect::<HashMap<_, _>>();
        let generic_locs = combined_generics
            .iter()
            .map(|(x, (y, z))| (Rc::clone(x), z.clone()))
            .collect::<HashMap<_, _>>();

        // Let's insert the instantiation with the proper information before moving forwards
        self.instantiations.insert(
            Rc::clone(name),
            (Rc::clone(module), generics.clone(), coordinate.clone())
        );

        match template.as_ref() {
            Module::Builtin(builtin) => {
                let bpath = builtin.path();
                let (ports, errors) = builtin.resolve_ports(&generics, &self.project.config);
                // This is where we note all the generic errors first
                for error in errors {
                    match error {
                        GenericResolutionError::MissingRequired(name) => {
                            get_error!(
                                coordinate => "Missing required generic parameter",
                                coordinate => error("Missing required parameter '{name}' for {bpath}")
                            )
                                .eprint(&mut self.project.cache)
                                .unwrap();
                        }
                        GenericResolutionError::OutOfBounds {
                            which,
                            lower_bound,
                            upper_bound
                        } => {
                            let which_loc = generic_locs.get(&Rc::from(which)).unwrap();
                            get_error!(
                                coordinate => "Generic parameter out of bounds",
                                which_loc => error("Generic parameter '{which}' out of bounds for '{bpath}', {lower_bound} <= '{which}' <= {upper_bound}")
                            )
                                .eprint(&mut self.project.cache)
                                .unwrap();
                        }
                        GenericResolutionError::Unknown(which) => {
                            let which_loc = generic_locs.get(&which).unwrap();
                            get_error!(
                                coordinate => "Unknown generic parameter",
                                which_loc => error("Generic parameter '{which}' is not recognized by '{bpath}'")
                            )
                                .eprint(&mut self.project.cache)
                                .unwrap();
                        }
                    }
                }
                // Now that we've printed all the generic errors, let's set up the ports
                let port_map = ports
                    .iter()
                    .map(|spec| (Rc::from(spec.name), (spec.direction, spec.width)))
                    .collect::<HashMap<Rc<str>, _>>();

                for (port, signals, multi) in self.handle_connections(
                    connections,
                    |name| port_map.get(name).map(|(_, s)| *s),
                    |name| {
                        !builtin.disable_multiout()
                            && port_map
                            .get(name)
                            .map(|(d, _)| *d == PortDir::Out)
                            .unwrap_or(false)
                    },
                    |this, name, (full, n, vec)| {
                        get_error!(
                            full => "Unknown port",
                            n => error("Port '{name}' does not exist for {bpath}")
                        )
                            .eprint(&mut this.project.cache)
                            .unwrap()
                    },
                    |this, name, (full, n, vec)| {
                        get_error!(
                            full => "Unexpected multi-net connection",
                            n => error("Port '{name}' is not a valid multi-net port on {bpath}")
                        )
                            .eprint(&mut this.project.cache)
                            .unwrap()
                    },
                    |this, name, sz, (full, n, vec)| {
                        get_error!(
                            full => "Mismatched connection sizes",
                            vec => error("This signal is of length {}", sz),
                            n => note("'{name}' is of length {} for {bpath}", port_map.get(name).map(|(_, s)| *s).unwrap_or(0))
                        )
                            .eprint(&mut this.project.cache)
                            .unwrap()
                    },
                ) {
                    for (pin, member) in signals.iter().enumerate() {
                        if let Some(id) = *member {
                            self.local_nets[id.0].push(
                                if multi {
                                    LocalNetMember::InstanceMulti {
                                        name: Rc::clone(name),
                                        port: Rc::clone(&port),
                                        bit: pin as u16,
                                    }
                                } else {
                                    LocalNetMember::Instance {
                                        name: Rc::clone(name),
                                        port: Rc::clone(&port),
                                        bit: pin as u16,
                                    }
                                }
                            )
                        }
                    }
                }
            }
            Module::Structural(structural) => {
                // TODO: Combine this and the previous section
                // We now have to first dump an error list about using generics here
                for (name, (_, location)) in combined_generics {
                    get_error!(
                        location => "Use of generic on structural module",
                        location => error("Cannot use generic '{name}' on structural module '{module}' as SIHDL does not support user-defined generics")
                    )
                        .eprint(&mut self.project.cache)
                        .unwrap();
                }
                // And now we go crazy
                let ports = structural
                    .port_specs
                    .iter()
                    .map(|x| {
                        (
                            Rc::clone(&x.name),
                            (x.size, x.definition_location.clone(), x.allow_multi_net)
                        )
                    })
                    .collect::<HashMap<Rc<str>, _>>();
                for (port, signals, multi) in self.handle_connections(
                    connections,
                    |name| ports.get(name).map(|(size, _, _)| *size),
                    |name| {
                        ports
                            .get(name)
                            .map(|(_, _, multi)| *multi)
                            .unwrap_or_default()
                    },
                    |this, name, (full, n, vec)| {
                        get_error!(
                            full => "Unknown port",
                            n => error("Port '{name}' does not exist for {module}")
                        )
                        .eprint(&mut this.project.cache)
                        .unwrap()
                    },
                    |this, name, (full, n, vec)| {
                        let (_, loc, _) = ports.get(name).unwrap();
                        get_error!(
                            full => "Unexpected multi-net connection",
                            n => error("Multinet connection on port '{name}'"),
                            loc => note("Port '{name}' is not defined with #[multinet]")
                        )
                        .eprint(&mut this.project.cache)
                        .unwrap()
                    },
                    |this, name, sz, (full, n, vec)| {
                        let (sz2, loc, _) = ports.get(name).unwrap();
                        get_error!(
                            full => "Mismatched connection sizes",
                            vec => error("This signal is of length {sz}"),
                            n => note("Going into port '{name}'"),
                            loc => note("Port '{name}' is defined here with size {sz2}")
                        )
                        .eprint(&mut this.project.cache)
                        .unwrap()
                    }
                ) {
                    // Someone is dumb of ass here
                    for (pin, member) in signals.iter().enumerate() {
                        if let Some(id) = *member {
                            self.local_nets[id.0].push(if multi {
                                LocalNetMember::InstanceMulti {
                                    name: Rc::clone(name),
                                    port: Rc::clone(&port),
                                    bit: pin as u16
                                }
                            } else {
                                LocalNetMember::Instance {
                                    name: Rc::clone(name),
                                    port: Rc::clone(&port),
                                    bit: pin as u16
                                }
                            })
                        }
                    }
                }
            }
        }
    }

    fn build(mut self) -> (Rc<Module<C>>, Vec<CircularDependency>) {
        let tree = Rc::clone(&self.tree);
        for stmt in tree.statements.iter() {
            let Attributed {
                original: stmt,
                attrs
            } = stmt;
            match stmt {
                StructuralModuleStatement::Error => continue,
                StructuralModuleStatement::ImportStatement(import_stmt) => {
                    self.handle_import(import_stmt)
                }
                StructuralModuleStatement::PortStatement(port_stmt) => {
                    self.handle_port(port_stmt, &attrs)
                }
                StructuralModuleStatement::SignalDeclaration(signal_stmt) => {
                    self.handle_signal(signal_stmt)
                }
                StructuralModuleStatement::SignalInitialization(infer_stmt) => {
                    self.handle_inferred_signal(infer_stmt)
                }
                StructuralModuleStatement::RoutingStatement(routing_stmt) => {
                    self.handle_routing(routing_stmt)
                }
                StructuralModuleStatement::EntityStatement(entity_stmt) => {
                    self.handle_instantiation(entity_stmt)
                }
                StructuralModuleStatement::Noop => continue
            }
        }

        // Now we destructure and create what is needed
        let LocalLoweringContext {
            imports,
            instantiations,
            local_nets,
            ports,
            named_signals,
            circ_deps,
            project,
            ..
        } = self;

        let port_connections = named_signals
            .iter()
            .filter(|(name, _)| ports.iter().any(|n| n.name.as_ref() == name.as_ref()))
            .map(|(name, ids)| {
                (
                    Rc::clone(name),
                    ids.iter()
                        .map(|id| *id)
                        .collect::<SmallVec<[LocalNetId; 2]>>()
                )
            })
            .collect::<HashMap<Rc<str>, _>>();

        // Quickly validate our multinet ports
        for port in ports.iter() {
            if port.allow_multi_net {
                let connections = port_connections.get(&port.name).unwrap();
                for i in 0..connections.len() {
                    for member in local_nets[connections[i].0].iter() {
                        match member {
                            LocalNetMember::Instance { name, port: p, bit } => {
                                // Now we have to check if this
                                let (module, generics, loc) = instantiations.get(name).unwrap();
                                let import = imports.get(module).unwrap();
                                let multinet_compatible = match import.as_ref() {
                                    Module::Builtin(builtin) => {
                                        !builtin.disable_multiout()
                                            && builtin
                                                .resolve_ports(generics, &project.config)
                                                .0
                                                .iter()
                                                .filter(|x| x.name == p.as_ref())
                                                .any(|x| x.direction == PortDir::Out)
                                    }
                                    Module::Structural(structural) => structural
                                        .port_specs
                                        .iter()
                                        .filter(|x| x.name.as_ref() == p.as_ref())
                                        .any(|x| x.allow_multi_net)
                                };
                                if !multinet_compatible {
                                    get_error!(
                                        port.definition_location => "Port is incompatible with multi-net connections",
                                        port.definition_location => error("This port connects to a non-multinet instance port '{name}.{p}[{bit}]' on bit {i} and as such is not multi-net compatible.")
                                    ).eprint(&mut project.cache).unwrap();
                                }
                            }
                            LocalNetMember::Port { name, bit }
                                if name.as_ref() != port.name.as_ref() =>
                            {
                                get_error!(
                                    port.definition_location => "Port is incompatible with multi-net connections",
                                    port.definition_location => error("This port connects to another port '{name}[{bit}]' on bit {i} and as such is not multi-net compatible.")
                                )
                                .eprint(&mut project.cache)
                                .unwrap();
                            }
                            LocalNetMember::One => {
                                get_error!(
                                    port.definition_location => "Port is incompatible with multi-net connections",
                                    port.definition_location => error("This port is being driven high on bit {i} and as such is not multi-net compatible.")
                                ).eprint(&mut project.cache)
                                .unwrap();
                            }
                            _ => {}
                        }
                    }
                }
            }
        }

        let result = StructuralModule {
            imports,
            port_connections,
            port_specs: ports,
            instantiations: instantiations
                .iter()
                .map(|(x, (y, z, w))| (Rc::clone(x), (y.clone(), z.clone())))
                .collect(),
            local_nets
        };
        (Rc::new(Module::Structural(result)), circ_deps)
    }

    // This is the one that lowers
    pub fn lower(
        project: &'a mut Project<C>,
        tree: Rc<StructuralModuleDeclaration>,
        name: Rc<str>
    ) -> (Rc<Module<C>>, Vec<CircularDependency>) {
        Self::new(project, tree, name).build()
    }
}
