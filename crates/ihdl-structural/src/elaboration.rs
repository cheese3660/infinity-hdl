use crate::{
    ast::PortDirection,
    module::Module,
    netlist::{GlobalNetId, GlobalNetMember, LocalNetMember},
    project::Project,
    world_builder::{BaseWorld, GridPlacement, WorldBuilder},
};
use blotter_lib::{
    ComponentHandle,
    Pin,
    PinType::{Input, Output},
    Wire,
    World,
    WorldType,
    components::{
        circuitry::Inverter,
        miscellaneous::{ChubbySocket, CircuitBoard, Label},
    },
    fixed::FixedVec3,
};
use cgmath::{Deg, Euler, Quaternion, Rotation3};
use std::{
    collections::{HashMap, HashSet},
    rc::Rc
};

pub struct ElaborationContext<'a, C: BaseWorld> {
    project: &'a Project<C>,
    // target: World<C>,
    generics: Vec<HashMap<Rc<str>, u16>>,
    instances: Vec<(Rc<Module<C>>, u32)>, /* the u32 is a lookup in the generics table, for
                                           * space efficiency */
    netlist: Vec<HashSet<GlobalNetMember>> // top_level_ports: HashMap<Rc<str>, Vec<GlobalNetId>>
}

impl<'a, C: BaseWorld> ElaborationContext<'a, C> {
    pub fn new(project: &'a Project<C>) -> Self {
        Self {
            project,
            generics: Vec::new(),
            instances: Vec::new(),
            // As always make the 1 netlist
            netlist: vec![HashSet::from([GlobalNetMember::One])]
        }
    }

    fn intern_generics(&mut self, generics: &HashMap<Rc<str>, u16>) -> u32 {
        for i in 0..self.generics.len() {
            if self.generics[i] == *generics {
                return i as u32;
            }
        }
        self.generics.push(generics.clone());
        (self.generics.len() - 1) as u32
    }

    fn atomically_merge(
        &mut self,
        from: Vec<Option<GlobalNetId>>,
        to: Vec<Option<GlobalNetId>>,
        refs: &mut HashMap<Rc<str>, Vec<Option<GlobalNetId>>>
    ) {
        // Same merging algorithm as "merge_all_nets" in local_lowerer
        assert_eq!(from.len(), to.len());

        let num_nets = self.netlist.len();
        let mut parent: Vec<usize> = (0..num_nets).collect();

        fn find(parent: &mut [usize], mut x: usize) -> usize {
            while parent[x] != x {
                parent[x] = parent[parent[x]];
                x = parent[x];
            }
            x
        }

        for (&na, &nb) in from.iter().zip(to.iter()) {
            if let (Some(x), Some(y)) = (na, nb) {
                let rx = find(&mut parent, x.0);
                let ry = find(&mut parent, y.0);
                if rx != ry {
                    let (low, high) = (rx.min(ry), rx.max(ry));
                    parent[high] = low;
                }
            }
        }

        let mut old_nets = std::mem::take(&mut self.netlist);
        for i in 0..num_nets {
            let root = find(&mut parent, i);
            if root != i {
                let moved = std::mem::take(&mut old_nets[i]);
                old_nets[root].extend(&moved);
            }
        }

        let mut remap = vec![GlobalNetId(0); num_nets];
        for (i, net) in old_nets.into_iter().enumerate() {
            if parent[i] == i {
                let new_id = GlobalNetId(self.netlist.len());
                self.netlist.push(net);
                remap[i] = new_id;
            }
        }

        for i in 0..num_nets {
            remap[i] = remap[parent[i]];
        }

        // We now do the reference remapping
        for (k, v) in refs.iter_mut() {
            for id in v.iter_mut() {
                match id {
                    Some(id) => {
                        *id = remap[id.0];
                    }
                    None => {}
                }
            }
        }
        // And bam! we have merged 2 nets
    }

