/* This is a component set specifically for cheese_util_mod */
pub mod display;
pub mod input;
pub mod utility;
pub mod memory;

use std::io::Write;
use flate2::Compression;
use flate2::write::DeflateEncoder;
use crate::data_types::{Color24, Version};

const CHEESE_UTIL_VERSION: Option<(&'static str, Version)> = Some(("CheeseUtilMod", Version {
    major: 0,
    minor: 1,
    patch: 0,
    revision: -1
}));

pub(crate) fn compress_data(data: &[u8]) -> std::io::Result<Vec<u8>> {
    let mut encoder = DeflateEncoder::new(Vec::new(), Compression::best());
    encoder.write_all(data)?;
    encoder.finish()
}