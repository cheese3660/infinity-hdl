use smallbitvec::SmallBitVec;
use smallvec::SmallVec;
use crate::components::ComponentInterface;
use crate::custom_data_builder::CustomDataBuilder;

pub struct StandingDisplay
{
    inputs: u8,
    pub configuration_index: i32
}

impl StandingDisplay {
    pub fn new(inputs: u8) -> StandingDisplay
    {
        StandingDisplay { inputs, configuration_index: 0 }
    }
    pub fn with_configuration(inputs: u8, configuration_index: i32) -> StandingDisplay {
        StandingDisplay {
            inputs,
            configuration_index
        }
    }
}

impl ComponentInterface for StandingDisplay {
    fn num_inputs(&self) -> u16 {
        self.inputs as u16
    }

    fn num_outputs(&self) -> u16 {
        0
    }

    fn id(&self) -> &'static str {
        "MHG.StandingDisplay"
    }

    fn custom_data(&self) -> SmallVec<[u8; 16]> {
        CustomDataBuilder::default()
            .with("ConfigurationIndex", self.configuration_index)
            .build()
    }

    fn initial_state(&self, input_state: SmallBitVec) -> SmallBitVec {
        SmallBitVec::new()
    }
}

pub struct PanelDisplay {
    inputs: u8,
    pub configuration_index: i32,
    pub x_size: i32,
    pub z_size: i32,
}

impl PanelDisplay {
    pub fn new(inputs: u8, x_size: i32, z_size: i32) -> PanelDisplay
    {
        PanelDisplay {
            inputs,
            configuration_index: 0,
            x_size,
            z_size
        }
    }

    pub fn with_configuration(inputs: u8, x_size: i32, z_size: i32, configuration_index: i32) -> PanelDisplay
    {
        PanelDisplay {
            inputs,
            configuration_index,
            x_size,
            z_size
        }
    }
}


impl ComponentInterface for PanelDisplay {
    fn num_inputs(&self) -> u16 {
        self.inputs as u16
    }
    fn num_outputs(&self) -> u16 {
        0
    }
    fn id(&self) -> &'static str {
        "MHG.PanelDisplay"
    }
    fn custom_data(&self) -> SmallVec<[u8; 16]> {
        CustomDataBuilder::default()
            .with("ConfigurationIndex", self.configuration_index)
            .with("SizeX", self.x_size)
            .with("SizeZ", self.z_size)
            .build()
    }
    fn initial_state(&self, input_state: SmallBitVec) -> SmallBitVec {
        SmallBitVec::new()
    }
}

pub struct Singer {
    pub note: u8,
    pub velocity: i32,
    pub instrument_text_id: &'static str
}

impl ComponentInterface for Singer {
    fn num_inputs(&self) -> u16 {
        1
    }

    fn num_outputs(&self) -> u16 {
        0
    }

    fn id(&self) -> &'static str {
        "MHG.Singer"
    }

    fn custom_data(&self) -> SmallVec<[u8; 16]> {
        CustomDataBuilder::default()
            .with("Note", self.note)
            .with("Velocity", self.velocity)
            .with("InstrumentTextID", self.instrument_text_id)
            .build()
    }

    fn initial_state(&self, input_state: SmallBitVec) -> SmallBitVec {
        SmallBitVec::new()
    }
}

pub struct Drum {
    pub velocity: i32,
    pub drum_text_id: &'static str
}

impl ComponentInterface for Drum {
    fn num_inputs(&self) -> u16 {
        1
    }

    fn num_outputs(&self) -> u16 {
        0
    }

    fn id(&self) -> &'static str {
        "MHG.Drum"
    }

    fn custom_data(&self) -> SmallVec<[u8; 16]> {
        CustomDataBuilder::default()
            .with("Velocity", self.velocity)
            .with("DrumTextID", self.drum_text_id)
            .build()
    }

    fn initial_state(&self, input_state: SmallBitVec) -> SmallBitVec {
        SmallBitVec::new()
    }
}

