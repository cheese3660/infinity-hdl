use crate::{
    generation::{Generator, of_width},
    module::GeneratedModule,
};
use ihdl_common::{
    add,
    ast::{Expression, ModDecData},
    parser::Interner
};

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
    type Args = u16;

    fn generate(&mut self, (width): Self::Args, interner: &mut Interner) -> GeneratedModule {
        // We aren't generating "buffered" anymore, for buffering we already have the buffer
        // component!
        let name = interner.intern(&format!("__Generated.General.Relay{width}",));
        let mut module = ModDecData::new(name);

        add!((module, interner):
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
    fn generate(&mut self, width: Self::Args, interner: &mut Interner) -> GeneratedModule {
        let name = interner.intern(&format!("__Generated.General.Plexer{width}",));
        let mut module = ModDecData::new(name);

        add!((module, interner):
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
pub struct And;

impl Generator for And {
    type Args = (u16, u16);

    fn generate(
        &mut self,
        (width, input_count): Self::Args,
        interner: &mut Interner
    ) -> GeneratedModule {
        let name = interner.intern(&format!("__Generated.General.And{width}x{input_count}",));
        let mut module = ModDecData::new(name);
        add!((module, interner):
            import("MHG.AndGate" as AndGate);
            repeat i (input_count) times {
                port(in("In{i}") : width);
            }
            port(out Out : width);
            repeat i (width) times {
                entity(
                    ("And{i}"): AndGate<InputCount = (input_count)>(
                        In = (
                            (0..input_count)
                                .map(|j| Expression::index(interner.intern(&format!("In{j}")), i))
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

// Computed and is going to be a no go for an optimization for now -- because a lot of it could
// actually be optimized away by tracking the values through to the end
// #[derive(Debug, Clone, Copy, Default)]
// pub struct ComputedAnd {
// count: usize
// }
//
// impl Generator for ComputedAnd {
// type Args = (u16, BitString, bool);
//
// The computed and specifically has a "buffered" command because it is only hear that the
// amount of parts would be known
// fn generate(
// &mut self,
// (width, value, buffered): Self::Args,
// interner: &mut Interner
// ) -> GeneratedModule {
// let name = interner.intern(&format!("__Generated.General.ComputedAnd{}", self.count));
// self.count += 1;
// let mut module = ModDecData::new(name);
//
// add!((module, interner):
// if (buffered) {
// import("MHG.FastBuffer" as FastBuffer);
// }
// port(in In : width);
// port(out Out : width);
// repeat i (width) times {
// For the purposes of this, we are treating 'don't cares' as 0s
// if (let Some(v) = value.at(i as usize)) {
// if (buffered) {
// route(Out[i] = In[i])
// } else {
// entity(
// ("B{i}"): FastBuffer(
// In = In[i],
// Out = Out[i],
// )
// )
// }
// }
// }
// );
//
// GeneratedModule {
// generated_definition: Box::new(module.into())
// }
// }
// }

#[derive(Debug, Clone, Copy, Default)]
pub struct Or;
impl Generator for Or {
    type Args = u16;

    // TODO: Evaluate whether or not we should be doing zero tick ors by default, but that sounds
    // instead like it should be done via buffers in generation
    fn generate(&mut self, width: Self::Args, interner: &mut Interner) -> GeneratedModule {
        let name = interner.intern(&format!("__Generated.General.Or{width}"));
        let mut module = ModDecData::new(name);

        add!((module, interner):
            import("MHG.Buffer" as Buffer);
            port(in A : width);
            port(in B : width);
            port(out Out : width);
            repeat i (width) times {
                entity(("A{i}"): Buffer(In = A[i], Out = Out));
                entity(("B{i}"): Buffer(In = B[i], Out = Out));
            }
        );

        GeneratedModule {
            generated_definition: Box::new(module.into())
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Xor;
impl Generator for Xor {
    type Args = u16;
    fn generate(&mut self, width: Self::Args, interner: &mut Interner) -> GeneratedModule {
        let name = interner.intern(&format!("__Generated.General.Xor{width}"));
        let mut module = ModDecData::new(name);
        add!((module, interner):
            import("MHG.XorGate" as XorGate);
            port(in A : width);
            port(in B : width);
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
pub struct Not;
impl Generator for Not {
    type Args = u16;
    fn generate(&mut self, width: Self::Args, interner: &mut Interner) -> GeneratedModule {
        let name = interner.intern(&format!("__Generated.General.Not{width}"));
        let mut module = ModDecData::new(name);
        add!((module, interner):
            import("MHG.Inverter" as Inverter);
            port(in In : width);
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
pub struct Equate;
impl Generator for Equate {
    type Args = u16;
    fn generate(&mut self, width: Self::Args, interner: &mut Interner) -> GeneratedModule {
        let name = interner.intern(&format!("__Generated.General.Equate{width}"));
        let mut module = ModDecData::new(name);
        add!((module, interner):
            import("MHG.Inverter" as Inverter);
            import("MHG.XorGate" as XorGate);
            port(in A : width);
            port(in B : width);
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
pub struct NotEquate;

impl Generator for NotEquate {
    type Args = u16;

    fn generate(&mut self, width: Self::Args, interner: &mut Interner) -> GeneratedModule {
        let name = interner.intern(&format!("__Generated.General.Equate{width}"));
        let mut module = ModDecData::new(name);
        add!((module, interner):
            import("MHG.XorGate" as XorGate);
            port(in A : width);
            port(in B : width);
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
