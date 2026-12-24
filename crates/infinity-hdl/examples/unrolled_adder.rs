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

signal early_carries: bit[7:0];
signal partials: bit[7:0];
signal c: bit[7:0];
signal s: bit[7:0];

early_carries := A and B;
partials := A xor B;

s[0] := partials[0] xor Ci;
c[0] := (buffer (Ci if partials[0])) || early_carries[0];

s[1] := partials[1] xor c[0];
c[1] := (buffer (c[0] if partials[1])) || early_carries[1];

s[2] := partials[2] xor c[1];
c[2] := (buffer (c[1] if partials[2])) || early_carries[2];

s[3] := partials[3] xor c[2];
c[3] := (buffer (c[2] if partials[3])) || early_carries[3];

s[4] := partials[4] xor c[3];
c[4] := (buffer (c[3] if partials[4])) || early_carries[4];

s[5] := partials[5] xor c[4];
c[5] := (buffer (c[4] if partials[5])) || early_carries[5];

s[6] := partials[6] xor c[5];
c[6] := (buffer (c[5] if partials[6])) || early_carries[6];

s[7] := partials[7] xor c[6];
c[7] := (buffer (c[6] if partials[7])) || early_carries[7];

S := s;
Co := c[7];"#;
fn main() {
    let mut project = Project::new();
    let res = project.ingest_builtin("Adder.ihdl", SOURCE).unwrap();
    project.constant_fold_all();
    project.array_explode_all();
    project.vector_normalize_all();
    project.synthesize_all();
    let export = project.export_all().unwrap();
    export.dump_all();
    // export
    //     .write_dir("C:\\Users\\arall\\Documents\\sihdl-overture\\src\\RandomTesting")
    //     .unwrap();

    // let rendered = res.borrow().render();
    // println!("{}", rendered);
}
