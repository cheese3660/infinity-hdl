use bumpalo::Bump;
use std::{
    fmt::{Display, Formatter},
    ops::Index
};

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub struct StringId(u32);
impl Display for StringId {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "S-{}", self.0)
    }
}

// Let's do this like an IP tree

#[derive(Debug)]
struct StringTableLeaf<'alloc> {
    values: [Option<&'alloc str>; 256]
}

impl<'alloc> StringTableLeaf<'alloc> {
    pub fn new(bump: &'alloc Bump) -> &'alloc mut Self {
        bump.alloc_with(|| Self {
            values: [const { None }; 256]
        })
    }
}

impl Default for StringTableLeaf<'_> {
    fn default() -> Self {
        StringTableLeaf {
            values: [None; 256]
        }
    }
}

#[derive(Debug)]
struct StringTableIntermediateOne<'alloc> {
    values: [Option<&'alloc mut StringTableLeaf<'alloc>>; 256]
}

impl Default for StringTableIntermediateOne<'_> {
    fn default() -> Self {
        StringTableIntermediateOne {
            values: [const { None }; 256]
        }
    }
}

impl<'alloc> StringTableIntermediateOne<'alloc> {
    pub fn new(bump: &'alloc Bump) -> &'alloc mut Self {
        bump.alloc_with(|| Self {
            values: [const { None }; 256]
        })
    }
}

#[derive(Debug)]
struct StringTableIntermediateTwo<'alloc> {
    values: [Option<&'alloc mut StringTableIntermediateOne<'alloc>>; 256]
}

impl<'alloc> StringTableIntermediateTwo<'alloc> {
    pub fn new(bump: &'alloc Bump) -> &'alloc mut Self {
        bump.alloc_with(|| Self {
            values: [const { None }; 256]
        })
    }
}

pub struct StringTable<'alloc> {
    bump: &'alloc Bump,
    values: [Option<&'alloc mut StringTableIntermediateTwo<'alloc>>; 256]
}

impl<'alloc> StringTable<'alloc> {
    pub fn new(bump: &'alloc Bump) -> &'alloc mut Self {
        bump.alloc_with(|| Self {
            bump,
            values: [const { None }; 256]
        })
    }

    pub fn intern(&mut self, value: impl AsRef<str>) -> StringId {
        let r = value.as_ref();

        for l3_index in 0..256u32 {
            let l3 = self.values[l3_index as usize]
                .get_or_insert_with(|| StringTableIntermediateTwo::new(self.bump));

            for l2_index in 0..256u32 {
                let l2 = l3.values[l2_index as usize]
                    .get_or_insert_with(|| StringTableIntermediateOne::new(self.bump));

                for l1_index in 0..256u32 {
                    let l1 = l2.values[l1_index as usize]
                        .get_or_insert_with(|| StringTableLeaf::new(self.bump));
                    for l0_index in 0..256u32 {
                        let true_index =
                            l0_index | (l1_index << 8) | (l2_index << 16) | (l3_index << 24);
                        let l0 = &mut l1.values[l0_index as usize];
                        match l0 {
                            Some(x) => {
                                if r == *x {
                                    return StringId(true_index);
                                }
                            }
                            None => {
                                let interned = self.bump.alloc_str(r);
                                *l0 = Some(interned);
                                return StringId(true_index);
                            }
                        }
                    }
                }
            }
        }
        panic!("Out of strings!");
    }

    pub fn get(&self, id: StringId) -> &'alloc str {
        let [l0_index, l1_index, l2_index, l3_index] = id.0.to_le_bytes();

        self.values[l3_index as usize]
            .as_deref()
            .and_then(|l3| l3.values[l2_index as usize].as_deref())
            .and_then(|l2| l2.values[l1_index as usize].as_deref())
            .and_then(|l1| l1.values[l0_index as usize])
            .unwrap_or_else(|| panic!("{id} does not refer to a valid string"))
    }
}

impl<'alloc> Index<StringId> for StringTable<'alloc> {
    type Output = str;

    fn index(&self, index: StringId) -> &Self::Output {
        self.get(index)
    }
}

// const TABLE_BITS: u32 = 8;

// const TABLE_LEN: u32 = 1 << TABLE_BITS;

//

// struct StringTableChunk<'alloc> {
//     values: [Option<&'alloc str>; TABLE_LEN as usize],
//     next: Option<&'alloc mut StringTableChunk<'alloc>>
// }
//
// impl<'alloc> StringTableChunk<'alloc> {
//     fn new(allocator: &'alloc Bump) -> &'alloc StringTableChunk<'alloc> {
//         allocator.alloc(StringTableChunk {
//             values: [None; TABLE_LEN as usize],
//             next: None
//         })
//     }
// }
//
// pub struct Table<'alloc, T: Default + PartialEq> {
//     next_location: u32,
//     allocator: &'alloc Bump,
//     root: Option<&'alloc mut TableChunk<'alloc, T>>
// }
//
// impl<'alloc, T: PartialEq> Table<'alloc, T> {
//     pub fn new() -> Table<'alloc, T> {
//         Table {}
//     }
// }
