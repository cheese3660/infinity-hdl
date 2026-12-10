use smallbitvec::SmallBitVec;
use smallvec::SmallVec;
use crate::components::ComponentInterface;
use crate::custom_data_builder::CustomDataBuilder;
use crate::data_types::Color24;

pub struct Switch{
    pub on: bool,
    pub color: Color24
}

impl Default for Switch {
    fn default() -> Self {
        Self::new(false)
    }
}

impl Switch {
    pub fn new(on: bool) -> Switch {
        Switch {
            on,
            color: Color24::INTERACTABLE_DEFAULT
        }
    }
}

impl ComponentInterface for Switch {
    fn num_inputs(&self) -> u16 {
        0
    }

    fn num_outputs(&self) -> u16 {
        1
    }

    fn id(&self) -> &'static str {
        "MHG.Switch"
    }

    fn custom_data(&self) -> SmallVec<[u8; 16]> {
        CustomDataBuilder::default()
            .with("On", self.on)
            .with("Color", self.color)
            .build()
    }

    fn initial_state(&self, input_state: SmallBitVec) -> SmallBitVec {
        SmallBitVec::from_elem(1, self.on)
    }
}

pub struct PanelSwitch
{
    pub on: bool,
    pub color: Color24
}

impl Default for PanelSwitch {
    fn default() -> Self {
        Self::new(false)
    }
}

impl PanelSwitch {
    pub fn new(on: bool) -> PanelSwitch {
        PanelSwitch {
            on,
            color: Color24::INTERACTABLE_DEFAULT
        }
    }
}

impl ComponentInterface for PanelSwitch {
    fn num_inputs(&self) -> u16 {
        0
    }

    fn num_outputs(&self) -> u16 {
        1
    }

    fn id(&self) -> &'static str {
        "MHG.PanelSwitch"
    }

    fn custom_data(&self) -> SmallVec<[u8; 16]> {
        CustomDataBuilder::default()
            .with("On", self.on)
            .with("Color", self.color)
            .build()
    }

    fn initial_state(&self, input_state: SmallBitVec) -> SmallBitVec {
        SmallBitVec::from_elem(1, self.on)
    }
}

pub struct Button
{
    pub pressed: bool,
    pub color: Color24
}

impl Default for Button {
    fn default() -> Self {
        Self::new(false)
    }
}

impl Button {
    pub fn new(pressed: bool) -> Button {
        Button {
            pressed,
            color: Color24::INTERACTABLE_DEFAULT
        }
    }
}

impl ComponentInterface for Button {
    fn num_inputs(&self) -> u16 {
        0
    }

    fn num_outputs(&self) -> u16 {
        1
    }

    fn id(&self) -> &'static str {
        "MHG.Button"
    }

    fn custom_data(&self) -> SmallVec<[u8; 16]> {
        CustomDataBuilder::default()
            .with("ButtonDown", self.pressed)
            .with("ButtonColor", self.color)
            .build()
    }

    fn initial_state(&self, input_state: SmallBitVec) -> SmallBitVec {
        SmallBitVec::from_elem(1, self.pressed)
    }
}

pub struct PanelButton
{
    pub pressed: bool,
    pub color: Color24,
    pub x_size: i32,
    pub z_size: i32,
}

impl Default for PanelButton {
    fn default() -> Self {
        Self::new(false, 1, 1)
    }
}

impl PanelButton {
    pub fn new(pressed: bool, x_size: i32, z_size: i32) -> PanelButton {
        PanelButton {
            pressed,
            color: Color24::INTERACTABLE_DEFAULT,
            x_size,
            z_size
        }
    }
}

impl ComponentInterface for PanelButton {
    fn num_inputs(&self) -> u16 {
        0
    }

    fn num_outputs(&self) -> u16 {
        1
    }

    fn id(&self) -> &'static str {
        "MHG.PanelButton"
    }

    fn custom_data(&self) -> SmallVec<[u8; 16]> {
        CustomDataBuilder::default()
            .with("ButtonDown", self.pressed)
            .with("ButtonColor", self.color)
            .with("SizeX", self.x_size)
            .with("SizeZ", self.z_size)
            .build()
    }

    fn initial_state(&self, input_state: SmallBitVec) -> SmallBitVec {
        SmallBitVec::from_elem(1, self.pressed)
    }
}

pub struct Key
{
    pub down: bool,
    pub input: i32,
    pub key_color: Color24,
    pub label_color: Color24,
    pub chair_only: bool
}

impl ComponentInterface for Key {
    fn num_inputs(&self) -> u16 {
        0
    }
    fn num_outputs(&self) -> u16 {
        1
    }
    fn id(&self) -> &'static str {
        "MHG.Key"
    }
    fn custom_data(&self) -> SmallVec<[u8; 16]> {
        CustomDataBuilder::default()
            .with("KeyDown", self.down)
            .with("BoundInput", self.input)
            .with("KeyColor", self.key_color)
            .with("KeyLabelColor", self.label_color)
            .with("OnlyAllowPressingFromChair", self.chair_only)
            .build()
    }

    fn initial_state(&self, input_state: SmallBitVec) -> SmallBitVec {
        SmallBitVec::from_elem(1, self.down)
    }
}

pub struct PanelKey
{
    pub down: bool,
    pub input: i32,
    pub key_color: Color24,
    pub label_color: Color24,
    pub chair_only: bool
}

impl ComponentInterface for PanelKey {

    fn num_inputs(&self) -> u16 {
        0
    }
    fn num_outputs(&self) -> u16 {
        1
    }
    fn id(&self) -> &'static str {
        "MHG.PanelKey"
    }

    fn custom_data(&self) -> SmallVec<[u8; 16]> {
        CustomDataBuilder::default()
            .with("KeyDown", self.down)
            .with("BoundInput", self.input)
            .with("KeyColor", self.key_color)
            .with("KeyLabelColor", self.label_color)
            .with("OnlyAllowPressingFromChair", self.chair_only)
            .build()
    }

    fn initial_state(&self, input_state: SmallBitVec) -> SmallBitVec {
        SmallBitVec::from_elem(1, self.down)
    }
}