use ihdl_common::pretty::PrettyPrint;
use infinity_hdl::{
    generation::{GeneratorCache, general::RelayGenerator},
    project::Project,
};

fn main() {
    let mut generator_cache: GeneratorCache<RelayGenerator> = GeneratorCache::default();
    let mut interner = Project::new();

    let result = generator_cache.generate(128, &mut interner);

    println!("{}", result.generated_definition.render());
}
