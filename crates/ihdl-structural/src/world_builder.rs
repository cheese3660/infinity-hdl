use crate::{builtin::IhdlBuiltin, project_config::ProjectConfig};
use blotter_lib::{
    ComponentHandle,
    World,
    components::{
        circuitry::Inverter,
        miscellaneous::{ChubbySocket, CircuitBoard, Label},
        store::ComponentStore,
    },
    fixed::FixedVec3,
};
use cgmath::Quaternion;
use smallvec::SmallVec;
use std::{collections::HashMap, rc::Rc};

pub trait BaseWorld:
    ComponentStore<Item: From<CircuitBoard> + From<ChubbySocket> + From<Inverter> + From<Label>>
    + 'static
{
}

impl<C> BaseWorld for C where
    C: ComponentStore<Item: From<CircuitBoard> + From<ChubbySocket> + From<Inverter> + From<Label>>
        + 'static
{
}
pub struct WorldBuilder<C>
where
    // CircuitBoard - for the root of the assembly
    // Socket - for top level ports
    // Inverter - for the 1 net
    // Label - to label the top level ports
    C: BaseWorld
{
    pub world: World<C>,
    pub root: ComponentHandle,

    // TODO: We need to store in here a few things, most notably the way we are going to be The
    // components such that they are arrayed out horizontally

    // This is the solved offset queue *after* traversing the hierarchy
    pub offset_queue: Vec<FixedVec3>
}

impl<C: BaseWorld> WorldBuilder<C> {
    pub fn place(
        &mut self,
        instance: &Box<dyn IhdlBuiltin<C>>,
        generics: &HashMap<Rc<str>, u16>,
        config: &ProjectConfig,
        index: usize
    ) -> SmallVec<[ComponentHandle; 2]> {
        let offset = self.offset_queue[index];
        let placement = WorldPlacement {
            builder: self,
            offset
        };
        instance.instantiate_into(generics, config, placement)
    }
}

pub struct WorldPlacement<'a, C>
where
    C: BaseWorld
{
    pub builder: &'a mut WorldBuilder<C>,
    pub offset: FixedVec3
}

impl<'a, C> WorldPlacement<'a, C>
where
    C: BaseWorld
{
    pub fn resolve(
        &mut self,
        i: impl Into<C::Item>,
        p: FixedVec3,
        r: Quaternion<f32>
    ) -> ComponentHandle {
        self.builder.world.place(i, self.builder.root, p, r)
    }
}

// We need to have a solver here that takes a list of tuples and tries to place them in squares

pub struct GridPlacement {
    pub width: i32,
    pub depth: i32,
    pub offset_queue: Vec<(i32, i32)>
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub z: i32,
    pub w: i32,
    pub d: i32
}

impl Rect {
    #[inline]
    pub fn intersects(&self, other: &Rect) -> bool {
        self.x < other.x + other.w
            && self.x + self.w > other.x
            && self.z < other.z + other.d
            && self.z + self.d > other.z
    }
}

fn intersects(to_place: Rect, boxes: &SmallVec<[Rect; 16]>) -> bool {
    // let (x, y, w, d) = to_place;
    // for (cx, cy, cw, cd) in boxes.iter() {}
    for b in boxes.iter() {
        if to_place.intersects(b) {
            return true;
        }
    }
    false
}

impl GridPlacement {
    // First pass placement solver - could be improved, but starts by trying to pack each thing into
    // small grid cells and building a squarelike shape from there
    pub fn solve(from: Vec<(i32, i32)>, config: &ProjectConfig) -> GridPlacement {
        // Alright first let's find the max dimension
        let dimension = from
            .iter()
            .map(|x| x.0.max(x.1))
            .max()
            .unwrap_or(0)
            .max(9 /* Let's target 9 cell squares as a minimum */);
        let mut cells_x = 1;
        let mut cells_z = 1;
        let mut cell_x = 0;
        let mut cell_z = 0;
        let mut cell: SmallVec<[Rect; 16]> = SmallVec::new();
        let mut offsets = vec![(0, 0); from.len()];
        let mut indices: Vec<usize> = (0..from.len()).collect();
        if !config.no_size_sort {
            indices.sort_by_key(|&i| {
                let (w, d) = from[i];
                std::cmp::Reverse(w * d)
            });
        }

        for idx in indices {
            let (sx, sz) = from[idx];
            let mut found = false;
            'search: for x in 0..=(dimension - sx) {
                for z in 0..=(dimension - sz) {
                    let rect = Rect { x, z, w: sx, d: sz };
                    if !intersects(rect, &cell) {
                        found = true;
                        cell.push(rect);
                        offsets[idx] = (x + cell_x * dimension, z + cell_z * dimension);
                        break 'search;
                    }
                }
            }

            if !found {
                cell.clear();
                if cells_x > cells_z && cell_z + 1 < cells_z {
                    cell_z += 1;
                } else if cells_z >= cells_x && cell_x + 1 < cells_x {
                    cell_x += 1;
                } else if cells_x <= cells_z {
                    cell_x = cells_x;
                    cell_z = 0;
                    cells_x += 1;
                } else {
                    cell_x = 0;
                    cell_z = cells_z;
                    cells_z += 1;
                }
                cell.push(Rect {
                    x: 0,
                    z: 0,
                    w: sx,
                    d: sz
                });
                offsets[idx] = ((cell_x * dimension, cell_z * dimension));
            }
        }

        GridPlacement {
            width: cells_x * dimension,
            depth: cells_z * dimension,
            offset_queue: offsets
        }
    }
}
