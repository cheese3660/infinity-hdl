use blotter_lib::components::VanillaStore;
use ihdl_structural::project::Project;

fn main() {
    let mut project: Project<VanillaStore> = Project::new();
    project
        .ingest_builtin("builtin.sihdl", "module Builtin;\n")
        .unwrap();
}
