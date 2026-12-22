use ihdl_common::{BitString, pretty::PrettyPrint};
use infinity_hdl::{
    generation::{
        GeneratorCache,
        decoders::{DecoderGenerator, DecoderReport},
    },
    project::Project,
};

fn main() {
    let report = DecoderReport::make_report(
        4,
        vec![
            vec![BitString::from_binary("1110")],
            vec![BitString::from_binary("xxx1")],
            vec![
                BitString::from_binary("xx1x"),
                BitString::from_binary("x10x"),
            ],
        ],
        false,
        true
    );

    let mut generator_cache: GeneratorCache<DecoderGenerator> = GeneratorCache::default();
    let mut interner = Project::new();

    let result = generator_cache.generate(report, &mut interner);

    println!("{}", result.generated_definition.render());
}
