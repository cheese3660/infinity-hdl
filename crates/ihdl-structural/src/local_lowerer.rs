use crate::{
    ast::{ConnectionType, Node, NodeData, PortDirection},
    lexer::Coordinate,
    module::{GenericResolutionError, Module, StructuralModule, StructuralPort},
    netlist::{LocalNetId, LocalNetMember},
    project::{CircularDependency, ModuleImportError, Project},
    world_builder::BaseWorld,
};
use ariadne::{Color, Config, IndexType, Label, Report, ReportKind};
use chumsky::container::Container;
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
                    Report::build(ReportKind::Error, loc.clone())
                        .with_config(Config::new().with_index_type(IndexType::Byte))
                        .with_message("Module not found")
                        .with_label(
                            Label::new(loc.clone())
                                .with_message(format!("Module '{path}' not found!"))
                                .with_color(Color::Red)
                        )
                        .finish()
                        .eprint(&mut self.project.cache)
                        .unwrap();
                }
                ModuleImportError::CircularDependency => {
                    if path.as_ref() == self.name.as_ref() {
                        Report::build(ReportKind::Error, loc.clone())
                            .with_config(Config::new().with_index_type(IndexType::Byte))
                            .with_message("Circular dependency")
                            .with_label(
                                Label::new(loc.clone())
                                    .with_message(format!(
                                        "Importing '{path}' would cause a circular dependency"
                                    ))
                                    .with_color(Color::Red)
                            )
                            .finish()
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
                let mut builder = Report::build(ReportKind::Error, loc.clone())
                    .with_config(Config::new().with_index_type(IndexType::Byte))
                    .with_message("Circular dependency")
                    .with_label(
                        Label::new(loc.clone())
                            .with_message(format!(
                                "Importing '{path}' would cause a circular dependency"
                            ))
                            .with_color(Color::Red)
                    );

                let mut order = 1;
                while circ_dep.import_path.len() > 0 {
                    let latest = circ_dep.import_path.pop().unwrap();
                    builder = builder.with_label(
                        Label::new(latest.clone())
                            .with_color(Color::Cyan)
                            .with_order(order)
                    );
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
        let NodeData::Range { from, down_to } = &node.data else {
            unreachable!()
        };

        (*from, *down_to)
    }

    fn get_type_size(&mut self, node: &Box<Node>) -> u16 {
        match &node.data {
            NodeData::BaseType(b) => 1,
            NodeData::VectorType { range, .. } => {
                let (from, down_to) = self.get_range_bounds(range);
                if down_to != 0 {
                    Report::build(ReportKind::Error, range.coordinate.clone())
                        .with_config(Config::new().with_index_type(IndexType::Byte))
                        .with_message("Unsupported range")
                        .with_label(
                            Label::new(range.coordinate.clone())
                                .with_message(
                                    "Structural IHDL only supports ranges down to 0 currently"
                                        .to_string()
                                )
                                .with_color(Color::Red)
                        )
                        .finish()
                        .eprint(&mut self.project.cache)
                        .unwrap();
                }
                // Return from + 1 in case there is an error
                from + 1
            }
            _ => unreachable!()
        }
    }

    fn handle_port(&mut self, loc: Coordinate, name: &Rc<str>, dir: &Box<Node>, ty: &Box<Node>) {
        if let Some(c) = self.definitions.get(name) {
            Report::build(ReportKind::Error, loc.clone())
                .with_config(Config::new().with_index_type(IndexType::Byte))
                .with_message("Duplicate definition")
                .with_label(
                    Label::new(loc.clone())
                        .with_message(format!("Duplicate definition of '{name}'"))
                        .with_color(Color::Red)
                )
                .with_label(
                    Label::new(c.clone())
                        .with_message(format!("'{name}' was originally defined here"))
                        .with_order(1)
                )
                .finish()
                .eprint(&mut self.project.cache)
                .unwrap();
            return;
        }
        self.definitions.insert(name.clone(), loc.clone());

        let NodeData::PortDirection(dir) = &dir.data else {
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
        if let Some(c) = self.definitions.get(name) {
            Report::build(ReportKind::Error, loc.clone())
                .with_config(Config::new().with_index_type(IndexType::Byte))
                .with_message("Duplicate definition")
                .with_label(
                    Label::new(loc.clone())
                        .with_message(format!("Duplicate definition of '{name}'"))
                        .with_color(Color::Red)
                )
                .with_label(
                    Label::new(c.clone())
                        .with_message(format!("'{name}' was originally defined here"))
                        .with_order(1)
                )
                .finish()
                .eprint(&mut self.project.cache)
                .unwrap();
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
        match &expr.data {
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
                    Report::build(ReportKind::Error, loc.clone())
                        .with_config(Config::new().with_index_type(IndexType::Byte))
                        .with_message("Unknown signal")
                        .with_label(
                            Label::new(loc.clone())
                                .with_message(format!("Unknown signal '{n}'"))
                                .with_color(Color::Red)
                        )
                        .finish()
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
                    Report::build(ReportKind::Error, loc.clone())
                        .with_config(Config::new().with_index_type(IndexType::Byte))
                        .with_message("Reversed indexing")
                        .with_label(
                            Label::new(range.coordinate.clone())
                                .with_message(format!(
                                    "{down_to} > {from} which is in reverse order"
                                ))
                                .with_color(Color::Red)
                        )
                        .finish()
                        .eprint(&mut self.project.cache)
                        .unwrap();
                    // Let's swap the order here after reporting the error
                    (down_to, from) = (from, down_to)
                }
                let base_signal = self.handle_expression(base, Some(from + 1));
                match base_signal {
                    Some(b) => {
                        if from >= b.len() as u16 {
                            Report::build(ReportKind::Error, loc.clone())
                                .with_config(Config::new().with_index_type(IndexType::Byte))
                                .with_message("Vector index out of range")
                                .with_label(
                                    Label::new(range.coordinate.clone())
                                        .with_message(format!("Vector index {from} out of range"))
                                        .with_color(Color::Red)
                                )
                                .with_label(
                                    Label::new(base.coordinate.clone())
                                        .with_message(format!("This has range [{}:0]", b.len() - 1))
                                        .with_color(Color::Cyan)
                                )
                                .finish()
                                .eprint(&mut self.project.cache)
                                .unwrap();
                        }
                        if down_to >= b.len() as u16 {
                            Report::build(ReportKind::Error, loc.clone())
                                .with_config(Config::new().with_index_type(IndexType::Byte))
                                .with_message("Vector index out of range")
                                .with_label(
                                    Label::new(range.coordinate.clone())
                                        .with_message(format!(
                                            "Vector index {down_to} out of range"
                                        ))
                                        .with_color(Color::Red)
                                )
                                .with_label(
                                    Label::new(base.coordinate.clone())
                                        .with_message(format!("This has range [{}:0]", b.len() - 1))
                                        .with_color(Color::Cyan)
                                )
                                .finish()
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
                            Report::build(ReportKind::Error, loc.clone())
                                .with_config(Config::new().with_index_type(IndexType::Byte))
                                .with_message(
                                    "Cannot concatenate with no connect/missing signal without \
                                     known target size"
                                )
                                .with_label(
                                    Label::new(rhs.coordinate.clone())
                                        .with_message("No connect/missing signal")
                                        .with_color(Color::Red)
                                )
                                .with_label(
                                    Label::new(lhs.coordinate.clone())
                                        .with_message("Known signal")
                                        .with_color(Color::Cyan)
                                        .with_order(1)
                                )
                                .finish()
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
                            Report::build(ReportKind::Error, loc.clone())
                                .with_config(Config::new().with_index_type(IndexType::Byte))
                                .with_message(
                                    "Cannot concatenate with no connect/missing signal without \
                                     known target size"
                                )
                                .with_label(
                                    Label::new(lhs.coordinate.clone())
                                        .with_message("No connect/missing signal")
                                        .with_color(Color::Red)
                                )
                                .with_label(
                                    Label::new(rhs.coordinate.clone())
                                        .with_message("Known signal")
                                        .with_color(Color::Cyan)
                                        .with_order(1)
                                )
                                .finish()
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
                            Report::build(ReportKind::Error, loc.clone())
                                .with_config(Config::new().with_index_type(IndexType::Byte))
                                .with_message("Cannot alias signals of different lengths")
                                .with_label(
                                    Label::new(lhs.coordinate.clone())
                                        .with_message(format!("Signal has length {}", a.len()))
                                        .with_color(Color::Red)
                                )
                                .with_label(
                                    Label::new(rhs.coordinate.clone())
                                        .with_message(format!("Signal has length {}", b.len()))
                                        .with_color(Color::Red)
                                )
                                .finish()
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
                            Report::build(ReportKind::Error, loc.clone())
                                .with_config(Config::new().with_index_type(IndexType::Byte))
                                .with_message(
                                    "Cannot alias 2 missing signals/non-connections without a \
                                     known target length"
                                )
                                .with_label(
                                    Label::new(lhs.coordinate.clone())
                                        .with_message("First missing signal/non-connection")
                                        .with_color(Color::Red)
                                )
                                .with_label(
                                    Label::new(rhs.coordinate.clone())
                                        .with_message("Second missing signal/non-connection")
                                        .with_color(Color::Red)
                                )
                                .finish()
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
        if let Some(c) = self.definitions.get(name) {
            Report::build(ReportKind::Error, loc.clone())
                .with_config(Config::new().with_index_type(IndexType::Byte))
                .with_message("Duplicate definition")
                .with_label(
                    Label::new(loc.clone())
                        .with_message(format!("Duplicate definition of '{name}'"))
                        .with_color(Color::Red)
                )
                .with_label(
                    Label::new(c.clone())
                        .with_message(format!("'{name}' was originally defined here"))
                        .with_order(1)
                )
                .finish()
                .eprint(&mut self.project.cache)
                .unwrap();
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
                    Report::build(ReportKind::Error, loc.clone())
                        .with_config(Config::new().with_index_type(IndexType::Byte))
                        .with_message("Cannot alias signals of different lengths")
                        .with_label(
                            Label::new(lhs.coordinate.clone())
                                .with_message(format!("Signal has length {}", a.len()))
                                .with_color(Color::Red)
                        )
                        .with_label(
                            Label::new(rhs.coordinate.clone())
                                .with_message(format!("Signal has length {}", b.len()))
                                .with_color(Color::Red)
                        )
                        .finish()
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
            (None, None) => Report::build(ReportKind::Error, loc.clone())
                .with_config(Config::new().with_index_type(IndexType::Byte))
                .with_message(
                    "Cannot alias 2 missing signals/non-connections without a known target length"
                )
                .with_label(
                    Label::new(lhs.coordinate.clone())
                        .with_message("First missing signal/non-connection")
                        .with_color(Color::Red)
                )
                .with_label(
                    Label::new(rhs.coordinate.clone())
                        .with_message("Second missing signal/non-connection")
                        .with_color(Color::Red)
                )
                .finish()
                .eprint(&mut self.project.cache)
                .unwrap()
        }
    }

    fn handle_generics(&mut self, generics: &Vec<Node>) -> HashMap<Rc<str>, (u16, Coordinate)> {
        let mut map: HashMap<Rc<str>, (u16, Coordinate)> = HashMap::new();
        for generic in generics {
            let NodeData::Generic { name, value } = &generic.data else {
                unreachable!()
            };
            if let Some((_, old_loc)) = map.get(name) {
                Report::build(ReportKind::Error, generic.coordinate.clone())
                    .with_config(Config::new().with_index_type(IndexType::Byte))
                    .with_message("Duplicate generic")
                    .with_label(
                        Label::new(generic.coordinate.clone())
                            .with_message(format!("Duplicate generic parameter '{name}'"))
                            .with_color(Color::Red)
                    )
                    .with_label(
                        Label::new(old_loc.clone())
                            .with_message(format!("'{name}' was originally supplied here"))
                            .with_order(1)
                    )
                    .finish()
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
            Report::build(ReportKind::Error, loc.clone())
                .with_config(Config::new().with_index_type(IndexType::Byte))
                .with_message("Duplicate instantiation")
                .with_label(
                    Label::new(loc.clone())
                        .with_message(format!("Duplicate instantiation of '{name}'"))
                        .with_color(Color::Red)
                )
                .with_label(
                    Label::new(old_loc.clone())
                        .with_message(format!("'{name}' was already instantiated here "))
                        .with_color(Color::Cyan)
                        .with_order(1)
                )
                .finish()
                .eprint(&mut self.project.cache)
                .unwrap();
            return;
        }
        // Then we check if the module is actually correct
        let Some(template) = self.imports.get(module) else {
            Report::build(ReportKind::Error, loc.clone())
                .with_config(Config::new().with_index_type(IndexType::Byte))
                .with_message("Unknown module")
                .with_label(
                    Label::new(loc.clone()).with_message(format!("Unknown module '{module}'"))
                )
                .finish()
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
                let (ports, errors) = builtin.resolve_ports(&generics);
                // This is where we note all the generic errors first
                for error in errors {
                    match error {
                        GenericResolutionError::MissingRequired(name) => {
                            Report::build(ReportKind::Error, loc.clone())
                                .with_config(Config::new().with_index_type(IndexType::Byte))
                                .with_message("Missing required generic parameter")
                                .with_label(
                                    Label::new(loc.clone())
                                        .with_message(format!(
                                            "Missing required generic parameter '{name}' for '{}'",
                                            builtin.path()
                                        ))
                                        .with_color(Color::Red)
                                )
                                .finish()
                                .eprint(&mut self.project.cache)
                                .unwrap();
                        }
                        GenericResolutionError::OutOfBounds {
                            which,
                            lower_bound,
                            upper_bound
                        } => {
                            let which_loc = generic_locs.get(&Rc::from(which)).unwrap();
                            Report::build(ReportKind::Error, loc.clone())
                                .with_config(Config::new().with_index_type(IndexType::Byte))
                                .with_message("Generic parameter out of bounds")
                                .with_label(
                                    Label::new(which_loc.clone())
                                        .with_message(format!(
                                            "Generic parameter '{which}' out of bounds for '{}' \
                                             ([{lower_bound},{upper_bound}] inclusive)",
                                            builtin.path()
                                        ))
                                        .with_color(Color::Red)
                                )
                                .finish()
                                .eprint(&mut self.project.cache)
                                .unwrap()
                        }
                        GenericResolutionError::Unknown(which) => {
                            let which_loc = generic_locs.get(&which).unwrap();
                            Report::build(ReportKind::Error, loc.clone())
                                .with_config(Config::new().with_index_type(IndexType::Byte))
                                .with_message("Unknown generic parameter")
                                .with_label(Label::new(which_loc.clone()).with_message(format!(
                                    "Generic parameter '{which}' is not recognized by '{}'",
                                    builtin.path()
                                )));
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
                    } = &connection.data
                    else {
                        unreachable!()
                    };
                    if *ty == ConnectionType::MultiNet && builtin.disable_multiout() {
                        Report::build(ReportKind::Error, connection.coordinate.clone())
                            .with_config(Config::new().with_index_type(IndexType::Byte))
                            .with_message("Unexpected-multinet connection!")
                            .with_label(
                                Label::new(connection.coordinate.clone())
                                    .with_message(format!(
                                        "'{}' does not support multi-net connections",
                                        builtin.path()
                                    ))
                                    .with_color(Color::Red)
                            )
                            .finish()
                            .eprint(&mut self.project.cache)
                            .unwrap();
                        continue;
                    }

                    if let Some(old_loc) = already_connected.get(port_name)
                        && *ty != ConnectionType::MultiNet
                    {
                        // Throw an error here
                        Report::build(ReportKind::Error, connection.coordinate.clone())
                            .with_config(Config::new().with_index_type(IndexType::Byte))
                            .with_message("Duplicate connection")
                            .with_label(
                                Label::new(connection.coordinate.clone())
                                    .with_message(format!("Duplicate connection for '{port_name}'"))
                                    .with_color(Color::Red)
                            )
                            .with_label(
                                Label::new(old_loc.clone())
                                    .with_message(format!(
                                        "'{port_name}' was connected here originally"
                                    ))
                                    .with_color(Color::Cyan)
                                    .with_order(1)
                            )
                            .finish()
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
                        Report::build(ReportKind::Error, connection.coordinate.clone())
                            .with_config(Config::new().with_index_type(IndexType::Byte))
                            .with_message("Unknown port")
                            .with_label(
                                Label::new(connection.coordinate.clone())
                                    .with_message(format!(
                                        "Port '{port_name}' does not exist for '{}'",
                                        builtin.path()
                                    ))
                                    .with_color(Color::Red)
                            )
                            .finish()
                            .eprint(&mut self.project.cache)
                            .unwrap();
                        continue;
                    };

                    if *ty == ConnectionType::MultiNet && *dir != PortDirection::Out {
                        Report::build(ReportKind::Error, connection.coordinate.clone())
                            .with_config(Config::new().with_index_type(IndexType::Byte))
                            .with_message("Unexpected multi-net connection!")
                            .with_label(
                                Label::new(connection.coordinate.clone())
                                    .with_message(format!(
                                        "'{port_name}' is not an out port fror '{}' therefore it \
                                         cannot be a multinet connection",
                                        builtin.path()
                                    ))
                                    .with_color(Color::Red)
                            )
                            .finish()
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
                        Report::build(ReportKind::Error, to.coordinate.clone())
                            .with_config(Config::new().with_index_type(IndexType::Byte))
                            .with_message("Mismatched connection sizes")
                            .with_label(
                                Label::new(to.coordinate.clone())
                                    .with_message(format!("This signal is of length {}", vec.len()))
                                    .with_color(Color::Red)
                            )
                            .with_label(
                                Label::new(connection.coordinate.clone())
                                    .with_message(format!(
                                        "'{port_name}' expects a signal of length {} for '{}'",
                                        *expected_size,
                                        builtin.path()
                                    ))
                                    .with_color(Color::Cyan)
                                    .with_order(1)
                            )
                            .finish()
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
                    Report::build(ReportKind::Error, location.clone())
                        .with_message("Use of generic on structural module")
                        .with_label(
                            Label::new(location.clone())
                                .with_message(format!(
                                    "Cannot use generic '{name}' on structural module '{module}' \
                                     as structural-ihdl does not support user-defined generics"
                                ))
                                .with_color(Color::Red)
                        )
                        .finish()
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
                    } = &connection.data
                    else {
                        unreachable!()
                    };
                    if *ty == ConnectionType::MultiNet {
                        Report::build(ReportKind::Error, connection.coordinate.clone())
                            .with_config(Config::new().with_index_type(IndexType::Byte))
                            .with_message("Unexpected multi-net connection")
                            .with_label(
                                Label::new(connection.coordinate.clone())
                                    .with_message(
                                        "User-defined components don't support multi-net \
                                         connections"
                                    )
                                    .with_color(Color::Red)
                            )
                            .finish()
                            .eprint(&mut self.project.cache)
                            .unwrap();
                        continue;
                    }

                    if let Some(old_loc) = already_connected.get(port_name) {
                        // Throw an error here
                        Report::build(ReportKind::Error, connection.coordinate.clone())
                            .with_config(Config::new().with_index_type(IndexType::Byte))
                            .with_message("Duplicate connection")
                            .with_label(
                                Label::new(connection.coordinate.clone())
                                    .with_message(format!("Duplicate connection for '{port_name}'"))
                                    .with_color(Color::Red)
                            )
                            .with_label(
                                Label::new(old_loc.clone())
                                    .with_message(format!(
                                        "'{port_name}' was connected here originally"
                                    ))
                                    .with_color(Color::Cyan)
                                    .with_order(1)
                            )
                            .finish()
                            .eprint(&mut self.project.cache)
                            .unwrap();
                        continue;
                    }
                    already_connected.insert(port_name.clone(), connection.coordinate.clone());

                    let Some((expected_size, definition_location)) = ports.get(port_name) else {
                        Report::build(ReportKind::Error, connection.coordinate.clone())
                            .with_config(Config::new().with_index_type(IndexType::Byte))
                            .with_message("Unknown port")
                            .with_label(
                                Label::new(connection.coordinate.clone())
                                    .with_message(format!(
                                        "Port '{port_name}' does not exist for '{module}'",
                                    ))
                                    .with_color(Color::Red)
                            )
                            .finish()
                            .eprint(&mut self.project.cache)
                            .unwrap();
                        continue;
                    };

                    let vec = self
                        .handle_expression(to, Some(*expected_size))
                        .unwrap_or(vec![None; *expected_size as usize]);

                    // Assert the length, giving a nice error message too
                    if vec.len() != *expected_size as usize {
                        Report::build(ReportKind::Error, to.coordinate.clone())
                            .with_config(Config::new().with_index_type(IndexType::Byte))
                            .with_message("Mismatched connection sizes")
                            .with_label(
                                Label::new(to.coordinate.clone())
                                    .with_message(format!("This signal is of length {}", vec.len()))
                                    .with_color(Color::Red)
                            )
                            .with_label(
                                Label::new(connection.coordinate.clone())
                                    .with_message(format!(
                                        "Going into port '{port_name}' of '{module}'"
                                    ))
                                    .with_color(Color::Cyan)
                                    .with_order(1)
                            )
                            .with_label(
                                Label::new(definition_location.clone())
                                    .with_message(format!(
                                        "'{port_name}' is defined here with a signal length of {}",
                                        *expected_size
                                    ))
                                    .with_color(Color::Cyan)
                                    .with_order(2)
                            )
                            .finish()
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
        } = &tree.data
        else {
            unreachable!()
        };

        for stmt in stmts.iter() {
            let c = stmt.coordinate.clone();
            match &stmt.data {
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
