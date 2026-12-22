use ihdl_common::pretty::PrettyPrint;
use infinity_hdl::{
    generation::{GeneratorCache, general::RegisterGenerator},
    project::Project,
};

fn main() {
    let mut generator_cache: GeneratorCache<RegisterGenerator> = GeneratorCache::default();
    let mut interner = Project::new();

    let result = generator_cache.generate((16, 0xF0F0, true), &mut interner);

    println!("{}", result.generated_definition.render());
}
