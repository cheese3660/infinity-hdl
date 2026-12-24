use infinity_hdl::project::Project;

const SOURCE: &'static str = r#"module Adder;
#[left(0)]
port in A: bit[7:0];
#[left(-1)]
port in B: bit[7:0];
#[top(0)]
port in Ci: bit;
#[right(0)]
port out S: bit[7:0];
#[bottom(0)]
port out Co: bit;
Add: process()
{
// Do the very simple first parts of a sum
var early_carries = A and B;
var partials = A xor B;

    var c = Ci;
    var s: bit[7:0];
    for i in 0:7 { // We can reuse range syntax here, saying 0:7 as 0 to 7 (inclusive)
        s[i] = partials[i] xor c;
        c = (buffer (c if partials[i])) || early_carries[i];
        // Do we ever want to allow early breaking?
    }

    S := s;
    Co := c;
}"#;
fn main() {
    let mut project = Project::new();
    let res = project.ingest_builtin("Adder.ihdl", SOURCE).unwrap();
    project.constant_fold_all();
    project.constant_fold_all();
    project.array_explode_all();
    project.vector_normalize_all();
    project.synthesize_all();
    let export = project.export_all().unwrap();
    export.dump_all();
}
