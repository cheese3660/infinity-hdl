// This module contains generators

pub mod computed;
pub mod decoders;
pub mod general;

use crate::{
    generation::{
        computed::{
            AntiDrivenConstantGenerator,
            ComputedAndGenerator,
            ComputedEquateGenerator,
            ComputedNotEquateGenerator,
            ComputedOrGenerator,
            ComputedXorGenerator,
            DrivenConstantGenerator,
        },
        decoders::DecoderGenerator,
        general::{
            AndGenerator,
            BufferGenerator,
            EquateGenerator,
            FastBufferGenerator,
            NotEquateGenerator,
            NotGenerator,
            OrGenerator,
            PlexerGenerator,
            RegisterGenerator,
            RelayGenerator,
            XorGenerator,
        },
    },
    module::GeneratedModule,
    project::Project,
};
use std::{cell::RefCell, collections::HashMap, hash::Hash, rc::Rc};

pub trait Generator: Default + Clone {
    type Args: Eq + Hash + Clone;
    fn generate(&mut self, arguments: Self::Args, interner: &mut Project) -> GeneratedModule;
}

#[derive(Default)]
pub struct GeneratorCache<T: Generator> {
    pub cache: RefCell<HashMap<T::Args, Rc<GeneratedModule>>>,
    pub generator: RefCell<T>
}

impl<T: Generator> GeneratorCache<T> {
    pub fn generate(&self, arguments: T::Args, interner: &mut Project) -> Rc<GeneratedModule> {
        let mut cache = self.cache.borrow_mut();
        let mut generator = self.generator.borrow_mut();

        if let Some(module) = cache.get(&arguments) {
            Rc::clone(module)
        } else {
            let result = Rc::new(generator.generate(arguments.clone(), interner));
            cache.insert(arguments, Rc::clone(&result));
            result
        }
    }

    pub fn iter(&self) -> impl Iterator<Item = Rc<GeneratedModule>> {
        let modules: Vec<_> = self.cache.borrow().values().cloned().collect();
        modules.into_iter()
    }
}

// impl<T: Generator> IntoIterator for GeneratorCache<T> {
//     type Item = GeneratedModule;
//     type IntoIter = std::collections::hash_map::IntoValues<Rc<str>, Rc<GeneratedModule>>;
//
//     fn into_iter(self) -> Self::IntoIter {
//         self.cache.values().into_iter()
//     }
// }

macro_rules! define_generators {
    ($($field:ident : $gen_type:ty),* $(,)?) => {
        #[derive(Default)]
        pub struct Generators {
            $(pub $field: GeneratorCache<$gen_type>,)*
        }

        impl Generators {
            pub fn iter(&self) -> impl Iterator<Item = Rc<GeneratedModule>> {
                std::iter::empty()
                    $(.chain(self.$field.iter()))*
            }
        }
    };
}

// This contains all our generators
define_generators! {
    // General
    register: RegisterGenerator,
    fast_buffer: FastBufferGenerator,
    buffer: BufferGenerator,
    relay: RelayGenerator,
    plexer: PlexerGenerator,
    and: AndGenerator,
    or: OrGenerator,
    xor: XorGenerator,
    not: NotGenerator,
    equate: EquateGenerator,
    not_equate: NotEquateGenerator,
    // Computed
    computed_and: ComputedAndGenerator,
    computed_or: ComputedOrGenerator,
    computed_xor: ComputedXorGenerator,
    computed_equate: ComputedEquateGenerator,
    computed_not_equate: ComputedNotEquateGenerator,
    driven_constant: DrivenConstantGenerator,
    anti_driven_constant: AntiDrivenConstantGenerator,
    // Decoders
    decoder: DecoderGenerator,
}
