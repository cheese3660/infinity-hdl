use crate::{
    PinType::{Input, Output},
    byte_writer::{ByteWriteable, ByteWriter},
    circuit_closure::CircuitClosureBuilder,
    components::{CheeseUtilStore, ComponentInterface, VanillaStore, store::ComponentStore},
    data_types::Version,
    fixed::{Fixed, FixedVec3},
};
use cgmath::Quaternion;
use itertools::Itertools;
use serde::{Deserialize, Serialize};
use smallbitvec::SmallBitVec;
use std::{
    collections::{HashMap, HashSet, VecDeque},
    fmt::Display
};

mod byte_writer;
pub mod circuit_closure;
pub mod components;
mod custom_data_builder;
pub mod data_types;
pub mod fixed;

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
pub enum PinType {
    Input,
    Output
}

#[derive(Default, Debug, Copy, Clone, Eq, PartialEq, Hash, Ord, PartialOrd)]
pub struct ComponentHandle(pub i32);
impl ComponentHandle {
    pub const ROOT: ComponentHandle = ComponentHandle(0);
}

impl Display for ComponentHandle {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "C-{}", self.0)
    }
}

// bit_struct! {
//     pub struct Pin(u16) {
//         ty: PinType,
//         index: u15,
//     }
// }

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
pub struct Pin(u16);

impl Pin {
    pub const fn ty(self) -> PinType {
        if self.0 >= 0x8000 { Output } else { Input }
    }

    pub const fn index(self) -> u16 {
        self.0 & 0x7fff
    }

    // Need a way to const create a pin
    pub const fn create(ty: PinType, mut index: u16) -> Pin {
        index &= 0x7FFF;
        if let Output = ty {
            index |= 0x8000;
        }
        Pin(index)
    }

    pub fn get(self, vec: &SmallBitVec) -> bool {
        assert_eq!(self.ty(), Input);
        vec[self.index() as usize]
    }
}

impl Display for Pin {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(
            f,
            "{}-{}",
            if self.ty() == Input { "I" } else { "O" },
            self.index()
        )
    }
}

#[derive(Debug, Copy, Clone)]
#[repr(C)]
pub struct Wire {
    pub from_component: ComponentHandle,
    pub to_component: ComponentHandle,
    pub from_pin: Pin,
    pub to_pin: Pin
}

impl Wire {
    pub(crate) fn transpose(self) -> Self {
        Self {
            from_component: self.to_component,
            to_component: self.from_component,
            from_pin: self.to_pin,
            to_pin: self.from_pin
        }
    }
}

// This is the runtime component information that is shared between every component

#[derive(Debug, Copy, Clone)]
pub struct ComponentInfo {
    pub parent: ComponentHandle,
    pub num_inputs: u16,
    pub num_outputs: u16,
    pub position: FixedVec3,
    pub rotation: Quaternion<f32>
}

#[derive(Debug, Default, Eq, PartialEq, Clone, Hash, Copy, Serialize, Deserialize)]
pub enum WorldType {
    #[default]
    World,
    PartialWorld
}

#[derive(Debug, Default)]
pub struct World<C: ComponentStore> {
    pub ty: WorldType,
    // component_datas: boxcar::Vec<RefCell<C>>,
    component_infos: Vec<ComponentInfo>,
    store: C,
    edges: Vec<Wire>
}

macro_rules! assert_valid {
    ($handle:ident for $self:ident) => {
        if $handle.0 > $self.store.count() {
            panic!("Component {} does not exist", $handle)
        }
        if $handle.0 < 0 {
            panic!("Component {} does not exist", $handle)
        }
    };
}

impl<C: ComponentStore> World<C> {
    pub const CURRENT_VERSION: &'static str = "0.92.4";

    pub fn new(ty: WorldType) -> World<C> {
        Self {
            ty,
            component_infos: Vec::new(),
            store: C::default(),
            edges: Vec::new()
        }
    }

    pub fn place(
        &mut self,
        component: impl Into<C::Item>,
        parent: ComponentHandle,
        rel_pos: FixedVec3,
        rel_rot: Quaternion<f32>
    ) -> ComponentHandle {
        assert_valid!(parent for self);
        let result = component.into();
        let info = ComponentInfo {
            parent,
            num_inputs: result.num_inputs(),
            num_outputs: result.num_outputs(),
            position: rel_pos,
            rotation: rel_rot
        };
        self.component_infos.push(info);
        // self.component_datas.push(RefCell::new(result));
        ComponentHandle(self.store.insert(result) + 1i32)
    }

