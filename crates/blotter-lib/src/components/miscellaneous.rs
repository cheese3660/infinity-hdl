use crate::{
    components::{ComponentInterface, InputLink},
    custom_data_builder::CustomDataBuilder,
    data_types::Color24,
    fixed::{Fixed, FixedVec3},
};
use bit_struct::u15;
use smallbitvec::SmallBitVec;
use smallvec::{SmallVec, smallvec};

#[derive(Clone)]
pub struct CircuitBoard {
    pub x_size: i32,
    pub z_size: i32,
    pub color: Color24
}

impl CircuitBoard {
    pub const SCALE: Fixed = Fixed(300); // 0.3 meters per cell
    pub const HALF_SCALE: Fixed = Fixed(150);

    pub fn cell_pos(&self, x: i32, z: i32, top: bool) -> FixedVec3 {
        FixedVec3 {
            x: Self::HALF_SCALE + (Self::SCALE * Fixed::from(x)),
            y: if top { Fixed(150) } else { Fixed(0) },
            z: Self::HALF_SCALE + (Self::SCALE * Fixed::from(z))
        }
    }
    pub fn new(x: i32, z: i32) -> CircuitBoard {
        CircuitBoard {
            x_size: x,
            z_size: z,
            ..Default::default()
        }
    }
}

impl Default for CircuitBoard {
    fn default() -> Self {
        CircuitBoard {
            x_size: 1,
            z_size: 1,
            color: Color24::BOARD
        }
    }
}

impl ComponentInterface for CircuitBoard {
    fn num_inputs(&self) -> u16 {
        0
    }

    fn num_outputs(&self) -> u16 {
        0
    }

    fn id(&self) -> &'static str {
        "MHG.CircuitBoard"
    }

    fn custom_data(&self) -> SmallVec<[u8; 16]> {
        CustomDataBuilder::default()
            .with("SizeX", self.x_size)
            .with("SizeZ", self.z_size)
            .with("Color", self.color)
            .build()
    }

    fn initial_state(&self, input_state: SmallBitVec) -> SmallBitVec {
        SmallBitVec::new()
    }
}

pub struct Mount {
    pub y_size: i32
}

impl Mount {
    pub const SCALE: Fixed = Fixed(300);
    pub fn top_position(self) -> FixedVec3 {
        let result: Fixed = Fixed::from(self.y_size) * Self::SCALE;
        FixedVec3 {
            x: Fixed(0),
            y: result,
            z: Fixed(0)
        }
    }
}

impl ComponentInterface for Mount {
    fn num_inputs(&self) -> u16 {
        0
    }

    fn num_outputs(&self) -> u16 {
        0
    }

    fn id(&self) -> &'static str {
        "MHG.Mount"
    }

    fn custom_data(&self) -> SmallVec<[u8; 16]> {
        CustomDataBuilder::default()
            .with("SizeY", self.y_size)
            .build()
    }

    fn initial_state(&self, input_state: SmallBitVec) -> SmallBitVec {
        SmallBitVec::new()
    }
}

#[derive(Default, Debug)]
pub struct Peg;

impl ComponentInterface for Peg {
    fn num_inputs(&self) -> u16 {
        1
    }

    fn num_outputs(&self) -> u16 {
        0
    }

    fn id(&self) -> &'static str {
        "MHG.Peg"
    }

    fn initial_state(&self, input_state: SmallBitVec) -> SmallBitVec {
        SmallBitVec::new()
    }
}

#[derive(Default)]
pub struct ThroughPeg;

impl ComponentInterface for ThroughPeg {
    fn num_inputs(&self) -> u16 {
        2
    }
    fn num_outputs(&self) -> u16 {
        0
    }
    fn id(&self) -> &'static str {
        "MHG.ThroughPeg"
    }
    fn initial_state(&self, input_state: SmallBitVec) -> SmallBitVec {
        SmallBitVec::new()
    }
    fn linked_inputs(&self) -> SmallVec<[InputLink; 1]> {
        smallvec![InputLink::new(false, u15!(0), u15!(1))]
    }
}

