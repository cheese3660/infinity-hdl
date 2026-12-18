use ihdl_common::{parser::Interner, pretty::PrettyPrint};
use infinity_hdl::generation::{GeneratorCache, general::PlexerGenerator};

fn main() {
    let mut generator_cache: GeneratorCache<PlexerGenerator> = GeneratorCache::default();
    let mut interner = Interner::default();

    let result = generator_cache.generate((4, false), &mut interner);

    println!("{}", result.generated_definition.render());
}
