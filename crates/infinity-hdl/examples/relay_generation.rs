use ihdl_common::{parser::Interner, pretty::PrettyPrint};
use infinity_hdl::generation::{GeneratorCache, general::RelayGenerator};

fn main() {
    let mut generator_cache: GeneratorCache<RelayGenerator> = GeneratorCache::default();
    let mut interner = Interner::default();

    let result = generator_cache.generate((128, true), &mut interner);

    println!("{}", result.generated_definition.render());
}