#[derive(Default)]
pub struct Socket;
impl ComponentInterface for Socket {
    fn num_inputs(&self) -> u16 {
        1
    }
    fn num_outputs(&self) -> u16 {
        0
    }
    fn id(&self) -> &'static str {
        "MHG.Socket"
    }
    fn initial_state(&self, input_state: SmallBitVec) -> SmallBitVec {
        SmallBitVec::new()
    }
}

#[derive(Default)]
pub struct ThroughSocket;
impl ComponentInterface for ThroughSocket {
    fn num_inputs(&self) -> u16 {
        1
    }

    fn num_outputs(&self) -> u16 {
        0
    }

    fn id(&self) -> &'static str {
        "MHG.ThroughSocket"
    }

    fn initial_state(&self, input_state: SmallBitVec) -> SmallBitVec {
        SmallBitVec::new()
    }
}

#[derive(Default)]
pub struct ChubbySocket;
impl ComponentInterface for ChubbySocket {
    fn num_inputs(&self) -> u16 {
        1
    }
    fn num_outputs(&self) -> u16 {
        0
    }
    fn id(&self) -> &'static str {
        "MHG.ChubbySocket"
    }
    fn initial_state(&self, input_state: SmallBitVec) -> SmallBitVec {
        SmallBitVec::new()
    }
}

#[derive(Default)]
pub struct ChubbyThroughSocket;
impl ComponentInterface for ChubbyThroughSocket {
    fn num_inputs(&self) -> u16 {
        1
    }

    fn num_outputs(&self) -> u16 {
        0
    }

    fn id(&self) -> &'static str {
        "MHG.ChubbyThroughSocket"
    }

    fn initial_state(&self, input_state: SmallBitVec) -> SmallBitVec {
        SmallBitVec::new()
    }
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash, Ord, PartialOrd)]
pub enum LabelAlignmentHorizontal {
    Left,
    Center,
    Right
}
#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash, Ord, PartialOrd)]
pub enum LabelAlignmentVertical {
    Top,
    Middle,
    Bottom
}

pub struct Label {
    pub text: String,
    pub color: Color24,
    pub monospace: bool,
    pub max_font_size: f32,

    pub size_x: i32,
    pub size_z: i32,

    pub horizontal_alignment: LabelAlignmentHorizontal,
    pub vertical_alignment: LabelAlignmentVertical,

    pub is_panel: bool
}

impl Label {
    pub fn new(str: impl Into<String>) -> Label {
        Label {
            text: str.into(),
            color: Color24 {
                r: 38,
                g: 38,
                b: 38
            },
            monospace: false,
            max_font_size: 0.8,
            horizontal_alignment: LabelAlignmentHorizontal::Center,
            vertical_alignment: LabelAlignmentVertical::Middle,
            size_x: 1,
            size_z: 1,
            is_panel: true
        }
    }
}

impl ComponentInterface for Label {
    fn num_inputs(&self) -> u16 {
        0
    }
    fn num_outputs(&self) -> u16 {
        0
    }

    fn id(&self) -> &'static str {
        if self.is_panel {
            "MHG.PanelLabel"
        } else {
            "MHG.Label"
        }
    }

    fn custom_data(&self) -> SmallVec<[u8; 16]> {
        CustomDataBuilder::default()
            .with("LabelText", self.text.as_str())
            .with("LabelColor", self.color)
            .with("LabelMonospace", self.monospace)
            .with("LabelFontSizeMax", self.max_font_size)
            .with(
                "HorizontalAlignment",
                match self.horizontal_alignment {
                    LabelAlignmentHorizontal::Left => 0i32,
                    LabelAlignmentHorizontal::Center => 1i32,
                    LabelAlignmentHorizontal::Right => 2i32
                }
            )
            .with(
                "VerticalAlignment",
                match self.vertical_alignment {
                    LabelAlignmentVertical::Top => 0i32,
                    LabelAlignmentVertical::Middle => 1i32,
                    LabelAlignmentVertical::Bottom => 2i32
                }
            )
            .with("SizeX", self.size_x)
            .with("SizeZ", self.size_z)
            .build()
    }

    fn initial_state(&self, input_state: SmallBitVec) -> SmallBitVec {
        SmallBitVec::new()
    }
}
