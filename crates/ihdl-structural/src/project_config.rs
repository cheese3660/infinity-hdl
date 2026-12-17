use std::collections::HashSet;

#[derive(Default)]
pub struct ProjectConfig {
    pub extra_flags: HashSet<String>, // Now we have some predefined flags as well
    pub and_anarchy: bool,
    pub no_size_sort: bool,
    pub compact_circuits: bool,
    pub single_tile_components: bool,
    pub black_box: bool
}

impl ProjectConfig {
    pub fn enable(&mut self, str: impl Into<String>) {
        let s = str.into();
        match s.as_ref() {
            "and-anarchy" => self.and_anarchy = true,
            "no-size-sort" => self.no_size_sort = true,
            "compact-circuits" => self.compact_circuits = true,
            "single-tile-components" => self.single_tile_components = true,
            "black-box" => self.black_box = true,
            _ => {
                self.extra_flags.insert(s);
            }
        }
    }

    pub fn set(&mut self, flag: &str) -> bool {
        // self.flags.contains(flag)
        match flag {
            "and-anarchy" => self.and_anarchy,
            "no-size-sort" => self.no_size_sort,
            "compact-circuits" => self.compact_circuits,
            "single-tile-components" => self.single_tile_components,
            "black-box" => self.black_box,
            _ => self.extra_flags.contains(flag)
        }
    }
}