    // This is the recursive elaboration engine, that gets everything down into
    // a single netlist
    // annoyingly
    // We will have to copy some of the merging techniques from the local lowerer for this
    // But there won't be any "error" cases, so it should be much simpler to elaborate after
    // All the validation has been done
    pub fn add_module(
        &mut self,
        module: &Rc<Module<C>>,
        generics: &HashMap<Rc<str>, u16>
    ) -> HashMap<Rc<str>, Vec<Option<GlobalNetId>>> {
        // So how do we do this?
        // We start with the instantiations, and create a hashmap of hashmaps
        // After checking if this is a builtin module of course
        match module.as_ref() {
            Module::Builtin(builtin) => {
                let instance_id = self.instances.len() as u32;
                // Unfortunately we will actually have to create complete netlists here
                // Though we can actually add in "netlist" trimming at each elaboration
                // level to compact the netlist of completely unconnected builtin ports
                // But honestly, this isn't needed just yet
                let interned = self.intern_generics(generics);
                self.instances.push((Rc::clone(module), interned));
                let (ports, _) = builtin.resolve_ports(generics, &self.project.config);

                let mut result_map = HashMap::new();

                for port in ports {
                    let id = builtin.port_id(generics, &self.project.config, port.name);
                    let mut vec = Vec::new();
                    for i in 0..port.width {
                        let global_id = GlobalNetId(self.netlist.len());
                        self.netlist.push(HashSet::from([GlobalNetMember::Instance {
                            id: instance_id,
                            port: id,
                            bit: i
                        }]));
                        vec.push(Some(global_id));
                    }
                    result_map.insert(Rc::from(port.name), vec);
                }
                result_map
            }
            Module::Structural(structural) => {
                // So how do we want to approach this? do we first "add_module" on each child?
                // I think so...
                let mut instance_ports_map = HashMap::new();
                for (child, (module2, generics2)) in structural.instantiations.iter() {
                    let mod2 = structural.imports.get(module2).unwrap();
                    instance_ports_map.insert(Rc::clone(child), self.add_module(mod2, generics2));
                }

                // Okay, so now here we create the 2 joining maps
                let mut result_map = HashMap::new();

                for x in structural.port_specs.iter() {
                    result_map.insert(Rc::clone(&x.name), vec![None; x.size as usize]);
                }

                let mut join_map = HashMap::new();

                for (instance, port_map) in instance_ports_map.iter() {
                    let mut empty_clone = HashMap::new();
                    for (port, v) in port_map.iter() {
                        empty_clone.insert(Rc::clone(port), vec![None::<GlobalNetId>; v.len()]);
                    }
                    join_map.insert(Rc::clone(instance), empty_clone);
                }

                // So now we go over every member, though we want to map the first to `one`
                let mut from_join_vec = Vec::new();
                let mut to_join_vec = Vec::new();

                for net in structural.local_nets.iter() {
                    // Okay, we should be allocating a global member for this
                    // The only purpose of which really is to have an "ID" to merge everything
                    // into...
                    let global_id = GlobalNetId(self.netlist.len());
                    let mut global_net = HashSet::new();
                    for v in net.iter() {
                        match v {
                            LocalNetMember::Port { name, bit } => {
                                // result_map[name][*bit as usize] = Some(global_id);
                                result_map
                                    .entry(Rc::clone(name))
                                    .and_modify(|v| v[*bit as usize] = Some(global_id));
                            }
                            LocalNetMember::Instance { name, port, bit } => {
                                join_map.entry(Rc::clone(name)).and_modify(|instance| {
                                    instance
                                        .entry(Rc::clone(port))
                                        .and_modify(|v| v[*bit as usize] = Some(global_id));
                                });
                            }
                            LocalNetMember::One => {
                                from_join_vec.push(Some(global_id));
                                to_join_vec.push(Some(GlobalNetId(0)));
                            }
                            LocalNetMember::InstanceMulti { name, port, bit } => {
                                let old_id = instance_ports_map[name][port][*bit as usize];
                                // Safe to assert because we are directly connecting to builtin
                                // components only here
                                let Some(old_id) = old_id else { unreachable!() };
                                // And now we copy the old state into this state
                                global_net.extend(&self.netlist[old_id.0]);
                            }
                        }
                    }
                    self.netlist.push(global_net)
                }

                // Now we set up the vectors that we are atomically merging together
                for (instance, ports) in instance_ports_map.iter() {
                    for (port, nets) in ports.iter() {
                        let join = &join_map[instance][port];
                        from_join_vec.extend(join);
                        to_join_vec.extend(nets);
                    }
                }

                // And now we atomically merge
                self.atomically_merge(from_join_vec, to_join_vec, &mut result_map);

                result_map
            }
        }
    }

