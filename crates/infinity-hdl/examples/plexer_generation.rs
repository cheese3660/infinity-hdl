use ihdl_common::pretty::PrettyPrint;
use infinity_hdl::{
    generation::{GeneratorCache, general::PlexerGenerator},
    project::Project,
};

fn main() {
    let mut generator_cache: GeneratorCache<PlexerGenerator> = GeneratorCache::default();
    let mut interner = Project::new();

    let result = generator_cache.generate(4, &mut interner);

    println!("{}", result.generated_definition.render());
}
