use std::rc::Rc;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Ord, PartialOrd, Hash)]
pub struct GlobalNetId(pub usize);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Ord, PartialOrd, Hash)]
pub struct LocalNetId(pub usize);

pub trait NetId {
    fn index(self) -> usize;
    fn create(v: usize) -> Self;
}
impl NetId for GlobalNetId {
    fn create(v: usize) -> Self {
        GlobalNetId(v)
    }
    fn index(self) -> usize {
        self.0
    }
}

impl NetId for LocalNetId {
    fn create(v: usize) -> Self {
        LocalNetId(v)
    }
    fn index(self) -> usize {
        self.0
    }
}

pub enum LocalNetMember {
    Port {
        name: Rc<str>,
        bit: u16
    },
    Instance {
        name: Rc<str>,
        port: Rc<str>,
        bit: u16
    },
    // Meant to not join the same net as other instance members, only allowed on builtin
    // components in SIHDL
    InstanceMulti {
        name: Rc<str>,
        port: Rc<str>,
        bit: u16
    },
    // Notes that this is a "one" net, id est, it is always driven high
    One
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GlobalNetMember {
    Port { id: u16, bit: u16 },
    Instance { id: u32, port: u16, bit: u16 },
    One
}

// TODO: Move out this net merging logic somewhere
pub fn merge_nets<T: NetId + Copy, TNetItem: Default>(
    nets: &mut Vec<TNetItem>,
    a: &[Option<T>],
    b: &[Option<T>],
    mut merge: impl FnMut(&mut TNetItem, &mut TNetItem),
    with_remap: impl FnOnce(&[T])
) -> Vec<Option<T>> {
    assert_eq!(a.len(), b.len());
    // Atomic vector merge
    let num_nets = nets.len();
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
            let rx = find(&mut parent, x.index());
            let ry = find(&mut parent, y.index());
            if rx != ry {
                let (low, high) = (rx.min(ry), rx.max(ry));
                parent[high] = low;
            }
        }
    }

    // Then we merge all the nets together with the mapping as found before
    let mut old_nets = std::mem::take(nets);
    for i in 0..num_nets {
        let root = find(&mut parent, i);
        if root != i {
            let mut moved = std::mem::take(&mut old_nets[i]);
            // old_nets[root].append(&mut moved);
            merge(&mut old_nets[root], &mut moved);
        }
    }

    // Then we do our ID remap all at once
    let mut remap = vec![T::create(0); num_nets];
    for (i, net) in old_nets.into_iter().enumerate() {
        if parent[i] == i {
            let new_id = T::create(nets.len());
            nets.push(net);
            remap[i] = new_id;
        }
    }
    for i in 0..num_nets {
        let root = find(&mut parent, i);
        remap[i] = remap[root];
    }

    with_remap(&remap);

    a.into_iter()
        .zip(b)
        .map(|(na, nb)| na.or(*nb).map(|id| remap[id.index()]))
        .collect()
}
