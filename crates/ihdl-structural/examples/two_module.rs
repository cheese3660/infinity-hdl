use blotter_lib::components::VanillaStore;
use ihdl_common::pretty::PrettyPrint;
use ihdl_structural::{builtin::circuitry::CircuitryBuiltins, project::Project};
use pretty::Arena;

const MAIN_MODULE: &str = r#"
module Adder8;
import FullAdder as Adder;

port in A: bit[7:0];
port in B: bit[7:0];
port in Ci: bit;
port out Co: bit;
port out S: bit[7:0];

signal Carry: bit[8:0];

Carry[0] := Ci;
Carry[8] := Co;

Adder0: Adder(
    A := A[0],
    B := B[0],
    Ci := Carry[0],

    S := S[0],
    Co := Carry[1]
);

Adder1: Adder(
    A := A[1],
    B := B[1],
    Ci := Carry[1],

    S := S[1],
    Co := Carry[2]
);

Adder2: Adder(
    A := A[2],
    B := B[2],
    Ci := Carry[2],

    S := S[2],
    Co := Carry[3]
);

Adder3: Adder(
    A := A[3],
    B := B[3],
    Ci := Carry[3],

    S := S[3],
    Co := Carry[4]
);

Adder4: Adder(
    A := A[4],
    B := B[4],
    Ci := Carry[4],

    S := S[4],
    Co := Carry[5]
);

Adder5: Adder(
    A := A[5],
    B := B[5],
    Ci := Carry[5],

    S := S[5],
    Co := Carry[6]
);

Adder6: Adder(
    A := A[6],
    B := B[6],
    Ci := Carry[6],

    S := S[6],
    Co := Carry[7]
);

Adder7: Adder(
    A := A[7],
    B := B[7],
    Ci := Carry[7],

    S := S[7],
    Co := Carry[8]
);

"#;

const SUB_MODULE: &str = r#"
module FullAdder;
// Description of a logic world instant carry adder

import MHG.AndGate as AndGate;
import MHG.XorGate as XorGate;
import MHG.Relay as Relay;
import MHG.FastBuffer as FastBuffer;

port in A: bit;
port in B: bit;
port in Ci: bit;

port out S: bit;
port out Co: bit;

signal PSum: bit;
signal PassedCarry: bit;

PartialSumXor: XorGate(
    A := A,
    B := B,
    Out := PSum
);

PartialCarryAnd: AndGate<InputCount := 2>(
    In := A .. B,
    Out := Co
);

CarryPasser: Relay(
    A := Ci,
    B := PassedCarry,
    Gate := PSum
);

CarryBuffer: FastBuffer(
    In := PassedCarry,
    // Tying 2 things to Co is the same thing as aliasing Co
    Out := Co
);

SumXor: XorGate(
    A := Ci,
    B := PSum,
    Out := S
);
"#;

static SAVE_PATH: &'static str = "C:\\Program Files (x86)\\Steam\\steamapps\\common\\Logic \
                                  World\\saves\\Test World\\data.logicworld";

fn main() {
    let mut project: Project<VanillaStore> = Project::new();
    project.add_builtins::<CircuitryBuiltins>();
    project.ingest_builtin("Adder8.sihdl", MAIN_MODULE).unwrap();
    let full = project
        .ingest_builtin("FullAdder.sihdl", SUB_MODULE)
        .unwrap();

    let arena = Arena::new();
    let doc = full.to_doc(&arena);
    let mut out = String::new();
    doc.1.render_fmt(80, &mut out).unwrap();
    println!("{}", out);

    // project.dump_all()

    // project.logically_lower_module(Rc::from("Adder8")).unwrap();
    //
    // // project.dump_lowered_modules()
    // let result = project
    //     .elaborate_module(Rc::from("Adder8"), WorldType::World)
    //     .unwrap();
    // let built = result.build::<Vec<u8>>();
    // fs::write(SAVE_PATH, built).unwrap()
}
