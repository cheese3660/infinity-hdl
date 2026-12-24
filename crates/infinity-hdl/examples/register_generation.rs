use ihdl_common::{BitString, pretty::PrettyPrint};
use infinity_hdl::{
    generation::{GeneratorCache, general::RegisterGenerator},
    project::Project
};

fn main() {
    let mut generator_cache: GeneratorCache<RegisterGenerator> = GeneratorCache::default();
    let mut interner = Project::new();

    let result = generator_cache.generate((16, BitString::from_hex("F0F0"), true), &mut interner);

    println!("{}", result.generated_definition.render());
}
