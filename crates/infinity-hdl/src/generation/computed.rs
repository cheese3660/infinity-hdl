// These are specifically computed gates such that they are less component heavy (and more accurate)
// than wiring component constants directly to the gates

use crate::{generation::Generator, module::GeneratedModule, project::Project};
use ihdl_common::{
    BitString,
    add,
    ast::{EntityStatementData, ModDecData},
    connection,
    entity
};

// We are bringing back the "Computed And" optimization because especially with multinet
// it still may be helpful to have
#[derive(Debug, Clone, Copy, Default)]
pub struct ComputedAndGenerator {
    pub next: usize
}

impl Generator for ComputedAndGenerator {
    type Args = (u16, BitString);

    fn generate(
        &mut self,
        (width, argument): Self::Args,
        project: &mut Project
    ) -> GeneratedModule {
        let name = project.intern(&format!("__Generated.Computed.And{width}_{}", self.next));
        assert_eq!(argument.len() as u16, width);
        self.next += 1;
        let mut module = ModDecData::new(name);
        add!((module, project):
            import ("MHG.Buffer" as Buffer);
            port(in In : width);
            #[multinet]
            port(out Out : width);

            repeat i (width as usize) times {
                if (!argument.dont_care[i] && argument.bits[i]) {
                    entity(("B{i}"): Buffer( In = In[i], Out = Out[i]));
                }
            }
        );

        GeneratedModule {
            generated_definition: Box::new(module.into())
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct ComputedOrGenerator {
    pub next: usize
}
impl Generator for ComputedOrGenerator {
    type Args = (u16, BitString);
    fn generate(
        &mut self,
        (width, argument): Self::Args,
        project: &mut Project
    ) -> GeneratedModule {
        let name = project.intern(&format!("__Generated.Computed.Or{width}_{}", self.next));
        assert_eq!(argument.len() as u16, width);
        self.next += 1;
        let mut module = ModDecData::new(name);
        add!((module, project):
            import("MHG.Buffer" as Buffer);
            port(in In : width);
            #[multinet]
            port(out Out : width);
            repeat i (width as usize) times {
                if (argument.dont_care[i] || !argument.bits[i]) {
                //     entity(("B{i}"): Buffer(In = (BitString::from_binary("1")), Out = Out));
                // } else {
                    entity(("B{i}"): Buffer(In = B[i], Out = Out[i]));
                }
            }
        );
        let mut or_entity =
            entity!(project; ("OneDriver"): Buffer(In = (BitString::from_binary("1"))));
        for i in 0..(width as usize) {
            if !argument.dont_care[i] && argument.bits[i] {
                or_entity.add_connection(connection!(project; Out => Out[i]));
            }
        }
        module.add(or_entity);

        GeneratedModule {
            generated_definition: Box::new(module.into())
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct ComputedXorGenerator {
    pub next: usize
}
impl Generator for ComputedXorGenerator {
    type Args = (u16, BitString);
    fn generate(
        &mut self,
        (width, argument): Self::Args,
        project: &mut Project
    ) -> GeneratedModule {
        let name = project.intern(&format!("__Generated.Computed.Xor{width}_{}", self.next));
        assert_eq!(argument.len() as u16, width);
        self.next += 1;
        let mut module = ModDecData::new(name);
        add!((module, project):
            import("MHG.Buffer" as Buffer);
            import("MHG.Inverter" as Inverter);
            port(in In : width);
            #[multinet]
            port(out Out : width);
            repeat i (width as usize) times {
                // Let's say that a ^ x == 0 always to drop unnecessary components
                if (!argument.dont_care[i]) {
                    if (argument.bits[i]) {
                        entity(("I{i}"): Inverter(In = In[i], Out = Out[i]));
                    } else {
                        entity(("B{i}"): Buffer(In = B[i], Out = Out[i]));
                    }
                }
            }
        );

        GeneratedModule {
            generated_definition: Box::new(module.into())
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct ComputedEquateGenerator {
    pub next: usize
}

impl Generator for ComputedEquateGenerator {
    type Args = (u16, BitString);
    fn generate(
        &mut self,
        (width, argument): Self::Args,
        project: &mut Project
    ) -> GeneratedModule {
        let name = project.intern(&format!("__Generated.Computed.Equate{width}_{}", self.next));
        assert_eq!(argument.len() as u16, width);
        self.next += 1;
        let mut module = ModDecData::new(name);
        add!((module, project):
            import("MHG.Inverter" as Inverter);
            import("MHG.Buffer" as Buffer);
            port(in In : width);
            #[multinet]
            port(out Out : 1);
            signal(Difference : 1);
            repeat i (width as usize) times {
                if (!argument.dont_care[i]) {
                    if (argument.bits[i]) {
                        entity(("I{i}"): Inverter(In = In[i], Out = Difference));
                    } else {
                        entity(("B{i}"): Buffer(In = In[i], Out = Difference));
                    }
                }
            }
            entity(("Inv"): Inverter(In = Difference, Out = Out));
        );

        GeneratedModule {
            generated_definition: Box::new(module.into())
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct ComputedNotEquateGenerator {
    pub next: usize
}

impl Generator for ComputedNotEquateGenerator {
    type Args = (u16, BitString);
    fn generate(
        &mut self,
        (width, argument): Self::Args,
        project: &mut Project
    ) -> GeneratedModule {
        let name = project.intern(&format!(
            "__Generated.Computed.NotEquate{width}_{}",
            self.next
        ));
        assert_eq!(argument.len() as u16, width);
        self.next += 1;
        let mut module = ModDecData::new(name);
        add!((module, project):
            import("MHG.Inverter" as Inverter);
            import("MHG.Buffer" as Buffer);
            port(in In : width);
            #[multinet]
            port(out Out : 1);
            repeat i (width as usize) times {
                if (!argument.dont_care[i]) {
                    if (argument.bits[i]) {
                        entity(("I{i}"): Inverter(In = In[i], Out = Out));
                    } else {
                        entity(("B{i}"): Buffer(In = In[i], Out = Out));
                    }
                }
            }
        );

        GeneratedModule {
            generated_definition: Box::new(module.into())
        }
    }
}
// These 2 are to aid in if/else scenarios that choose between 2 constants

#[derive(Debug, Clone, Copy, Default)]
pub struct DrivenConstantGenerator {
    pub next: usize
}

impl Generator for DrivenConstantGenerator {
    type Args = (u16, BitString);
    fn generate(
        &mut self,
        (width, argument): Self::Args,
        project: &mut Project
    ) -> GeneratedModule {
        let name = project.intern(&format!(
            "__Generated.Computed.DrivenConstant{width}_{}",
            self.next
        ));
        assert_eq!(argument.len() as u16, width);
        self.next += 1;
        let mut module = ModDecData::new(name);
        add!((module, project):
            import ("MHG.Buffer" as One);
            port(in In : 1);
            #[multinet]
            port(out Out : width);
        );
        let mut entity: Option<EntityStatementData> = None;
        for i in 0..(width as usize) {
            if !argument.dont_care[i] && argument.bits[i] {
                let entity = match &mut entity {
                    Some(e) => e,
                    None => {
                        entity = Some(entity!(project; ("One"): One(In = In)));
                        entity.as_mut().unwrap()
                    }
                };
                entity.add_connection(connection!(project; Out => Out[i]));
            }
        }
        if let Some(entity) = entity {
            module.add(entity);
        }

        GeneratedModule {
            generated_definition: Box::new(module.into())
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct AntiDrivenConstantGenerator {
    pub next: usize
}

impl Generator for AntiDrivenConstantGenerator {
    type Args = (u16, BitString);
    fn generate(
        &mut self,
        (width, argument): Self::Args,
        project: &mut Project
    ) -> GeneratedModule {
        let name = project.intern(&format!(
            "__Generated.Computed.DrivenConstant{width}_{}",
            self.next
        ));
        assert_eq!(argument.len() as u16, width);
        self.next += 1;
        let mut module = ModDecData::new(name);
        add!((module, project):
            import ("MHG.Inverter" as One);
            port(in In : 1);
            #[multinet]
            port(out Out : width);
        );
        if argument.bits.iter().any(|x| x) {
            let mut entity = entity!(project; ("One"): One(In = In));
            for i in 0..(width as usize) {
                if !argument.dont_care[i] && argument.bits[i] {
                    entity.add_connection(connection!(project; Out => Out[i]));
                }
            }
        }

        GeneratedModule {
            generated_definition: Box::new(module.into())
        }
    }
}
