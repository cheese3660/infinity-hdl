use smallbitvec::SmallBitVec;
use crate::components::{ComponentInterface};
use crate::components::cheese_util::CHEESE_UTIL_VERSION;
use crate::data_types::Version;

#[derive(Default)]
pub struct KeyboardDecoder;

impl ComponentInterface for KeyboardDecoder {
    fn num_inputs(&self) -> u16 {
        56
    }

    fn num_outputs(&self) -> u16 {
        8
    }

    fn id(&self) -> &'static str {
        "CheeseUtilMod.KeyboardDecoder"
    }

    fn initial_state(&self, input_state: SmallBitVec) -> SmallBitVec {
        // For now let's say that it has no key being output to start off with, we can deal with this late
        SmallBitVec::from_elem(self.num_outputs() as usize, false)
    }

    fn mod_info(&self) -> Option<(&'static str, Version)> {
        CHEESE_UTIL_VERSION
    }
}