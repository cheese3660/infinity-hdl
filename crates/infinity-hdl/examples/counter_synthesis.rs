use infinity_hdl::project::Project;

const SOURCE: &'static str = r#"
module Counter;
port in Clock : bit;
port in Reset : bit;
port in Load : bit;
port in In : bit[7:0];
port out Out : bit[7:0];

Counter: process(Clock) {
    reg Count: bit[7:0];
    if (Reset) {
        Count <- b'0000_0000';
    } else if (Load) {
        Count <- In;
    } else {
        Count <- not Count;
    }
    Out := Count;
}"#;

fn main() {
    let mut project = Project::new();
    let res = project.ingest_builtin("Counter.ihdl", SOURCE).unwrap();
    project.constant_fold_all();
    project.array_explode_all();
    project.vector_normalize_all();
    project.synthesize_all();
    let export = project.export_all().unwrap();
    export.dump_all();
}
