use crate::{
    Pin,
    PinType::Input,
    components::{ComponentInterface, InputLink},
    custom_data_builder::CustomDataBuilder,
};
use bit_struct::u15;
use smallbitvec::SmallBitVec;
use smallvec::{SmallVec, smallvec};

#[derive(Default)]
pub struct Inverter;

impl ComponentInterface for Inverter {
    fn num_inputs(&self) -> u16 {
        1
    }
    fn num_outputs(&self) -> u16 {
        1
    }
    fn id(&self) -> &'static str {
        "MHG.Inverter"
    }
    fn initial_state(&self, input_state: SmallBitVec) -> SmallBitVec {
        SmallBitVec::from_elem(1, input_state.all_false())
    }
}

#[derive(Default)]
pub struct XorGate;

impl ComponentInterface for XorGate {
    fn num_inputs(&self) -> u16 {
        2
    }
    fn num_outputs(&self) -> u16 {
        1
    }
    fn id(&self) -> &'static str {
        "MHG.XorGate"
    }
    fn initial_state(&self, input_state: SmallBitVec) -> SmallBitVec {
        // Very simple way to check if *exactly* one input is true
        SmallBitVec::from_elem(1, input_state.iter().filter(|b| *b).count() == 1)
    }
}

pub struct AndGate(u16);

impl AndGate {
    pub fn new(input_count: u16) -> Self {
        AndGate(input_count)
    }
}

impl ComponentInterface for AndGate {
    fn num_inputs(&self) -> u16 {
        self.0
    }
    fn num_outputs(&self) -> u16 {
        1
    }
    fn id(&self) -> &'static str {
        "MHG.AndGate"
    }
    fn initial_state(&self, input_state: SmallBitVec) -> SmallBitVec {
        SmallBitVec::from_elem(1, input_state.all_true())
    }
}

pub struct Delayer {
    pub delay_in_ticks: i32,
    pub delay_counter: i32
}

impl Delayer {
    pub fn new(delay_in_ticks: i32) -> Self {
        Delayer {
            delay_in_ticks,
            delay_counter: 0
        }
    }
}

impl ComponentInterface for Delayer {
    fn num_inputs(&self) -> u16 {
        1
    }

    fn num_outputs(&self) -> u16 {
        1
    }

    fn id(&self) -> &'static str {
        "MHG.Delayer"
    }

    fn custom_data(&self) -> SmallVec<[u8; 16]> {
        // We make sure to use all the sorted data, and since this is 2 i32s, it should easily
        // output in order
        CustomDataBuilder::default()
            .with("DelayLengthInTicks", self.delay_in_ticks)
            .with("DelayCounter", self.delay_counter)
            .build()
    }

    fn initial_state(&self, input_state: SmallBitVec) -> SmallBitVec {
        SmallBitVec::from_elem(
            1,
            (self.delay_counter >= self.delay_in_ticks) && input_state.all_true()
        )
    }
}

pub struct DLatch(pub bool);

impl DLatch {
    pub const DATA_PIN: Pin = Pin::create(Input, 0);
    pub const CLOCK_PIN: Pin = Pin::create(Input, 1);
}

impl ComponentInterface for DLatch {
    fn num_inputs(&self) -> u16 {
        2
    }

    fn num_outputs(&self) -> u16 {
        1
    }

    fn id(&self) -> &'static str {
        "MHG.DLatch"
    }

    fn initial_state(&self, input_state: SmallBitVec) -> SmallBitVec {
        if Self::CLOCK_PIN.get(&input_state) {
            SmallBitVec::from_elem(1, Self::DATA_PIN.get(&input_state))
        } else {
            SmallBitVec::from_elem(1, self.0)
        }
    }
}

// We are always going to assume randomizers start off stopped
#[derive(Default)]
pub struct Randomizer;

impl ComponentInterface for Randomizer {
    fn num_inputs(&self) -> u16 {
        1
    }

    fn num_outputs(&self) -> u16 {
        1
    }

    fn id(&self) -> &'static str {
        "MHG.Randomizer"
    }

    fn initial_state(&self, input_state: SmallBitVec) -> SmallBitVec {
        SmallBitVec::from_elem(1, input_state.all_false())
    }
}

#[derive(Default, Debug)]
pub struct Relay(pub bool);

impl Relay {
    pub const GATE_PIN: Pin = Pin::create(Input, 0);
    pub const FROM_PIN: Pin = Pin::create(Input, 1);
    pub const TO_PIN: Pin = Pin::create(Input, 2);
}

impl ComponentInterface for Relay {
    fn num_inputs(&self) -> u16 {
        3
    }
    fn num_outputs(&self) -> u16 {
        0
    }
    fn id(&self) -> &'static str {
        "MHG.Relay"
    }
    fn initial_state(&self, input_state: SmallBitVec) -> SmallBitVec {
        Default::default()
    }

    // A 2 way linked input means that they will share a circuit state, I don't think this is an
    // issue
    fn linked_inputs(&self) -> SmallVec<[InputLink; 1]> {
        if self.0 {
            smallvec![InputLink::new(
                false,
                u15::new(Self::FROM_PIN.index()).unwrap(),
                u15::new(Self::TO_PIN.index()).unwrap()
            )]
        } else {
            Default::default()
        }
    }
}

#[derive(Default)]
pub struct Buffer;
impl ComponentInterface for Buffer {
    fn num_inputs(&self) -> u16 {
        1
    }
    fn num_outputs(&self) -> u16 {
        1
    }
    fn id(&self) -> &'static str {
        "MHG.Buffer_WithOutput"
    }
    fn initial_state(&self, input_state: SmallBitVec) -> SmallBitVec {
        input_state.clone()
    }
}

#[derive(Default)]
pub struct FastBuffer;
impl ComponentInterface for FastBuffer {
    fn num_inputs(&self) -> u16 {
        2
    }
    fn num_outputs(&self) -> u16 {
        0
    }
    fn id(&self) -> &'static str {
        "MHG.Buffer"
    }

    fn initial_state(&self, input_state: SmallBitVec) -> SmallBitVec {
        Default::default()
    }

    fn linked_inputs(&self) -> SmallVec<[InputLink; 1]> {
        // A one way linked input means that when setting the output of this circuit, it gets
        // immediately copied
        smallvec![InputLink::new(true, u15!(0), u15!(1))]
    }
}
