use crate::{
    add,
    entity,
    generation::{Generator, of_width},
    module::GeneratedModule,
};
use ihdl_common::{ast::ModDecData, parser::Interner};

#[derive(Debug, Default, Clone, Copy)]
pub struct RegisterGenerator;

// This is what's synthesized for `reg` statements, arrays get broken out into individual registers
impl Generator for RegisterGenerator {
    type Args = (u16, u128, bool);
    fn generate(
        &mut self,
        (size, og_data, gated): Self::Args,
        interner: &mut Interner
    ) -> GeneratedModule {
        let name = interner.intern(&format!(
            "__Generated.General.Register{}{size}_{og_data}",
            if gated { "Gated" } else { "Ungated" }
        ));
        let mut module = ModDecData::new(name);

        add!((module, interner):
            import("MHG.DLatch" as DLatch);
            port(in DIn : size);
            port(out DOut : size);
            port(in Clock : 1);
            if (gated) {
                import("MHG.Relay" as Relay);
                port(in WE : 1);
                signal(GatedClock : 1);
                entity(
                    ("ClockGater"): Relay(
                        A = Clock,
                        Gate = WE,
                        Out = GatedClock
                    )
                )
            }
            let write_clk = intern(if gated {"GatedClock"} else {"Clock"});
            repeat i (size) times {
                let value = (og_data >> i) & 1;
                entity(
                    ("D{i}"): DLatch<Value = (value)>(
                        In = DIn[i],
                        Out = DOut[i],
                        Write = (&write_clk)
                    )
                );
            }
        );

        GeneratedModule {
            generated_definition: Box::new(module.into())
        }
    }
}

#[derive(Debug, Default, Clone, Copy)]
pub struct BufferGenerator;
impl Generator for BufferGenerator {
    type Args = u16;

    fn generate(&mut self, width: Self::Args, interner: &mut Interner) -> GeneratedModule {
        let name = interner.intern(&format!("__Generated.General.Buffer{width}",));

        let mut module = ModDecData::new(name);

        add!((module, interner):
            import("MHG.FastBuffer" as FastBuffer);
            port(in In : width);
            port(out Out : width);
            repeat i (width) times {
                entity(
                    ("B{i}"): FastBuffer(
                        In = In,
                        Out = Out
                    )
                )
            }
        );

        GeneratedModule {
            generated_definition: Box::new(module.into())
        }
    }
}

#[derive(Debug, Default, Clone, Copy)]
pub struct RelayGenerator;

impl Generator for RelayGenerator {
    type Args = (u16, bool);

    fn generate(
        &mut self,
        (width, buffered): Self::Args,
        interner: &mut Interner
    ) -> GeneratedModule {
        let name = interner.intern(&format!(
            "__Generated.General.{}Relay{width}",
            if buffered { "Buffered" } else { "Unbuffered" }
        ));
        let mut module = ModDecData::new(name);

        add!((module, interner):
            import("MHG.Relay" as Relay);
            if (buffered) {
                port(in A : width);
                port(out B : width);
            } else {
                port(inout A : width);
                port(inout B : width);
            }
            port(in Gate : 1);
            if (buffered) {
                signal(BPrime : width);
                import("MHG.FastBuffer" as FastBuffer);
                repeat i (width) times {
                    entity(
                        ("B{i}"): FastBuffer(
                            In = BPrime[i],
                            Out = B[i]
                        )
                    )
                }
            }
            let out_signal = intern(if buffered { "BPrime" } else { "B" });
            repeat i (width) times {
                entity(("R{i}"): Relay(
                    A = A[i],
                    Gate = Gate,
                    B = (&out_signal)[i]
                ))
            }
        );

        GeneratedModule {
            generated_definition: Box::new(module.into())
        }
    }
}

// What all do we need from here
// Plexer <- For the full implementation of "x if y else z"
// AND, XOR, OR, NOT
// Computed AND, Computed Xor, Computed OR,
// EQUALS, NOT_EQUAL
// Computed EQUALS, Computed NOT_EQUALS

#[derive(Debug, Default, Clone, Copy)]
pub struct PlexerGenerator;

// Basically the same as the relay except it has an off signal as well, and it is designed such
// that both sides take the same amount of time
impl Generator for PlexerGenerator {
    type Args = (u16, bool);
    fn generate(
        &mut self,
        (width, buffered): Self::Args,
        interner: &mut Interner
    ) -> GeneratedModule {
        let name = interner.intern(&format!(
            "__Generated.General.{}Plexer{width}",
            if buffered { "Buffered" } else { "Unbuffered" }
        ));
        let mut module = ModDecData::new(name);

        add!((module, interner):
            import("MHG.Relay" as Relay);
            import("MHG.Buffer" as Buffer);
            import("MHG.Inverter" as Inverter);
            if (buffered) {
                port(in False : width);
                port(in True : width);
                port(out B : width);
            } else {
                port(inout False : width);
                port(inout True : width);
                port(inout B : width);
            }
            port(in Select : 1);
            signal(SelectFalse : 1);
            signal(SelectTrue : 1);
            entity(
                ("FalseInverter"): Inverter(
                    In = Select,
                    Out = SelectFalse
                )
            );
            entity(
                ("TrueBuffer"): Buffer(
                    In = Select,
                    Out = SelectTrue
                )
            );
            if (buffered) {
                signal(BPrime : width);
                import("MHG.FastBuffer" as FastBuffer);
                repeat i (width) times {
                    entity(
                        ("B{i}"): FastBuffer(
                            In = BPrime[i],
                            Out = B[i]
                        )
                    )
                }
            }
            let out_signal = intern(if buffered { "BPrime" } else { "B" });
            repeat i (width) times {
                entity(("R{i}F"): Relay(
                    A = False[i],
                    Gate = SelectFalse,
                    B = (&out_signal)[i]
                ));
                entity(("R{i}T"): Relay(
                    A = True[i],
                    Gate = SelectTrue,
                    B = (&out_signal)[i]
                ));

            }
        );

        GeneratedModule {
            generated_definition: Box::new(module.into())
        }
    }
}

// So now we need And and ComputedAnd -- the purpose of computed and is mostly to only let certain
// signals through
#[derive(Debug, Clone, Copy, Default)]
pub struct And;
