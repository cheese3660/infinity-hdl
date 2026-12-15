use blotter_lib::components::VanillaStore;
use ihdl_structural::{builtin::circuitry::CircuitryBuiltins, project::Project};

const MODULE: &str = r#"module Full.Module.Name;
import MHG.AndGate as AndGate;

port in InSignals: bit[5:0]; // Bit is the only data type in structural IHDL, with inout/in/out being mostly decorative
port out OutSignals: bit[2:0];

signal a_in: bit[1:0]; // Maybe allow inline := declaration here
signal b_in := InSignals[4] .. InSignals[1];

// We do need very basic signal routing as well
a_in := InSignals[5] .. InSignals[2]; // .. is a concat operator (maybe change?)
// Generics still exist here because builtin components as well can have generics, but structural modules don't have
// Generics on their own unless they are marked as builtin -- an extension can add it's own builtins eventually
A: AndGate<InputCount := 2>(
    In := a_in,
    // := for output mapping too because it is saying "alias these signals"
    Out := OutSignals[2]
);

B: AndGate<InputCount := 2>(
    In := b_in,
    Out := OutSignals[1]
);

C: AndGate<InputCount := 2>(
    In := InSignals[3] .. InSignals[0], // Signal operators
    Out := OutSignals[0]
);"#;
fn main() {
    let mut project: Project<VanillaStore> = Project::new();
    project.add_builtins::<CircuitryBuiltins>();
    project.ingest_builtin("Name.sihdl", MODULE).unwrap();
}
