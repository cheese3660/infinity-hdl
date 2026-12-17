use crate::{
    ast::{ConnectionType, Node, NodeData, PortDirection},
    module::{GenericResolutionError, Module, StructuralModule, StructuralPort},
    netlist::{LocalNetId, LocalNetMember},
    project::{CircularDependency, ModuleImportError, Project},
    world_builder::BaseWorld,
};
use ariadne::{Color, Config, IndexType, Label, Report, ReportKind};
use chumsky::container::Container;
use ihdl_common::{Coordinate, get_error};
use std::{collections::HashMap, rc::Rc};

// What is the goal of this?
// To lower stuff into their first form that is all the modules local nets
pub(crate) struct LocalLoweringContext<'a, C: BaseWorld> {
    project: &'a mut Project<C>,
    tree: Rc<Node>,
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
    fn new(project: &'a mut Project<C>, tree: Rc<Node>, name: Rc<str>) -> Self {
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

    fn handle_import(&mut self, loc: Coordinate, path: &Rc<str>, alias: &Rc<str>) {
        let (result, mut circ_deps) = self.project.resolve_module(Rc::clone(path));
        match result {
            Ok(o) => {
                self.imports.insert(alias.clone(), Rc::clone(&o));
            }
            Err(e) => match e {
                ModuleImportError::ModuleNotFound => {
                    get_error!(
                        loc => "Module not found";
                        loc => error format!("Module '{path}' not found!"))
                    .eprint(&mut self.project.cache)
                    .unwrap();
                }
                ModuleImportError::CircularDependency => {
                    if path.as_ref() == self.name.as_ref() {
                        get_error!(
                            loc => "Circular dependency";
                            loc => error format!("Importing '{path}' would cause a circular dependency")
                        )
                        .eprint(&mut self.project.cache)
                        .unwrap();
                    } else {
                        self.circ_deps.push(CircularDependency {
                            name: Rc::clone(path),
                            import_path: vec![loc.clone()]
                        })
                    }
                }
            }
        }

        for mut circ_dep in circ_deps {
            if circ_dep.name.as_ref() == self.name.as_ref() {
                let mut builder =
                    loc.start_error("Circular dependency")
                        .with_label(loc.error_addendum(
                            format!("Importing '{path}' would cause a circular dependency"),
                            0
                        ));

                let mut order = 1;
                while circ_dep.import_path.len() > 0 {
                    let latest = circ_dep.import_path.pop().unwrap();
                    builder = builder.with_label(latest.note_addendum("Imported from here", order));
                    order += 1;
                }
                builder.finish().eprint(&mut self.project.cache).unwrap();
            } else {
                circ_dep.import_path.push(loc.clone());
                self.circ_deps.push(circ_dep);
            }
        }
    }

    fn get_range_bounds(&self, node: &Box<Node>) -> (u16, u16) {
        let NodeData::Range { from, down_to } = &node.value else {
            unreachable!()
        };

        (*from, *down_to)
    }

    fn get_type_size(&mut self, node: &Box<Node>) -> u16 {
        match &node.value {
            NodeData::BaseType(b) => 1,
            NodeData::VectorType { range, .. } => {
                let (from, down_to) = self.get_range_bounds(range);
                if down_to != 0 {
                    get_error!(
                        range.coordinate => "Unsupported range";
                        range.coordinate => error "Structural IHDL only supports ranges down to 0")
                    .eprint(&mut self.project.cache)
                    .unwrap();
                }
                // Return from + 1 in case there is an error
                from + 1
            }
            _ => unreachable!()
        }
    }

    fn check_duplicate(&mut self, loc: &Coordinate, name: &Rc<str>) -> bool {
        if let Some(c) = self.definitions.get(name) {
            get_error!(
                loc => "Duplicate definition";
                loc => error format!("Duplicate definition: '{name}'"),
                c => note format!("'{name}' was originally defined here")
            )
            .eprint(&mut self.project.cache)
            .unwrap();
            true
        } else {
            false
        }
    }

    fn handle_port(&mut self, loc: Coordinate, name: &Rc<str>, dir: &Box<Node>, ty: &Box<Node>) {
        if self.check_duplicate(&loc, name) {
            return;
        }

        self.definitions.insert(name.clone(), loc.clone());

        let NodeData::PortDirection(dir) = &dir.value else {
            unreachable!()
        };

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
            definition_location: loc,
            direction: *dir,
            size
        })
    }

    fn handle_signal(&mut self, loc: Coordinate, name: &Rc<str>, ty: &Box<Node>) {
        if self.check_duplicate(&loc, name) {
            return;
        }
        self.definitions.insert(name.clone(), loc.clone());
        let size = self.get_type_size(ty);
        let mut nets = vec![];
        for i in 0..size {
            nets.push(LocalNetId(self.local_nets.len()));
            self.local_nets.push(vec![]);
        }
        self.named_signals.insert(name.clone(), nets);
    }

    // TODO: Move out this net merging logic somewhere
    fn merge_all_nets(
        &mut self,
        a: Vec<Option<LocalNetId>>,
        b: Vec<Option<LocalNetId>>
    ) -> Vec<Option<LocalNetId>> {
        assert_eq!(a.len(), b.len());
        // Atomic vector merge

        let num_nets = self.local_nets.len();
        let mut parent: Vec<usize> = (0..num_nets).collect();
        fn find(parent: &mut [usize], mut x: usize) -> usize {
            while parent[x] != x {
                parent[x] = parent[parent[x]];
                x = parent[x];
            }
            x
        }
        // First we which ones should map to eachother, with smaller winning
        for (&na, &nb) in a.iter().zip(b.iter()) {
            if let (Some(x), Some(y)) = (na, nb) {
                let rx = find(&mut parent, x.0);
                let ry = find(&mut parent, y.0);
                if rx != ry {
                    let (low, high) = (rx.min(ry), rx.max(ry));
                    parent[high] = low;
                }
            }
        }

        // Then we merge all the nets together with the mapping as found before
        let mut old_nets = std::mem::take(&mut self.local_nets);
        for i in 0..num_nets {
            let root = find(&mut parent, i);
            if root != i {
                let mut moved = std::mem::take(&mut old_nets[i]);
                old_nets[root].append(&mut moved);
            }
        }

        // Then we do our ID remap all at once
        let mut remap = vec![LocalNetId(0); num_nets];
        for (i, net) in old_nets.into_iter().enumerate() {
            if parent[i] == i {
                let new_id = LocalNetId(self.local_nets.len());
                self.local_nets.push(net);
                remap[i] = new_id;
            }
        }
        for i in 0..num_nets {
            remap[i] = remap[parent[i]];
        }
        for v in self.named_signals.values_mut() {
            for id in v.iter_mut() {
                *id = remap[id.0];
            }
        }
        a.into_iter()
            .zip(b)
            .map(|(na, nb)| na.or(nb).map(|id| remap[id.0]))
            .collect()
    }

    // How do we want to handle expressions with an explicit `*`, especially where they can make
    // a range ambiguous
    // I think we can just disallow concat'ing with `*` except if we have an explicit target size
    // That would make sense for the concatenation - and only at the top level then

    fn handle_expression(
        &mut self,
        expr: &Box<Node>,
        target_size: Option<u16>
    ) -> Option<Vec<Option<LocalNetId>>> {
        let loc = expr.coordinate.clone();
        match &expr.value {
            NodeData::Error => None,
            NodeData::ModuleDeclaration { .. } => {
                unreachable!()
            }
            NodeData::ImportStatement { .. } => {
                unreachable!()
            }
            NodeData::SignalName(n) => {
                if let Some(nets) = self.named_signals.get(n) {
                    Some(nets.iter().map(|x| Some(LocalNetId(x.0))).collect())
                } else {
                    get_error!(
                        loc => "Unknown signal";
                        loc => error format!("Unknown signal '{n}'")
                    )
                    .eprint(&mut self.project.cache)
                    .unwrap();
                    match target_size {
                        Some(s) => Some(vec![None; s as usize]),
                        None => None
                    }
                }
            }
            NodeData::BaseType(_) => {
                unreachable!()
            }
            NodeData::PortDirection(_) => {
                unreachable!()
            }
            NodeData::VectorType { .. } => {
                unreachable!()
            }
            NodeData::Range { .. } => {
                unreachable!()
            }
            NodeData::Port { .. } => {
                unreachable!()
            }
            NodeData::Signal { .. } => {
                unreachable!()
            }
            NodeData::InferredSignal { .. } => {
                unreachable!()
            }
            NodeData::SignalVector { base, range } => {
                let (mut from, mut down_to) = self.get_range_bounds(range);
                if down_to > from {
                    get_error!(
                        loc => "Reversed indexing";
                        loc => error format!("{down_to} > {from} which is in reverse order")
                    )
                    .eprint(&mut self.project.cache)
                    .unwrap();
                    // Let's swap the order here after reporting the error
                    (down_to, from) = (from, down_to)
                }
                let base_signal = self.handle_expression(base, Some(from + 1));
                match base_signal {
                    Some(b) => {
                        if from >= b.len() as u16 {
                            get_error!(
                                loc => "Vector index out of range";
                                range.coordinate => error format!("Vector index {from} out of range"),
                                base.coordinate => note format!("This has range [{}:0]", b.len() - 1)
                            )
                            .eprint(&mut self.project.cache)
                            .unwrap();
                        }
                        if down_to >= b.len() as u16 {
                            get_error!(
                                loc => "Vector index out of range";
                                range.coordinate => error format!("Vector index {down_to} out of range"),
                                base.coordinate => note format!("This has range [{}:0]", b.len() - 1)
                            )
                            .eprint(&mut self.project.cache)
                            .unwrap();
                        }
                        // In this case let's just pretend to extend the vector so that this is the
                        // only error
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
            NodeData::Concatenation(lhs, rhs) => {
                // We can't
                let lhs_handled = self.handle_expression(lhs, None);
                let rhs_handled = self.handle_expression(rhs, None);

                match (lhs_handled, rhs_handled) {
                    (Some(a), Some(mut b)) => {
                        b.extend(a);
                        Some(b)
                    }
                    (Some(mut a), None) => match target_size {
                        Some(ts) => {
                            while a.len() < ts as usize {
                                // We insert at the beginning because A is in the upper bits here
                                a.insert(0, None)
                            }
                            Some(a)
                        }
                        None => {
                            get_error!(
                                loc => "Cannot concatenate with no connect without known target size";
                                rhs.coordinate => error "No connect",
                                lhs.coordinate => note "Known signal"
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
                                loc => "Cannot concatenate with no connect without known target size";
                                lhs.coordinate => error "No connect",
                                rhs.coordinate => note "Known signal"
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
            NodeData::Aliasing(lhs, rhs) => {
                let lhs_handled = self.handle_expression(lhs, None);
                let rhs_handled = self.handle_expression(
                    rhs,
                    match &lhs_handled {
                        Some(v) => Some(v.len() as u16),
                        None => None
                    }
                );
                match (lhs_handled, rhs_handled) {
                    (Some(a), Some(b)) => {
                        if a.len() != b.len() {
                            get_error!(
                                loc => "Cannot alias signals of different lengths";
                                lhs.coordinate => error format!("Signal has length {}", a.len()),
                                rhs.coordinate => error format!("Signal has length {}", b.len())
                            )
                            .eprint(&mut self.project.cache)
                            .unwrap();
                            // Since this is undefined, returning the first one is valid
                            Some(a)
                        } else {
                            // Atomic merge time!
                            Some(self.merge_all_nets(a, b))
                        }
                    }
                    (Some(a), None) => Some(a),
                    (None, Some(b)) => Some(b),
                    (None, None) => match target_size {
                        Some(ts) => Some(vec![None; ts as usize]),
                        None => {
                            get_error!(
                                loc => "Cannot alias 2 no connects without known target length";
                                rhs.coordinate => error "No connect",
                                lhs.coordinate => error "No connect"
                            )
                            .eprint(&mut self.project.cache)
                            .unwrap();
                            None
                        }
                    }
                }
            }
            NodeData::Routing(_, _) => {
                unreachable!()
            }
            NodeData::Instantiation { .. } => {
                unreachable!()
            }
            NodeData::Generic { .. } => {
                unreachable!()
            }
            NodeData::Connection { .. } => {
                unreachable!()
            }
            NodeData::BitString(bs) => Some({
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
            NodeData::NoConnection => match target_size {
                Some(s) => Some(vec![None; s as usize]),
                None => None
            }
        }
    }

    fn handle_inferred_signal(&mut self, loc: Coordinate, name: &Rc<str>, from: &Box<Node>) {
        if self.check_duplicate(&loc, name) {
            return;
        }
        let from_signals = self.handle_expression(from, None);
        let Some(to_store) = from_signals else {
            Report::build(ReportKind::Error, loc.clone())
                .with_config(Config::new().with_index_type(IndexType::Byte))
                .with_message("Cannot infer signal type")
                .with_label(
                    Label::new(from.coordinate.clone())
                        .with_message("This signal is either n/c or missing")
                        .with_color(Color::Red)
                )
                .finish()
                .eprint(&mut self.project.cache)
                .unwrap();
            return;
        };
        self.definitions.insert(name.clone(), loc);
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

    fn handle_routing(&mut self, loc: Coordinate, lhs: &Box<Node>, rhs: &Box<Node>) {
        // This is literally just the "||" alias case pulled out
        let lhs_handled = self.handle_expression(lhs, None);
        let rhs_handled = self.handle_expression(
            rhs,
            match &lhs_handled {
                Some(v) => Some(v.len() as u16),
                None => None
            }
        );
        match (lhs_handled, rhs_handled) {
            (Some(a), Some(b)) => {
                if a.len() != b.len() {
                    get_error!(
                        loc => "Cannot alias signals of different lengths";
                        lhs.coordinate => error format!("Signal has length {}", a.len()),
                        rhs.coordinate => error format!("Signal has length {}", b.len())
                    )
                    .eprint(&mut self.project.cache)
                    .unwrap();
                    // Since this is undefined, returning the first one is valid
                } else {
                    // Atomic merge time!
                    _ = self.merge_all_nets(a, b)
                }
            }
            (Some(a), None) => {}
            (None, Some(b)) => {}
            (None, None) => get_error!(
                loc => "Cannot alias 2 no connects without known target length";
                rhs.coordinate => error "No connect",
                lhs.coordinate => error "No connect"
            )
            .eprint(&mut self.project.cache)
            .unwrap()
        }
    }

    fn handle_generics(&mut self, generics: &Vec<Node>) -> HashMap<Rc<str>, (u16, Coordinate)> {
        let mut map: HashMap<Rc<str>, (u16, Coordinate)> = HashMap::new();
        for generic in generics {
            let NodeData::Generic { name, value } = &generic.value else {
                unreachable!()
            };
            if let Some((_, old_loc)) = map.get(name) {
                get_error!(
                    generic.coordinate => "Duplicate generic";
                    generic.coordinate => error format!("Duplicate generic parameter '{name}'"),
                    old_loc => note format!("'{name}' was originally supplied here")
                )
                .eprint(&mut self.project.cache)
                .unwrap();
                continue;
            }

            map.insert(name.clone(), (*value, generic.coordinate.clone()));
        }
        map
    }

    fn handle_instantiation(
        &mut self,
        loc: Coordinate,
        name: &Rc<str>,
        module: &Rc<str>,
        generics: &Vec<Node>,
        connections: &Vec<Node>
    ) {
        // First we check if there already is an instantiation with this name
        if let Some((_, _, old_loc)) = self.instantiations.get(name) {
            get_error!(
                loc => "Duplicate instantiation";
                loc => error format!("Duplicate instantiation of '{name}'"),
                old_loc => note format!("'{name}' was already instantiated here")
            )
            .eprint(&mut self.project.cache)
            .unwrap();
            return;
        }
        // Then we check if the module is actually correct
        let Some(template) = self.imports.get(module) else {
            get_error!(
                loc => "Unknown module";
                loc => error format!("Unknown module: '{module}'")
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
            (Rc::clone(module), generics.clone(), loc.clone())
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
                                loc => "Missing required generic parameter";
                                loc => error format!("Missing required parameter '{name}' for {bpath}")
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
                                loc => "Generic parameter out of bounds";
                                which_loc => error format!("Generic parameter '{which}' out of bounds for '{bpath}', {lower_bound} <= '{which}' <= {upper_bound}")
                            )
                            .eprint(&mut self.project.cache)
                            .unwrap();
                        }
                        GenericResolutionError::Unknown(which) => {
                            let which_loc = generic_locs.get(&which).unwrap();
                            get_error!(
                                loc => "Unknown generic parameter";
                                which_loc => error format!("Generic parameter '{which}' is not recognized by '{bpath}'")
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
                let mut already_connected: HashMap<Rc<str>, Coordinate> = HashMap::new();
                for connection in connections.iter() {
                    let NodeData::Connection {
                        name: port_name,
                        to,
                        ty
                    } = &connection.value
                    else {
                        unreachable!()
                    };
                    if *ty == ConnectionType::MultiNet && builtin.disable_multiout() {
                        get_error!(
                            connection.coordinate => "Unexpected multi-net connection!";
                            connection.coordinate => error format!("'{bpath}' does not support multi-net connections")
                        )
                        .eprint(&mut self.project.cache)
                        .unwrap();
                        continue;
                    }

                    if let Some(old_loc) = already_connected.get(port_name)
                        && *ty != ConnectionType::MultiNet
                    {
                        get_error!(
                            connection.coordinate => "Duplicate connection";
                            connection.coordinate => error format!("Duplicate connection for '{port_name}'"),
                            old_loc => note format!("'{port_name}' was connected here originally")
                        )
                        .eprint(&mut self.project.cache)
                        .unwrap();
                        continue;
                    }
                    // If this is a multinet connection but it is the first connection - just treat
                    // it like it's a normal connection
                    let first_connection = if let None = already_connected.get(port_name) {
                        already_connected.insert(port_name.clone(), connection.coordinate.clone());
                        true
                    } else {
                        false
                    };

                    let Some((dir, expected_size)) = port_map.get(port_name) else {
                        get_error!(
                            connection.coordinate => "Unknown port";
                            connection.coordinate => error format!("Port '{port_name}' does not exist for '{bpath}'")
                        )
                        .eprint(&mut self.project.cache)
                        .unwrap();
                        continue;
                    };

                    if *ty == ConnectionType::MultiNet && *dir != PortDirection::Out {
                        get_error!(
                            connection.coordinate => "Unexpected multi-net connection";
                            connection.coordinate => error format!("'{port_name} is not an out port for '{bpath}' therefore it cannot be a multi-net connection")
                        )
                        .eprint(&mut self.project.cache)
                        .unwrap();
                        continue;
                    }

                    // Now let's actually get the signal vector we are being connected to
                    let vec = self
                        .handle_expression(to, Some(*expected_size))
                        .unwrap_or(vec![None; *expected_size as usize]);

                    // Assert the length
                    if vec.len() != *expected_size as usize {
                        get_error!(
                            to.coordinate => "Mismatched connection sizes";
                            to.coordinate => error format!("This signal is of length {}", vec.len()),
                            connection.coordinate => note format!("'{port_name} expects a signal of length {expected_size} for '{bpath}'")
                        )
                        .eprint(&mut self.project.cache)
                        .unwrap();
                        continue;
                    }
                    // Finally for all the members that are connected add this instantiation to the
                    // netlist
                    for (pin, member) in vec.iter().enumerate() {
                        if let Some(id) = *member {
                            // Handle multi-net connections here
                            self.local_nets[id.0].push(if first_connection {
                                LocalNetMember::Instance {
                                    name: Rc::clone(name),
                                    port: Rc::clone(port_name),
                                    bit: pin as u16
                                }
                            } else {
                                LocalNetMember::InstanceMulti {
                                    name: Rc::clone(name),
                                    port: Rc::clone(port_name),
                                    bit: pin as u16
                                }
                            })
                        }
                    }
                }
            }
            Module::Structural(structural) => {
                // TODO: Combine this and the previous section
                // We now have to first dump an error list about using generics here
                for (name, (_, location)) in combined_generics {
                    get_error!(
                        location => "Use of generic on structural module";
                        location => error format!("Cannot use generic '{name}' on structural module '{module}' as SIHDL does not support user-defined generics")
                    )
                    .eprint(&mut self.project.cache)
                    .unwrap();
                }
                // And now we go crazy
                let ports = structural
                    .port_specs
                    .iter()
                    .map(|x| (Rc::clone(&x.name), (x.size, x.definition_location.clone())))
                    .collect::<HashMap<Rc<str>, _>>();
                let mut already_connected: HashMap<Rc<str>, Coordinate> = HashMap::new();
                for connection in connections.iter() {
                    let NodeData::Connection {
                        name: port_name,
                        to,
                        ty
                    } = &connection.value
                    else {
                        unreachable!()
                    };
                    if *ty == ConnectionType::MultiNet {
                        get_error!(
                            connection.coordinate => "Unexpected multi-net connection!";
                            connection.coordinate => error "Structural modules do not support multi-net connections"
                        )
                        .eprint(&mut self.project.cache)
                        .unwrap();
                        continue;
                    }

                    if let Some(old_loc) = already_connected.get(port_name) {
                        // Throw an error here
                        get_error!(
                            connection.coordinate => "Duplicate connection";
                            connection.coordinate => error format!("Duplicate connection for '{port_name}'"),
                            old_loc => note format!("'{port_name}' was connected here originally")
                        )
                        .eprint(&mut self.project.cache)
                        .unwrap();
                    }
                    already_connected.insert(port_name.clone(), connection.coordinate.clone());

                    let Some((expected_size, definition_location)) = ports.get(port_name) else {
                        get_error!(
                            connection.coordinate => "Unknown port";
                            connection.coordinate => error format!("Port '{port_name}' does not exist for '{module}'")
                        )
                        .eprint(&mut self.project.cache)
                        .unwrap();
                        continue;
                    };

                    let vec = self
                        .handle_expression(to, Some(*expected_size))
                        .unwrap_or(vec![None; *expected_size as usize]);

                    // Assert the length, giving a nice error message too
                    if vec.len() != *expected_size as usize {
                        get_error!(
                            to.coordinate => "Mismatched connection sizes";
                            to.coordinate => error format!("This signal is of length {}", vec.len()),
                            connection.coordinate => note format!("Going into port '{port_name}' of '{module}"),
                            definition_location => note format!("'{port_name}' is defined here with a signal length of {expected_size}")
                        )
                        .eprint(&mut self.project.cache)
                        .unwrap();
                        continue;
                    }
                    // Finally for all the members that are connected add this instantiation to the
                    // netlist
                    for (pin, member) in vec.iter().enumerate() {
                        if let Some(id) = *member {
                            self.local_nets[id.0].push(LocalNetMember::Instance {
                                name: Rc::clone(name),
                                port: Rc::clone(port_name),
                                bit: pin as u16
                            })
                        }
                    }
                }
            }
        }
    }

    fn build(mut self) -> (Rc<Module<C>>, Vec<CircularDependency>) {
        let tree = Rc::clone(&self.tree);
        let NodeData::ModuleDeclaration {
            path: _,
            statements: stmts
        } = &tree.value
        else {
            unreachable!()
        };

        for stmt in stmts.iter() {
            let c = stmt.coordinate.clone();
            match &stmt.value {
                NodeData::Error => { /* Do nothing in this case */ }
                NodeData::ModuleDeclaration { .. } => {
                    unreachable!()
                }
                NodeData::ImportStatement { path, ident } => self.handle_import(c, path, ident),
                NodeData::SignalName(_) => {
                    unreachable!()
                }
                NodeData::BaseType(_) => {
                    unreachable!()
                }
                NodeData::PortDirection(_) => {
                    unreachable!()
                }
                NodeData::VectorType { .. } => {
                    unreachable!()
                }
                NodeData::Range { .. } => {
                    unreachable!()
                }
                NodeData::Port {
                    direction,
                    ty,
                    name
                } => {
                    self.handle_port(c, name, direction, ty);
                }
                NodeData::Signal { ty, name } => {
                    self.handle_signal(c, name, ty);
                }
                NodeData::InferredSignal { name, from } => {
                    self.handle_inferred_signal(c, name, from);
                }
                NodeData::SignalVector { .. } => {
                    unreachable!()
                }
                NodeData::Concatenation(_, _) => {
                    unreachable!()
                }
                NodeData::Aliasing(_, _) => {
                    unreachable!()
                }
                NodeData::Routing(lhs, rhs) => self.handle_routing(c, lhs, rhs),
                NodeData::Instantiation {
                    name,
                    template,
                    generics,
                    connections
                } => self.handle_instantiation(c, name, template, generics, connections),
                NodeData::Generic { .. } => {
                    unreachable!()
                }
                NodeData::Connection { .. } => {
                    unreachable!()
                }
                NodeData::BitString(_) => {
                    unreachable!()
                }
                NodeData::NoConnection => {
                    unreachable!()
                }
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
            ..
        } = self;

        let port_connections = named_signals
            .iter()
            .filter(|(name, _)| ports.iter().any(|n| n.name.as_ref() == name.as_ref()))
            .map(|(name, ids)| (Rc::clone(name), ids.iter().map(|id| *id).collect()))
            .collect::<HashMap<Rc<str>, _>>();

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
        tree: Rc<Node>,
        name: Rc<str>
    ) -> (Rc<Module<C>>, Vec<CircularDependency>) {
        Self::new(project, tree, name).build()
    }
}
