// This module specifically implements the circuit closure system
use crate::{ComponentHandle, Pin, Wire};
use itertools::Itertools;
use smallbitvec::SmallBitVec;
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
pub(crate) struct PinAddress(ComponentHandle, Pin);

#[derive(Debug, Default)]
pub(crate) struct CircuitClosureBuilder {
    // We need the actual set of clusters */
    //
    // -1 in here means that it was collapsed
    states:
        HashMap<PinAddress, i32 /* allow up to u32 here so we can compress it down later */>,
    unidirectional:
        HashMap<PinAddress, Vec<PinAddress> /* an output can be connected to multiple pins */>
}

impl CircuitClosureBuilder {
    pub(crate) fn register(&mut self, handle: ComponentHandle, pin: Pin) {
        self.states
            .insert(PinAddress(handle, pin), self.states.len() as i32);
    }

    pub(crate) fn link(&mut self, one_way: bool, link: Wire) {
        if one_way {
            // self.unidirectional.insert(PinAddress(link.from_component, link.from_pin),
            // PinAddress(link.to_component, link.to_pin));
            self.unidirectional
                .entry(PinAddress(link.from_component, link.from_pin))
                .or_insert(Vec::new())
                .push(PinAddress(link.to_component, link.to_pin));
        } else {
            let start_state = self.states[&PinAddress(link.from_component, link.from_pin)];
            let end_state = self.states[&PinAddress(link.to_component, link.to_pin)];
            if start_state != end_state {
                // Here we collapse down the states, we'll compact them later when we actually build
                // the closure
                for (_, v) in self.states.iter_mut() {
                    if *v == end_state {
                        *v = start_state;
                    }
                }
            }
        }
    }

    fn collapse_unidirectional(&mut self) {
        // What we need to do here, a 2 step repeated shake until converged
        let mut converging = true;
        // Keep using the vector at the top to stop repeated reallocation on each step
        let mut redundant_links = Vec::new();
        while converging {
            converging = false;
            // Step 1 - remove links that map to themselves

            for key1 in self.unidirectional.keys() {
                let source = self.states[key1];
                for target in self.unidirectional[key1].iter() {
                    if source == self.states[target] {
                        converging = true;
                        redundant_links.push((*key1, *target));
                    }
                }
            }

            for (key, target) in redundant_links.iter() {
                self.unidirectional
                    .get_mut(key)
                    .unwrap()
                    .retain(|&x| x != *target);
                if self.unidirectional.get_mut(key).unwrap().is_empty() {
                    self.unidirectional.remove(key);
                }
            }

            redundant_links.clear();

            // So now we know for this step, that nothing will map immediately to itself
            for key1 in self.unidirectional.keys() {
                let source = self.states[key1];
                let mut targets = self.unidirectional[key1].clone();
                for key2 in self.unidirectional.keys() {
                    if key1 == key2 {
                        continue;
                    }

                    // Now we know key1 does not equal key2
                    for target in self.unidirectional[key2].iter() {
                        // Now we need to do a comparison of this target to every other target in
                        // targets, to see if they drive the same state
                        let target_state = self.states[target];
                        targets.retain(|x| self.states[x] != target_state);
                    }
                }

                // So now we have a list of all targets that are solely being driven by this
                for target in targets.iter() {
                    converging = true;
                    redundant_links.push((*key1, *target));
                }
            }

            // And we clear out the redundant links here
            for (key, target) in redundant_links.iter() {
                self.unidirectional
                    .get_mut(key)
                    .unwrap()
                    .retain(|&x| x != *target);
                if self.unidirectional.get_mut(key).unwrap().is_empty() {
                    self.unidirectional.remove(key);
                }
            }
            redundant_links.clear();
        }
    }

    pub(crate) fn close(mut self) -> CircuitClosure {
        // We need to collapse unidirectional links into 2 way links first
        self.collapse_unidirectional();

        let mut unidirectional = HashMap::new();
        let values = self.states.values().map(|x| *x).unique().sorted();
        let mut compact_map = HashMap::new();
        let mut delta = 0;
        let mut expected = 0;
        for value in values {
            delta += value - expected;
            expected = value + 1;
            // println!("{} -> {}", value, value - delta);
            compact_map.insert(value, value - delta);
        }
        let count = compact_map.len();
        let states = SmallBitVec::from_elem(count, false);
        self.states
            .iter_mut()
            .map(|(_, v)| *v = compact_map[v])
            .count();
        for (from, tos) in self.unidirectional.iter() {
            // We might need to close loops here if we actually cared
            for to in tos.iter() {
                let (from_state, to_state) = (self.states[from], self.states[to]);
                if from_state != to_state {
                    // Use a hashset here because I want to reduce the redundant links in the final
                    // closed form of the circuit
                    unidirectional
                        .entry(from_state)
                        .or_insert(HashSet::new())
                        .insert(to_state);
                }
            }
        }
        CircuitClosure {
            states,
            mappings: self.states,
            unidirectional: unidirectional
                .into_iter()
                .map(|(k, set)| (k, set.into_iter().collect()))
                .collect()
        }
    }
}

pub(crate) struct CircuitClosure {
    pub(crate) states: SmallBitVec,
    pub(crate) mappings: HashMap<PinAddress, i32>,
    pub(crate) unidirectional: HashMap<i32, Vec<i32>>
}

pub(crate) struct CircuitState(i32);

impl CircuitState {
    pub(crate) fn id(&self) -> i32 {
        self.0
    }
}

impl CircuitClosure {
    // Since we only do one step of simulation, we just are going to directly set stuff, this is
    // *mainly* for visuals anyways
    pub(crate) fn set(&mut self, state: CircuitState) {
        let mut stack = vec![state.0];
        while !stack.is_empty() {
            let next = stack.pop().unwrap();
            let old = self.states.get(next as usize).unwrap();
            if !old {
                self.states.set(next as usize, true);
                if let Some(v) = self.unidirectional.get(&next) {
                    for x in v {
                        stack.push(*x);
                    }
                }
            }
        }
    }

    pub(crate) fn get(&mut self, comp: ComponentHandle, pin: Pin) -> CircuitState {
        CircuitState(
            self.mappings
                .get(&PinAddress(comp, pin))
                .map(|x| *x)
                .unwrap()
        )
    }

    pub(crate) fn get_value(&mut self, idx: CircuitState) -> bool {
        self.states.get(idx.0 as usize).unwrap()
    }
}
