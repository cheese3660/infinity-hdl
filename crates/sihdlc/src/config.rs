use blotter_lib::WorldType;
use serde::{Deserialize, Serialize};
use std::{
    collections::{HashMap, HashSet},
    path::PathBuf
};

#[derive(Serialize, Deserialize)]
pub struct Config {
    pub source: SourceConfig,
    pub options: OptionsConfig,
    pub targets: HashMap<String, TargetConfig>
}

#[derive(Serialize, Deserialize)]
pub struct SourceConfig {
    pub include: Vec<String /* A vector of globs */>,
    pub exclude: Vec<String>
}

#[derive(Serialize, Deserialize)]
pub struct OptionsConfig {
    pub world_type: String,
    #[serde(default)]
    pub flags: HashSet<String>
}

#[derive(Serialize, Deserialize)]
pub struct TargetConfig {
    pub module: String,
    pub target_type: WorldType,
    pub output: PathBuf
}
