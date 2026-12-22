use crate::{
    module::{Module, PortLocation, StructuralPort},
    netlist::{GlobalNetId, GlobalNetMember, LocalNetMember, merge_nets},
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
use ihdl_common::ast::PortDir;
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

                merge_nets(
                    &mut self.netlist,
                    from_join_vec.as_slice(),
                    to_join_vec.as_slice(),
                    |to, from| to.extend(from.iter()),
                    |remap| {
                        for (_, value) in result_map.iter_mut() {
                            for id in value.iter_mut() {
                                *id = id.map(|id| remap[id.0]);
                            }
                        }
                    }
                );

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

    // let total_input_ports_width: i32 = structural
    //     .port_specs
    //     .iter()
    //     .filter(|x| x.direction == PortDir::In)
    //     .map(|x| x.size as i32 + 2)
    //     .sum();
    //
    // let total_output_ports_width: i32 = structural
    //     .port_specs
    //     .iter()
    //     .filter(|x| x.direction == PortDir::Out)
    //     .map(|x| x.size as i32 + 2)
    //     .sum();
    //
    // let total_inout_ports_width: i32 = structural
    //     .port_specs
    //     .iter()
    //     .filter(|x| x.direction == PortDir::Inout)
    //     .map(|x| x.size as i32 + 2)
    //     .sum();

    let mut left_ports = vec![];
    let mut right_ports = vec![];
    let mut top_ports = vec![];
    let mut bottom_ports = vec![];

    for port in structural.port_specs.iter() {
        match port.location {
            PortLocation::Auto => match port.direction {
                PortDir::In => left_ports.push((port, i32::MAX)),
                PortDir::Out => right_ports.push((port, i32::MAX)),
                PortDir::Inout => bottom_ports.push((port, i32::MAX))
            },
            PortLocation::Left(v) => left_ports.push((port, v.unwrap_or(i32::MAX))),
            PortLocation::Right(v) => right_ports.push((port, v.unwrap_or(i32::MAX))),
            PortLocation::Top(v) => top_ports.push((port, v.unwrap_or(i32::MAX))),
            PortLocation::Bottom(v) => bottom_ports.push((port, v.unwrap_or(i32::MAX)))
        }
    }

    left_ports.sort_by_key(|x| x.1);
    right_ports.sort_by_key(|x| x.1);
    top_ports.sort_by_key(|x| x.1);
    bottom_ports.sort_by_key(|x| x.1);

    fn to_actual_offset(ports: Vec<(&StructuralPort, i32)>) -> (Vec<(&StructuralPort, i32)>, i32) {
        let (neg, pos): (Vec<_>, Vec<_>) = ports.into_iter().partition(|x| x.1 < 0);
        let mut neg_accum = 0;
        let mut pos_accum = 0;
        let mut neg_result = vec![];
        let mut accum = 0;
        for (v, _) in neg.into_iter().rev() {
            // neg_result.push((neg[i]));
            neg_accum -= (v.size as i32) + 2;
            accum += (v.size as i32) + 2;
            neg_result.push((v, neg_accum));
        }
        let mut pos_result = vec![];
        for (v, _) in pos {
            let s = v.size as i32;
            accum += (v.size as i32) + 2;
            pos_result.push((v, pos_accum));
            pos_accum += (s) + 2;
        }
        neg_result.extend(pos_result);
        (neg_result, accum)
    }

    let (left_ports, left_size) = to_actual_offset(left_ports);
    let (right_ports, right_size) = to_actual_offset(right_ports);
    let (top_ports, top_size) = to_actual_offset(top_ports);
    let (bottom_ports, bottom_size) = to_actual_offset(bottom_ports);

    // +4 to placement width as what we want is a gap
    // +4 to input width as we want the top right to be the '1' signal
    // 1-TTTT-*
    // |      |
    // L CCCC R
    // L CCCC R
    // L CCCC R
    // |      |
    // *-BBBB-*
    //
    // Visually something like that where width goes up-down and depth goes left-right
    // 1 is the '1' signal (if it is used
    // L is a left port
    // R is a right port
    // B is a bottom port
    // T is a top port
    // C is a regular component
    //
    // TODO: Redo this to take into account the port placement attributes

    // let true_width = grid_width.max(total_input_ports_width.max(total_output_ports_width)) + 4;
    // let true_depth = grid_depth.max(total_inout_ports_width) + 4;

    let true_width = grid_width.max(left_size.max(right_size)) + 4;
    let true_depth = grid_depth.max(top_size.max(bottom_size)) + 4;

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

    for (port, position) in left_ports.into_iter() {
        let start_position = if position >= 0 {
            2 + position
        } else {
            (true_width - 2) + position
        };
        world.place(
            if port.size == 1 {
                Label::new(port.name.as_ref())
            } else {
                Label::new(format!("{}:0", port.name))
            },
            board_handle,
            board.cell_pos(start_position, 0, true),
            up
        );
        let i = port_mapping[&port.name] as usize;
        for s in 0..port.size {
            port_handles[i].push(world.place(
                ChubbySocket,
                board_handle,
                board.cell_pos(start_position + (s as i32) + 1, 0, true),
                reversed
            ));
        }
        if port.size > 1 {
            world.place(
                Label::new(format!("{}:{}", port.name, port.size - 1)),
                board_handle,
                board.cell_pos(start_position + (port.size as i32) + 1, 0, true),
                up
            );
        }
    }

    for (port, position) in right_ports.into_iter() {
        let start_position = if position >= 0 {
            2 + position
        } else {
            (true_width - 2) + position
        };
        world.place(
            if port.size == 1 {
                Label::new(port.name.as_ref())
            } else {
                Label::new(format!("{}:0", port.name))
            },
            board_handle,
            board.cell_pos(start_position, true_depth - 1, true),
            reversed
        );
        let i = port_mapping[&port.name] as usize;
        for s in 0..port.size {
            port_handles[i].push(world.place(
                ChubbySocket,
                board_handle,
                board.cell_pos(start_position + (s as i32) + 1, true_depth - 1, true),
                up
            ));
        }
        if port.size > 1 {
            world.place(
                Label::new(format!("{}:{}", port.name, port.size - 1)),
                board_handle,
                board.cell_pos(
                    start_position + (port.size as i32) + 1,
                    true_depth - 1,
                    true
                ),
                reversed
            );
        }
    }

    for (port, position) in top_ports.into_iter() {
        let start_position = if position >= 0 {
            2 + position
        } else {
            (true_depth - 2) + position
        };
        world.place(
            if port.size == 1 {
                Label::new(port.name.as_ref())
            } else {
                Label::new(format!("{}:0", port.name))
            },
            board_handle,
            board.cell_pos(0, start_position, true),
            left
        );
        let i = port_mapping[&port.name] as usize;
        for s in 0..port.size {
            port_handles[i].push(world.place(
                ChubbySocket,
                board_handle,
                board.cell_pos(0, start_position + (s as i32) + 1, true),
                right
            ));
        }
        if port.size > 1 {
            world.place(
                Label::new(format!("{}:{}", port.name, port.size - 1)),
                board_handle,
                board.cell_pos(0, start_position + (port.size as i32) + 1, true),
                left
            );
        }
    }

    for (port, position) in bottom_ports.into_iter() {
        let start_position = if position >= 0 {
            2 + position
        } else {
            (true_depth - 2) + position
        };
        world.place(
            if port.size == 1 {
                Label::new(port.name.as_ref())
            } else {
                Label::new(format!("{}:0", port.name))
            },
            board_handle,
            board.cell_pos(true_width - 1, start_position, true),
            right
        );
        let i = port_mapping[&port.name] as usize;
        for s in 0..port.size {
            port_handles[i].push(world.place(
                ChubbySocket,
                board_handle,
                board.cell_pos(true_width - 1, start_position + (s as i32) + 1, true),
                left
            ));
        }
        if port.size > 1 {
            world.place(
                Label::new(format!("{}:{}", port.name, port.size - 1)),
                board_handle,
                board.cell_pos(
                    true_width - 1,
                    start_position + (port.size as i32) + 1,
                    true
                ),
                right
            );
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