    // The Hashmap from Rc<str> to u16 is port ID remapping
    pub fn add_base_module(&mut self, module: &Rc<Module<C>>) -> HashMap<Rc<str>, u16> {
        let Module::Structural(structural) = module.as_ref() else {
            panic!("Cannot use a builtin as the base module!")
        };

        let port_remap: HashMap<Rc<str>, u16> = structural
            .port_specs
            .iter()
            .enumerate()
            .map(|(idx, p)| (Rc::clone(&p.name), idx as u16))
            .collect();

        let results = self.add_module(module, &HashMap::new());

        for (k, v) in results {
            let idx = port_remap[&k];
            for (i, v) in v.iter().enumerate() {
                match v {
                    Some(id) => {
                        self.netlist[id.0].insert(GlobalNetMember::Port {
                            id: idx,
                            bit: i as u16
                        });
                    }
                    None => {}
                }
            }
        }

        port_remap
    }
}

// Get the minimum spanning tree for wire connections via prims algorithm
fn prim_mst(items: &[(ComponentHandle, Pin)], positions: &[FixedVec3]) -> Vec<Wire> {
    let n = items.len();
    if n <= 1 {
        return Vec::new();
    }

    let mut in_mst = vec![false; n];
    let mut min_dist = vec![f64::INFINITY; n];
    let mut parent: Vec<Option<usize>> = vec![None; n];
    let mut mst_edges = Vec::with_capacity(n - 1);
    min_dist[0] = 0.;
    for _ in 0..n {
        let mut u = None;
        let mut best_dist = f64::INFINITY;
        for i in 0..n {
            if !in_mst[i] && min_dist[i] < best_dist {
                best_dist = min_dist[i];
                u = Some(i);
            }
        }

        let u = match u {
            Some(idx) => idx,
            None => break
        };

        in_mst[u] = true;
        if let Some(p) = parent[u] {
            mst_edges.push(Wire {
                from_component: items[u].0,
                from_pin: items[u].1,
                to_component: items[p].0,
                to_pin: items[p].1
            });
        }

        let u_pos = positions[u];
        for v in 0..n {
            if !in_mst[v] {
                let v_pos = positions[v];
                let distance = (u_pos - v_pos).square_magnitude();
                if distance <= min_dist[v] {
                    min_dist[v] = distance;
                    parent[v] = Some(u);
                }
            }
        }
    }
    mst_edges
}

