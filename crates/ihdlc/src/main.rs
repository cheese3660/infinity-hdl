use crate::config::Config;
use blotter_lib::components::VanillaStore;
use clap::{Parser, Subcommand};
use globset::{Glob, GlobSetBuilder};
use ihdl_structural::{builtin::circuitry::CircuitryBuiltins, project::Project};
use std::{
    fs,
    path::{Path, PathBuf},
    rc::Rc,
};
use walkdir::WalkDir;

pub mod config;

fn find_files(
    root: impl AsRef<Path>,
    includes: &[String],
    excludes: &[String]
) -> Result<Vec<PathBuf>, Box<dyn std::error::Error>> {
    let mut include_builder = GlobSetBuilder::new();
    for pattern in includes {
        include_builder.add(Glob::new(pattern)?);
    }
    let include_set = include_builder.build()?;

    let mut exclude_builder = GlobSetBuilder::new();
    for pattern in excludes {
        exclude_builder.add(Glob::new(pattern)?);
    }
    let exclude_set = exclude_builder.build()?;

    let root = root.as_ref();
    let mut matched_files = Vec::new();

    for entry in WalkDir::new(root) {
        let entry = entry?;
        if !entry.file_type().is_file() {
            continue;
        }

        let rel_path = entry.path().strip_prefix(root).unwrap_or(entry.path());

        if include_set.is_match(rel_path) && !exclude_set.is_match(rel_path) {
            matched_files.push(entry.into_path());
        }
    }

    Ok(matched_files)
}

#[derive(Parser)]
struct Cli {
    #[command(subcommand)]
    command: Commands
}

#[derive(Subcommand)]
enum Commands {
    Init,
    Compile { target: String },
    Export { zip: PathBuf }
}

fn main() {
    let cli = Cli::parse();
    match &cli.command {
        Commands::Init => {
            fs::write(
                "./ihdl.toml",
                r#"
[source]
include = ["src/**/**.ihdl"]
exclude = []

[options]
world_type="Vanilla"

[targets.main]
module="Main"
target_type="World"
output="./main.logicworld"
            "#
                .as_bytes()
            )
            .unwrap();
            fs::create_dir_all("./src").unwrap();
            fs::write("./src/Main.ihdl", "module Main;".as_bytes()).unwrap();
        }
        Commands::Compile { target } => {
            // Let's just load the config, this is going to be a very simple
            let config: Config =
                toml::from_str(fs::read_to_string("./ihdl.toml").unwrap().as_str()).unwrap();
            let all_files = find_files(
                std::env::current_dir().unwrap(),
                config.source.include.as_slice(),
                config.source.exclude.as_slice()
            )
            .unwrap();
            let target = config.targets.get(target.as_str()).unwrap();
            let mut ihdl_project = infinity_hdl::project::Project::new();

            for file in all_files {
                ihdl_project.ingest(file).unwrap();
            }
            // So now we quickly go through all the information

            ihdl_project.constant_fold_all();
            ihdl_project.array_explode_all();
            ihdl_project.vector_normalize_all();
            ihdl_project.synthesize_all();
            let export = ihdl_project.export_all().unwrap();

            match config.options.world_type.as_ref() {
                "Vanilla" => {
                    let mut project: Project<VanillaStore> = Project::new();
                    project.parser_state = ihdl_project.parser_state;
                    project.cache = ihdl_project.cache;
                    project.set_all_flags(&config.options.flags);
                    project.add_builtins::<CircuitryBuiltins>();
                    for module in export.modules {
                        project.ingest_exported(module);
                    }

                    let world = project
                        .elaborate_module(Rc::from(target.module.as_str()), target.target_type)
                        .unwrap();
                    let built = world.build::<Vec<u8>>();
                    fs::write(target.output.clone(), built).unwrap();
                }
                _ => panic!("Unknown world type {}", config.options.world_type)
            }
        }
        Commands::Export { zip } => {
            let config: Config =
                toml::from_str(fs::read_to_string("./ihdl.toml").unwrap().as_str()).unwrap();
            let mut ihdl_project = infinity_hdl::project::Project::new();

            let all_files = find_files(
                std::env::current_dir().unwrap(),
                config.source.include.as_slice(),
                config.source.exclude.as_slice()
            )
            .unwrap();

            for file in all_files {
                ihdl_project.ingest(file).unwrap();
            }
            ihdl_project.constant_fold_all();
            ihdl_project.array_explode_all();
            ihdl_project.vector_normalize_all();
            ihdl_project.synthesize_all();
            let export = ihdl_project.export_all().unwrap();
            export.write_zip(zip).unwrap();
        }
    }
}
