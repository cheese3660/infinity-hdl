use crate::{generation::Generator, module::GeneratedModule, project::Project};
use ihdl_common::{
    BitString,
    add,
    ast::{Expression, ModDecData}
};

#[derive(Debug, Default, Clone, Copy)]
pub struct RegisterGenerator;

// This is what's synthesized for `reg` statements, arrays get broken out into individual registers
impl Generator for RegisterGenerator {
    type Args = (u16, BitString, bool);
    fn generate(
        &mut self,
        (size, og_data, gated): Self::Args,
        project: &mut Project
    ) -> GeneratedModule {
        let name = project.intern(&format!(
            "__Generated.General.Register{}{size}_{}",
            if gated { "Gated" } else { "Ungated" },
            og_data.hex_str()
        ));
        let mut module = ModDecData::new(name);

        add!((module, project):
            import("MHG.DLatch" as DLatch);
            port(in In : size);
            #[multinet]
            port(out Out : size);
            port(in Clock : 1);
            if (gated) {
                import("MHG.Relay" as Relay);
                port(in WE : 1);
                signal(GatedClock : 1);
                entity(
                    ("ClockGater"): Relay(
                        A = Clock,
                        Gate = WE,
                        B = GatedClock
                    )
                )
            }
            let write_clk = intern(if gated {"GatedClock"} else {"Clock"});
            repeat i (size) times {
                let value = og_data.at(i as usize).map(|x| if x { 1 } else { 0 }).unwrap_or(0);
                entity(
                    ("D{i}"): DLatch<Value = (value)>(
                        In = In[i],
                        Out = Out[i],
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
pub struct FastBufferGenerator;
impl Generator for FastBufferGenerator {
    type Args = u16;

    fn generate(&mut self, width: Self::Args, project: &mut Project) -> GeneratedModule {
        let name = project.intern(&format!("__Generated.General.FastBuffer{width}",));

        let mut module = ModDecData::new(name);

        add!((module, project):
            import("MHG.FastBuffer" as FastBuffer);
            port(in In : width);
            port(out Out : width);
            repeat i (width) times {
                entity(
                    ("B{i}"): FastBuffer(
                        In = In[i],
                        Out = Out[i]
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
pub struct BufferGenerator;
impl Generator for BufferGenerator {
    type Args = u16;

    fn generate(&mut self, width: Self::Args, project: &mut Project) -> GeneratedModule {
        let name = project.intern(&format!("__Generated.General.Buffer{width}",));

        let mut module = ModDecData::new(name);

        add!((module, project):
            import("MHG.Buffer" as Buffer);
            port(in In : width);
            #[multinet]
            port(out Out : width);
            repeat i (width) times {
                entity(
                    ("B{i}"): Buffer(
                        In = In[i],
                        Out = Out[i]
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
    type Args = u16;

    fn generate(&mut self, (width): Self::Args, project: &mut Project) -> GeneratedModule {
        // We aren't generating "buffered" anymore, for buffering we already have the buffer
        // component!
        let name = project.intern(&format!("__Generated.General.Relay{width}",));
        let mut module = ModDecData::new(name);

        add!((module, project):
            import("MHG.Relay" as Relay);
            port(inout A : width);
            port(inout B : width);
            port(in Gate : 1);
            repeat i (width) times {
                entity(("R{i}"): Relay(
                    A = A[i],
                    Gate = Gate,
                    B = B[i]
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
    type Args = (u16);
    fn generate(&mut self, width: Self::Args, project: &mut Project) -> GeneratedModule {
        let name = project.intern(&format!("__Generated.General.Plexer{width}",));
        let mut module = ModDecData::new(name);

        add!((module, project):
            import("MHG.Relay" as Relay);
            import("MHG.Buffer" as Buffer);
            import("MHG.Inverter" as Inverter);
            port(inout False : width);
            port(inout True : width);
            port(inout B : width);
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
            repeat i (width) times {
                entity(("R{i}F"): Relay(
                    A = False[i],
                    Gate = SelectFalse,
                    B = B[i]
                ));
                entity(("R{i}T"): Relay(
                    A = True[i],
                    Gate = SelectTrue,
                    B = B[i]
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
pub struct AndGenerator;

impl Generator for AndGenerator {
    type Args = (u16, u16);

    fn generate(
        &mut self,
        (width, input_count): Self::Args,
        project: &mut Project
    ) -> GeneratedModule {
        let name = project.intern(&format!("__Generated.General.And{width}x{input_count}",));
        let mut module = ModDecData::new(name);
        add!((module, project):
            import("MHG.AndGate" as AndGate);
            repeat i (input_count) times {
                port(in("{}", char::from_u32('A' as u32 + i as u32).unwrap()) : width);
            }
            #[multinet]
            port(out Out : width);
            repeat i (width) times {
                entity(
                    ("And{i}"): AndGate<InputCount = (input_count)>(
                        In = (
                            (0..input_count)
                                .map(|j| Expression::index(project.intern(&format!("{}", char::from_u32('A' as u32 + j as u32).unwrap())), i))
                                .reduce(Expression::concat)
                                .unwrap()
                        ),
                        Out = Out[i]
                    )
                )
            }
        );

        GeneratedModule {
            generated_definition: Box::new(module.into())
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct OrGenerator;
impl Generator for OrGenerator {
    type Args = u16;

    // TODO: Evaluate whether or not we should be doing zero tick ors by default, but that sounds
    // instead like it should be done via buffers in generation
    fn generate(&mut self, width: Self::Args, project: &mut Project) -> GeneratedModule {
        let name = project.intern(&format!("__Generated.General.Or{width}"));
        let mut module = ModDecData::new(name);

        add!((module, project):
            import("MHG.Buffer" as Buffer);
            port(in A : width);
            port(in B : width);
            #[multinet]
            port(out Out : width);
            repeat i (width) times {
                entity(("A{i}"): Buffer(In = A[i], Out = Out[i]));
                entity(("B{i}"): Buffer(In = B[i], Out = Out[i]));
            }
        );

        GeneratedModule {
            generated_definition: Box::new(module.into())
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct XorGenerator;
impl Generator for XorGenerator {
    type Args = u16;
    fn generate(&mut self, width: Self::Args, project: &mut Project) -> GeneratedModule {
        let name = project.intern(&format!("__Generated.General.Xor{width}"));
        let mut module = ModDecData::new(name);
        add!((module, project):
            import("MHG.XorGate" as XorGate);
            port(in A : width);
            port(in B : width);
            #[multinet]
            port(out Out : width);
            repeat i (width) times {
                entity(("X{i}"): XorGate(A = A[i], B = B[i], Out = Out[i]));
            }
        );

        GeneratedModule {
            generated_definition: Box::new(module.into())
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct NotGenerator;
impl Generator for NotGenerator {
    type Args = u16;
    fn generate(&mut self, width: Self::Args, project: &mut Project) -> GeneratedModule {
        let name = project.intern(&format!("__Generated.General.Not{width}"));
        let mut module = ModDecData::new(name);
        add!((module, project):
            import("MHG.Inverter" as Inverter);
            port(in In : width);
            #[multinet]
            port(out Out : width);
            repeat i (width) times {
                entity(("I{i}"): Inverter(In = In[i], Out = Out[i]))
            }
        );

        GeneratedModule {
            generated_definition: Box::new(module.into())
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct EquateGenerator;
impl Generator for EquateGenerator {
    type Args = u16;
    fn generate(&mut self, width: Self::Args, project: &mut Project) -> GeneratedModule {
        let name = project.intern(&format!("__Generated.General.Equate{width}"));
        let mut module = ModDecData::new(name);
        add!((module, project):
            import("MHG.Inverter" as Inverter);
            import("MHG.XorGate" as XorGate);
            port(in A : width);
            port(in B : width);
            #[multinet]
            port(out Out : 1);
            signal(Difference : 1);
            repeat i (width) times {
                entity(("X{i}"): XorGate(A = A[i], B = B[i], Out = Difference));
            }
            entity(("Inv"): Inverter(In = Difference, Out = Out));
        );

        GeneratedModule {
            generated_definition: Box::new(module.into())
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct NotEquateGenerator;

impl Generator for NotEquateGenerator {
    type Args = u16;

    fn generate(&mut self, width: Self::Args, project: &mut Project) -> GeneratedModule {
        let name = project.intern(&format!("__Generated.General.NotEquate{width}"));
        let mut module = ModDecData::new(name);
        add!((module, project):
            import("MHG.XorGate" as XorGate);
            port(in A : width);
            port(in B : width);
            #[multinet]
            port(out Out : 1);
            repeat i (width) times {
                entity(("X{i}"): XorGate(A = A[i], B = B[i], Out = Out));
            }
        );

        GeneratedModule {
            generated_definition: Box::new(module.into())
        }
    }
}
