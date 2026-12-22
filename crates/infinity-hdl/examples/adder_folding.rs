use ihdl_common::{pretty::PrettyPrint, ptree::ToPTree};
use infinity_hdl::project::Project;

const SOURCE: &'static str = r#"module Adder;
// Assume we have the following ports
// in A: bit[7:0], in B: bit[7:0], in Ci: bit, out S: bit[7:0], out Co: bit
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

    S := sums;
    Co := c;

}"#;
fn main() {
    let mut project = Project::new();
    let res = project.ingest_builtin("Adder.ihdl", SOURCE).unwrap();
    project.constant_fold_all();
    let rendered = res.borrow().render();
    println!("{}", rendered);
    println!("{}", res.borrow().to_ptree("Adder").text);
}