pub fn elaborate<C: BaseWorld>(
    project: &Project<C>,
    module: Rc<Module<C>>,
    to: WorldType
) -> World<C> {
    // let world = World::new(to);

    // Since at this point we shouldn't have any errors, we should just be able to have fun :3

    let mut context = ElaborationContext::new(project);
    let port_mapping = context.add_base_module(&module);
    let Module::Structural(structural) = module.as_ref() else {
        unreachable!()
    };
    // // For now let's dump what we have
    // println!("Elaborated Module:");
    // println!("  Ports:");
    // for (k, v) in port_mapping {
    //     println!("    {k}[{}] -> {v}", structural.port_connections[&k].len())
    // }
    // println!("  Generics:");
    // for (idx, g) in context.generics.iter().enumerate() {
    //     println!(
    //         "    {idx}: <{}>",
    //         g.iter()
    //             .map(|(name, value)| format!("{name} := {value}"))
    //             .collect::<Vec<_>>()
    //             .join(", ")
    //     );
    // }
    // println!("  Instances:");
    // for (idx, (module, generic)) in context.instances.iter().enumerate() {
    //     let Module::Builtin(builtin) = module.as_ref() else {
    //         unreachable!()
    //     };
    //     println!("    {idx}: {}<{generic}>", builtin.path());
    // }
    // println!("  Nets:");
    // for (idx, net) in context.netlist.iter().enumerate() {
    //     println!("    {idx}:");
    //     for v in net.iter() {
    //         match v {
    //             GlobalNetMember::Port { id, bit } => println!("      {id}[{bit}]"),
    //             GlobalNetMember::Instance { id, port, bit } => println!("
    // {id}.{port}[{bit}]"),             GlobalNetMember::One => println!("      '1'")
    //         }
    //     }
    // }

    // Okay, now that we have a global netlist, what are our remaining steps!

    // First off we need to find placements for each of the instances

    // So to do that, let's destructure stuff

    let ElaborationContext {
        generics,
        instances,
        netlist,
        ..
    } = context;

    // Then create the world
    let mut world = World::new(to);

    let bounds = instances
        .iter()
        .map(|(i, g)| {
            let Module::Builtin(builtin) = i.as_ref() else {
                unreachable!()
            };
            let generic = &generics[*g as usize];
            if project.config.single_tile_components {
                (1, 1)
            } else if project.config.black_box {
                (0, 0)
            } else {
                builtin.cells_size(generic, &project.config)
            }
        })
        .collect::<Vec<_>>();

    let GridPlacement {
        width: grid_width,
        depth: grid_depth,
        offset_queue: oq
    } = GridPlacement::solve(bounds, &project.config);

    // Now that we have the placement, we have part 1 of finally being able to create the circuit
    // board

    // Part 2 is the widths of every single port on each side

    let total_input_ports_width: i32 = structural
        .port_specs
        .iter()
        .filter(|x| x.direction == PortDirection::In)
        .map(|x| x.size as i32 + 2)
        .sum();

    let total_output_ports_width: i32 = structural
        .port_specs
        .iter()
        .filter(|x| x.direction == PortDirection::Out)
        .map(|x| x.size as i32 + 2)
        .sum();

    let total_inout_ports_width: i32 = structural
        .port_specs
        .iter()
        .filter(|x| x.direction == PortDirection::Inout)
        .map(|x| x.size as i32 + 2)
        .sum();

    // +4 to placement width as what we want is a gap
    // +4 to input width as we want the top right to be the '1' signal
    // 1------*
    // |      |
    // I CCCC O
    // I CCCC O
    // I CCCC O
    // |      |
    // *-DDDD-*
    //
    // Visually something like that where width goes up-down and depth goes left-right
    // 1 is the '1' signal (if it is used
    // I is an input
    // D is an inout
    // O is an output
    // C is a regular component
    let true_width = grid_width.max(total_input_ports_width.max(total_output_ports_width)) + 4;
    let true_depth = grid_depth.max(total_inout_ports_width) + 4;

    let board = CircuitBoard::new(true_width, true_depth);

    let offset_queue = oq
        .into_iter()
        .map(|(x, z)| board.cell_pos(x + 2, z + 2, true))
        .collect();

    let up = Quaternion::from_angle_z(Deg(180.));
    let reversed = Quaternion::from(Euler::new(Deg(0.), Deg(180.), Deg(180.)));
    let left = Quaternion::from(Euler::new(Deg(0.), Deg(90.), Deg(180.)));
    let right = Quaternion::from(Euler::new(Deg(0.), Deg(270.), Deg(180.)));

    let board_handle = world.place(
        board.clone(),
        ComponentHandle::ROOT,
        FixedVec3::default(),
        up
    );

    // So now we place the ports, let's start with the inverter

    // We will gate this to there being things connected to the `1` net eventually, but for now

    let inverter_pos = board.cell_pos(0, 0, true);

    // Only add in the '1' connection if it is warranted
    let one_handle = if netlist[0].len() > 1 {
        world.place(Inverter, board_handle, inverter_pos, up)
    } else {
        ComponentHandle::ROOT
    };

    let mut port_handles: Vec<Vec<ComponentHandle>> = vec![Vec::new(); structural.port_specs.len()];

    let mut next_input_x = 2;
    let mut next_output_x = 2;
    let mut next_inout_z = 2;

    for (i, port) in structural.port_specs.iter().enumerate() {
        let l1 = if port.size == 1 {
            Label::new(port.name.as_ref())
        } else {
            Label::new(format!("{}:0", port.name))
        };
        match port.direction {
            PortDirection::In => {
                // Okay we start with the label
                world.place(l1, board_handle, board.cell_pos(next_input_x, 0, true), up);
                next_input_x += 1;
                for s in 0..port.size {
                    port_handles[i].push(world.place(
                        ChubbySocket,
                        board_handle,
                        board.cell_pos(next_input_x, 0, true),
                        reversed
                    ));
                    next_input_x += 1;
                }
                if port.size > 1 {
                    let l2 = Label::new(format!("{}:{}", port.name, port.size - 1));
                    world.place(l2, board_handle, board.cell_pos(next_input_x, 0, true), up);
                }
                next_input_x += 1;
            }
            PortDirection::Out => {
                world.place(
                    l1,
                    board_handle,
                    board.cell_pos(next_output_x, true_depth - 1, true),
                    reversed
                );
                next_output_x += 1;
                for s in 0..port.size {
                    port_handles[i].push(world.place(
                        ChubbySocket,
                        board_handle,
                        board.cell_pos(next_output_x, true_depth - 1, true),
                        up
                    ));
                    next_output_x += 1;
                }
                if port.size > 1 {
                    let l2 = Label::new(format!("{}:{}", port.name, port.size - 1));
                    world.place(
                        l2,
                        board_handle,
                        board.cell_pos(next_output_x, true_depth - 1, true),
                        reversed
                    );
                }
                next_output_x += 1;
            }
            PortDirection::Inout => {
                world.place(
                    l1,
                    board_handle,
                    board.cell_pos(true_width - 1, next_inout_z, true),
                    right
                );
                next_inout_z += 1;
                for s in 0..port.size {
                    port_handles[i].push(world.place(
                        ChubbySocket,
                        board_handle,
                        board.cell_pos(true_width - 1, next_inout_z, true),
                        left
                    ));
                    next_inout_z += 1;
                }
                if port.size > 1 {
                    let l2 = Label::new(format!("{}:{}", port.name, port.size - 1));
                    world.place(
                        l2,
                        board_handle,
                        board.cell_pos(true_width - 1, next_inout_z, true),
                        right
                    );
                }
                next_inout_z += 1;
            }
        }
    }

    // Now we need to place all the instances

    let mut builder = WorldBuilder {
        world,
        root: board_handle,
        offset_queue
    };

    // So now we go over each instance and place them

    let mut placed_handles = Vec::new();
    for (i, (instance, generic_index)) in instances.iter().enumerate() {
        placed_handles.push(builder.place(
            {
                let Module::Builtin(b) = instance.as_ref() else {
                    unreachable!()
                };
                b
            },
            &generics[*generic_index as usize],
            &project.config,
            i
        ));
    }

    // Once we are done placing we can get our stuff back
    let WorldBuilder { mut world, .. } = builder;

    // Then convert netlists into the equivalent of circuit states, getting which peg each of them
    // goes to
    let circuit_nets = netlist
        .iter()
        .map(|x| {
            x.iter()
                .map(|y| match *y {
                    GlobalNetMember::Port { id, bit } => (
                        port_handles[id as usize][bit as usize],
                        Pin::create(Input, 0)
                    ),
                    GlobalNetMember::Instance { id, port, bit } => {
                        let (instance, g) = &instances[id as usize];
                        let Module::Builtin(b) = instance.as_ref() else {
                            unreachable!();
                        };
                        let (idx, pin) =
                            b.address(&generics[*g as usize], &project.config, port, bit);
                        (placed_handles[id as usize][idx as usize], pin)
                    }
                    GlobalNetMember::One => (one_handle, Pin::create(Output, 0))
                })
                .collect::<HashSet<_>>()
        })
        .collect::<Vec<_>>();

    // Then do the minimum spanning tree for inputs
    for net in circuit_nets {
        let (inputs, outputs): (Vec<_>, Vec<_>) =
            net.iter().copied().partition(|(_, pin)| pin.ty() == Input);

        // If we have no inputs continue
        if inputs.is_empty() {
            continue;
        }

        let input_positions: Vec<_> = inputs
            .iter()
            .map(|(comp, _)| world.get_info(*comp).position)
            .collect();

        let edges = prim_mst(inputs.as_slice(), input_positions.as_slice());
        for wire in edges {
            world.connect(
                wire.from_component,
                wire.from_pin,
                wire.to_component,
                wire.to_pin
            );
        }
        for (handle, pin) in outputs {
            let pos = world.get_info(handle).position;
            let mut best = None;
            let mut best_dist = f64::INFINITY;
            for (i, pos2) in input_positions.iter().enumerate() {
                let dist = (pos - *pos2).square_magnitude();
                if dist <= best_dist {
                    best_dist = dist;
                    best = Some(i);
                }
            }

            if let Some(best) = best {
                let (to_component, to_pin) = inputs[best];
                world.connect(handle, pin, to_component, to_pin);
            }
        }
    }

    world
}