    pub fn get(&self, index: ComponentHandle) -> C::ItemRef<'_> {
        assert_valid!(index for self);
        self.store.get(index.0 - 1).unwrap()
    }

    pub fn get_mut(&self, index: ComponentHandle) -> C::ItemRefMut<'_> {
        assert_valid!(index for self);
        self.store.get_mut(index.0 - 1).unwrap()
    }

    pub fn get_info(&self, index: ComponentHandle) -> ComponentInfo {
        assert_valid!(index for self);
        self.component_infos[(index.0 - 1) as usize]
    }

    pub fn connect(
        &mut self,
        from_component: ComponentHandle,
        from_pin: Pin,
        to_component: ComponentHandle,
        to_pin: Pin
    ) {
        assert_valid!(from_component for self);
        assert_valid!(to_component for self);
        let a_info: ComponentInfo = self.component_infos[from_component.0 as usize - 1];
        let (a_in, a_out) = (a_info.num_inputs, a_info.num_outputs);
        let b_info: ComponentInfo = self.component_infos[to_component.0 as usize - 1];
        let (b_in, b_out) = (b_info.num_inputs, b_info.num_outputs);
        if from_pin.ty() == Input && from_pin.index() >= a_in {
            panic!(
                "{} does not exist on {} ({})",
                from_pin,
                from_component,
                self.store.get(from_component.0 - 1).unwrap().id()
            )
        }
        if from_pin.ty() == Output && from_pin.index() >= a_out {
            panic!(
                "{} does not exist on {} ({})",
                from_pin,
                from_component,
                self.store.get(from_component.0 - 1).unwrap().id()
            )
        }
        if to_pin.ty() == Input && to_pin.index() >= b_in {
            panic!(
                "{} does not exist on {} ({})",
                to_pin,
                to_component,
                self.store.get(to_component.0 - 1).unwrap().id()
            )
        }
        if to_pin.ty() == Output && to_pin.index() >= b_out {
            panic!(
                "{} does not exist on {} ({})",
                to_pin,
                to_component,
                self.store.get(to_component.0 - 1).unwrap().id()
            )
        }
        self.edges.push(Wire {
            from_component,
            to_component,
            from_pin,
            to_pin
        });
    }

    // Now let's build up the world closure, to see what is necessary
    pub fn build<S: ByteWriteable>(&self) -> S {
        let mut result = ByteWriter::default();

        // Header
        result.write_raw(&[
            0x4C, 0x6F, 0x67, 0x69, 0x63, 0x20, 0x57, 0x6F, 0x72, 0x6C, 0x64, 0x20, 0x73, 0x61,
            0x76, 0x65
        ]);
        // Save format version
        result.write(0x07u8 /* Save format version */);
        // Game version
        result.write(Version::from(Self::CURRENT_VERSION));
        result.write(match self.ty {
            WorldType::World => 0x01u8,
            WorldType::PartialWorld => 0x02u8
        });

        // Number of components and wires
        result.write(self.component_infos.len() as i32);
        result.write(self.edges.len() as i32);

        // Mod versions
        let mods = self
            .store
            .iter()
            .filter_map(|x| x.1.mod_info())
            .collect::<HashSet<_>>();
        result.write(mods.len() as i32);
        mods.iter().for_each(|(name, version)| {
            result.write(*name);
            result.write(*version);
        });

        // Component IDs map
        // let component_ids: HashMap<&'static str, u16> = self.component_datas.iter().map(|x|
        // x.1.borrow().id()).unique().zip(0..).collect();
        let mut component_ids = HashMap::new();
        for info in self.store.iter() {
            let id = info.1.id();
            if !component_ids.contains_key(id) {
                component_ids.insert(id, component_ids.len() as u16);
            }
        }
        // return result.build();

        // println!("{component_ids:?}");
        result.write(component_ids.len() as i32);
        component_ids.iter().for_each(|(name, id)| {
            result.write(*id);
            result.write(*name);
        });

        // Now we actually need to do the graph closure and dependency ordering

        // Let's start with the graph closure
        let mut builder = CircuitClosureBuilder::default();
        for (index, info) in self.component_infos.iter().enumerate() {
            let this = ComponentHandle(index as i32 + 1);
            for i in 0..info.num_inputs {
                builder.register(this, Pin::create(Input, i))
            }
            for i in 0..info.num_outputs {
                builder.register(this, Pin::create(Output, i))
            }
        }

        for edge in self.edges.iter() {
            // We have to handle 4 cases, one is where an edge is one way
            match (edge.from_pin.ty(), edge.to_pin.ty()) {
                (Input, Input) => builder.link(false, *edge),
                (Input, Output) => builder.link(true, *edge),
                (Output, Input) => builder.link(true, edge.transpose()),
                (Output, Output) => { /* This is an impossible linkage */ }
            }
        }

        for (index, data) in self.store.iter() {
            let this = ComponentHandle(index as i32 + 1);
            for mut link in data.linked_inputs() {
                let one_way = link.one_way().get();
                let from = link.from().get();
                let to = link.to().get();
                let wire = Wire {
                    from_component: this,
                    to_component: this,
                    from_pin: Pin::create(Input, from.value()),
                    to_pin: Pin::create(Input, to.value())
                };
                builder.link(one_way, wire);
            }
        }

        let mut circuit_states = builder.close();

        // Now lets do a best effort first state of the graph
        for (index, data) in self.store.iter() {
            let info = &self.component_infos[index as usize];
            let this = ComponentHandle(index as i32 + 1);
            if info.num_outputs > 0 {
                let mut vec = SmallBitVec::new();
                for i in (0..info.num_inputs).rev() {
                    let input_state = circuit_states.get(this, Pin::create(Input, i));
                    vec.push(circuit_states.get_value(input_state))
                }
                let out = data.initial_state(vec);
                for i in 0..info.num_outputs {
                    let output_state = circuit_states.get(this, Pin::create(Output, i));
                    if out.get(i as usize).unwrap() {
                        circuit_states.set(output_state)
                    }
                }
            }
        }

        // Now we have the initial circuit state we need to get the dependency graph for how to
        // build stuff
        // This is easier given all nodes have an indegree of 1
        // let mut in_degree = vec![0; self.component_infos.len()];
        // let mut visited = vec![false; self.component_infos.len()];
        let mut adj = HashMap::new(); // Using a hashmap as the typical topology is one with a lot of children that don't have children
        let mut queue = VecDeque::new();
        for (child, info) in self.component_infos.iter().enumerate() {
            let parent = info.parent;
            if parent == ComponentHandle::ROOT {
                queue.push_back(child);
            } else {
                adj.entry((parent.0 - 1) as usize)
                    .or_insert(Vec::new())
                    .push(child);
            }
        }

        while !queue.is_empty() {
            let top = queue.pop_front().unwrap();

            // This is where we actually build the component
            let info = &self.component_infos[top];
            let data = &self.store.get(top as i32).unwrap();

            let address = (top as i32) + 1;
            result.write(address);
            result.write(info.parent.0);

            let id = data.id();
            let index = component_ids[id];
            result.write(index);

            result.write(info.position);
            result.write(info.rotation);

            result.write(info.num_inputs as i32);
            for i in 0..info.num_inputs {
                let state = circuit_states.get(ComponentHandle(address), Pin::create(Input, i));
                result.write(state.id());
            }

            result.write(info.num_outputs as i32);
            for i in 0..info.num_outputs {
                let state = circuit_states.get(ComponentHandle(address), Pin::create(Output, i));
                result.write(state.id());
            }

            let cdata = data.custom_data();
            result.write(cdata.len() as i32);
            result.write_raw(cdata.as_slice());

            // And now we are done with this component, so we queue the next one
            if let Some(v) = adj.get(&top) {
                for n in v {
                    queue.push_back(*n);
                }
                // Let memory drain while we do this, as we are going to be using more memory
                // elsewhere
                adj.remove(&top);
            }
        }

        // Wire time
        for edge in self.edges.iter() {
            // Write the peg address
            result.write(if edge.from_pin.ty() == Input {
                1u8
            } else {
                2u8
            });
            result.write(edge.from_component.0);
            result.write(edge.from_pin.index() as i32);

            result.write(if edge.to_pin.ty() == Input { 1u8 } else { 2u8 });
            result.write(edge.to_component.0);
            result.write(edge.to_pin.index() as i32);

            result.write(circuit_states.get(edge.from_component, edge.from_pin).id());

            result.write(0f32);
        }

        // Finally the circuit state time
        if self.ty == WorldType::World {
            // Now we have to build the circuit state array
            result.write(circuit_states.states.len() as i32);
            let mut shift = 0;
            let mut cur: u8 = 0;
            for state in circuit_states.states.iter() {
                if state {
                    cur |= 1 << shift;
                }
                shift += 1;
                if shift == 8 {
                    result.write(cur);
                    cur = 0;
                    shift = 0;
                }
            }
            if shift != 0 {
                result.write(cur);
            }
        } else {
            let all_active = circuit_states
                .states
                .iter()
                .enumerate()
                .filter_map(|(id, active)| if active { Some(id as i32) } else { None })
                .collect::<Vec<_>>();
            result.write(all_active.len() as i32);
            for v in all_active {
                result.write(v);
            }
        }

        result.write_raw(&[
            0x72, 0x65, 0x64, 0x73, 0x74, 0x6F, 0x6E, 0x65, 0x20, 0x73, 0x75, 0x78, 0x20, 0x6C,
            0x6F, 0x6C
        ]);
        result.build()
    }

    pub const GLOBAL_SCALE: Fixed = Fixed(300);
    pub const CELL_OFFSET: Fixed = Fixed(150);

    pub fn cell_edge_to_global(cell_x: impl Into<Fixed>) -> Fixed {
        cell_x.into() * Self::GLOBAL_SCALE
    }
}

pub type VanillaWorld = World<VanillaStore>;

pub type CheeseUtilWorld = World<CheeseUtilStore>;
