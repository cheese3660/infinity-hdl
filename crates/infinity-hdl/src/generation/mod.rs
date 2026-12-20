// This module contains generators

pub mod decoders;
pub mod general;

use crate::module::GeneratedModule;
use ihdl_common::{
    ast::{BaseSynthTy, Expression, SynthType, VectorTypeData},
    parser::Interner,
};
use std::{collections::HashMap, hash::Hash, rc::Rc};

pub trait Generator: Default + Clone {
    type Args: Eq + Hash + Clone;
    fn generate(&mut self, arguments: Self::Args, interner: &mut Interner) -> GeneratedModule;
}

#[derive(Default)]
pub struct GeneratorCache<T: Generator> {
    pub cache: HashMap<T::Args, Rc<GeneratedModule>>,
    pub generator: T
}

impl<T: Generator> GeneratorCache<T> {
    pub fn generate(&mut self, arguments: T::Args, interner: &mut Interner) -> Rc<GeneratedModule> {
        if let Some(module) = self.cache.get(&arguments) {
            Rc::clone(module)
        } else {
            let result = Rc::new(self.generator.generate(arguments.clone(), interner));
            self.cache.insert(arguments, Rc::clone(&result));
            result
        }
    }
}

// Now lets add some decent utilities
pub fn of_width(size: u16) -> SynthType {
    if size > 1 {
        VectorTypeData::new(BaseSynthTy::Bit, Expression::range(size - 1, 0)).into()
    } else {
        BaseSynthTy::Bit.into()
    }
}
