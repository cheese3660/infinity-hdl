use smallbitvec::SmallBitVec;
use smallvec::SmallVec;
use crate::components::cheese_util::{compress_data, CHEESE_UTIL_VERSION};
use crate::components::ComponentInterface;
use crate::custom_data_builder::CustomDataBuilder;
use crate::data_types::{Color24, Version};
use crate::{Pin, PinType};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SevenSegmentSize {
    OneByTwo,
    TwoByFour,
    FourByEight
}

pub struct SevenSegment {
    pub size: SevenSegmentSize,
    hex: bool,
    pub color: Color24
}

impl SevenSegment {
    pub const fn new(size: SevenSegmentSize, hex: bool) -> Self {
        Self {
            size,
            hex,
            color: Color24::AMBER
        }
    }

    pub const fn with_color(size: SevenSegmentSize, hex: bool, color: Color24) -> Self {
        Self {
            size,
            hex,
            color
        }
    }
}

impl ComponentInterface for SevenSegment {
    fn num_inputs(&self) -> u16 {
        // todo!()
        if self.hex {
            4
        }
        else {
            7
        }
    }

    fn num_outputs(&self) -> u16 {
        0
    }

    fn id(&self) -> &'static str {
        match (self.hex, self.size) {
            (false, SevenSegmentSize::OneByTwo) => "CheeseUtilMod.SevenSeg1x2",
            (false, SevenSegmentSize::TwoByFour) => "CheeseUtilMod.SevenSeg2x4",
            (false, SevenSegmentSize::FourByEight) => "CheeseUtilMod.SevenSeg4x8",
            (true, SevenSegmentSize::OneByTwo) => "CheeseUtilMod.Hex1x2",
            (true, SevenSegmentSize::TwoByFour) => "CheeseUtilMod.Hex2x4",
            (true, SevenSegmentSize::FourByEight) => "CheeseUtilMod.Hex4x8",
        }
    }

    fn custom_data(&self) -> SmallVec<[u8; 16]> {
        CustomDataBuilder::default()
            .with("color", self.color)
            .build()
    }

    fn initial_state(&self, input_state: SmallBitVec) -> SmallBitVec {
        SmallBitVec::new()
    }

    fn mod_info(&self) -> Option<(&'static str, Version)> {
        CHEESE_UTIL_VERSION
    }
}

/* This one is also technically through panel when the others aren't */
pub struct ResizeableSevenSegment {
    hex: bool,
    pub color: Color24,
    pub scale: i32
}


impl ResizeableSevenSegment {
    pub const fn new(scale: i32, hex: bool) -> Self {
        Self {
            scale,
            hex,
            color: Color24::AMBER
        }
    }

    pub const fn with_color(scale: i32, hex: bool, color: Color24) -> Self {
        Self {
            scale,
            hex,
            color
        }
    }
}

impl ComponentInterface for ResizeableSevenSegment {
    fn num_inputs(&self) -> u16 {
        if self.hex {
            4
        }
        else {
            7
        }
    }
    fn num_outputs(&self) -> u16 {
        0
    }

    fn id(&self) -> &'static str {
        if self.hex {
            "CheeseUtilMod.HexResizeable"
        } else {
            "CheeseUtilMod.SevenSegResizeable"
        }

    }

    fn custom_data(&self) -> SmallVec<[u8; 16]> {
        CustomDataBuilder::default()
            .with("color", self.color)
            .with("size", self.scale)
            .build()
    }

    fn initial_state(&self, input_state: SmallBitVec) -> SmallBitVec {
        SmallBitVec::new()
    }

    fn mod_info(&self) -> Option<(&'static str, Version)> {
        CHEESE_UTIL_VERSION
    }
}


pub struct TextDisplay {
    pub x_size: i32,
    pub z_size: i32,
    pub cursor_x: i32,
    pub cursor_y: i32,
    pub text_data: Vec<u8>,
    pub color: Color24
}

impl TextDisplay {
    pub const CLEAR: Pin = Pin::create(PinType::Input, 20);
    pub const SET: Pin = Pin::create(PinType::Input, 21);
    pub const SET_CURSOR: Pin = Pin::create(PinType::Input, 22);
    pub const CURSOR_ENABLED: Pin = Pin::create(PinType::Input, 23);
    pub const SCROLL_UP: Pin = Pin::create(PinType::Input, 24);
    pub const SCROLL_DOWN: Pin = Pin::create(PinType::Input, 25);
    pub const SCROLL_LEFT: Pin = Pin::create(PinType::Input, 26);
    pub const SCROLL_RIGHT: Pin = Pin::create(PinType::Input, 27);

    pub const fn x_pin(bit: u16) -> Pin {
        Pin::create(PinType::Input,  bit)
    }

    pub const fn y_pin(bit: u16) -> Pin {
        Pin::create(PinType::Input,  bit + 6)
    }

    pub const fn char_pin(bit: u16) -> Pin {
        Pin::create(PinType::Input,  bit + 12)
    }

    pub fn new(x_size: i32, z_size: i32) -> Self {
        Self {
            x_size,
            z_size,
            cursor_x: 0,
            cursor_y: 0,
            text_data: vec![0; 64 * 64],
            color: Color24::AMBER,
        }
    }

    pub fn new_with_color(x_size: i32, z_size: i32, color: Color24) -> Self {
        Self {
            x_size,
            z_size,
            cursor_x: 0,
            cursor_y: 0,
            text_data: vec![0; 64 * 64],
            color
        }
    }
}

impl ComponentInterface for TextDisplay {
    fn num_inputs(&self) -> u16 {
        28
    }

    fn num_outputs(&self) -> u16 {
        0
    }

    fn id(&self) -> &'static str {
        "CheeseUtilMod.TextDisplay"
    }

    fn custom_data(&self) -> SmallVec<[u8; 16]> {
        CustomDataBuilder::default()
            .with("TextData", compress_data(&self.text_data).unwrap())
            .with("SizeX", self.x_size)
            .with("SizeZ", self.z_size)
            .with("CursorX", self.cursor_x)
            .with("CursorY", self.cursor_y)
            .with("Color", self.color)
            .build()
    }

    fn initial_state(&self, input_state: SmallBitVec) -> SmallBitVec {
        todo!()
    }

    fn mod_info(&self) -> Option<(&'static str, Version)> {
        CHEESE_UTIL_VERSION
    }
}