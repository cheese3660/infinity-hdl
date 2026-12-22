use ihdl_common::pretty::PrettyPrint;
use infinity_hdl::project::Project;

const SOURCE: &'static str = r#"
module VectorNorm;

signal A: bit[0:3];
signal B: bit[4:1];

B := A[3:0];
"#;
fn main() {
    let mut project = Project::new();
    let res = project.ingest_builtin("VectorNorm.ihdl", SOURCE).unwrap();
    project.constant_fold_all();
    project.array_explode_all();
    project.vector_normalize_all();
    let rendered = res.borrow().render();
    println!("{}", rendered);
}
