use infinity_hdl::project::Project;

const SOURCE: &'static str = "module Mux4;

port in Sel : bit[1:0];
port in D0  : bit[3:0];
port in D1  : bit[3:0];
port in D2  : bit[3:0];
port in D3  : bit[3:0];
port out Out : bit[3:0];

MATCH: process() {
    var result = D3;

    match Sel {
        b'00'   => { result = D0; }
        b'x1'   => { result = D1; }
        // b'10'   => { result = D2; }
        // default => { result = D3; }
    }

    Out := result;
}";

fn main() {
    let mut project = Project::new();
    let res = project.ingest_builtin("Mux4.ihdl", SOURCE).unwrap();
    project.constant_fold_all();
    project.constant_fold_all();
    project.array_explode_all();
    project.vector_normalize_all();
    project.synthesize_all();
    let export = project.export_all().unwrap();
    export.dump_all();
}
