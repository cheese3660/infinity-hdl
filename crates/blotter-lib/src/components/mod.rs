use crate::{component_store, data_types::Version};
use bit_struct::u15;
use smallbitvec::SmallBitVec;
use smallvec::SmallVec;

pub mod cheese_util;
pub mod circuitry;
pub mod input;
pub mod miscellaneous;
pub mod output;
pub mod store;

bit_struct::bit_struct! {
    struct InputLink(u32)
    {
        one_way: bool,
        from: u15,
        to: u15
    }
}

pub trait ComponentInterface {
    fn num_inputs(&self) -> u16;
    fn num_outputs(&self) -> u16;

    fn id(&self) -> &'static str;

    fn custom_data(&self) -> SmallVec<[u8; 16]> {
        Default::default()
    }

    fn initial_state(&self, input_state: SmallBitVec) -> SmallBitVec;

    fn linked_inputs(&self) -> SmallVec<[InputLink; 1]> {
        Default::default()
    }

    fn mod_info(&self) -> Option<(&'static str, Version)> {
        None
    }
}

component_store! {
    pub struct VanillaStore<VanillaComponent> {
        stateless {
            Inverter(circuitry::Inverter),
            XorGate(circuitry::XorGate),
            Randomizer(circuitry::Randomizer),
            Buffer(circuitry::Buffer),
            FastBuffer(circuitry::FastBuffer),
            Relay(circuitry::Relay),

            Peg(miscellaneous::Peg),
            ThroughPeg(miscellaneous::ThroughPeg),
            Socket(miscellaneous::Socket),
            ChubbySocket(miscellaneous::ChubbySocket),
            ThroughSocket(miscellaneous::ThroughSocket),
            ChubbyThroughSocket(miscellaneous::ChubbyThroughSocket),

        }
        stateful {
            Switch(input::Switch),
            PanelSwitch(input::PanelSwitch),
            Button(input::Button),
            PanelButton(input::PanelButton),
            Key(input::Key),
            PanelKey(input::PanelKey),

            // Stateful as it has an input count
            AndGate(circuitry::AndGate),
            Delayer(circuitry::Delayer),
            DLatch(circuitry::DLatch),

            StandingDisplay(output::StandingDisplay),
            PanelDisplay(output::PanelDisplay),
            Singer(output::Singer),
            Drum(output::Drum),

            CircuitBoard(miscellaneous::CircuitBoard),
            Mount(miscellaneous::Mount),
            Label(miscellaneous::Label),
        }
    }
    pub struct CheeseUtilStore<CheeseUtilComponent> {
        stateless {
            Inverter(circuitry::Inverter),
            XorGate(circuitry::XorGate),
            Randomizer(circuitry::Randomizer),
            Buffer(circuitry::Buffer),
            FastBuffer(circuitry::FastBuffer),
            Relay(circuitry::Relay),

            Peg(miscellaneous::Peg),
            ThroughPeg(miscellaneous::ThroughPeg),
            Socket(miscellaneous::Socket),
            ChubbySocket(miscellaneous::ChubbySocket),
            ThroughSocket(miscellaneous::ThroughSocket),
            ChubbyThroughSocket(miscellaneous::ChubbyThroughSocket),

            KeyboardDecoder(cheese_util::input::KeyboardDecoder),
        }
        stateful {
            Switch(input::Switch),
            PanelSwitch(input::PanelSwitch),
            Button(input::Button),
            PanelButton(input::PanelButton),
            Key(input::Key),
            PanelKey(input::PanelKey),

            // Stateful as it has an input count
            AndGate(circuitry::AndGate),
            Delayer(circuitry::Delayer),
            DLatch(circuitry::DLatch),

            StandingDisplay(output::StandingDisplay),
            PanelDisplay(output::PanelDisplay),
            Singer(output::Singer),
            Drum(output::Drum),

            CircuitBoard(miscellaneous::CircuitBoard),
            Mount(miscellaneous::Mount),
            Label(miscellaneous::Label),

            SevenSegment(cheese_util::display::SevenSegment),
            ResizeableSevenSegment(cheese_util::display::ResizeableSevenSegment),
            TextDisplay(cheese_util::display::TextDisplay),
            BinaryToBCD(cheese_util::utility::BinaryToBCD),
            OneBitRam(cheese_util::memory::OneBitRam),
            FourBitRam(cheese_util::memory::FourBitRam),
            EightBitRam(cheese_util::memory::EightBitRam),
            SixteenBitRam(cheese_util::memory::SixteenBitRam),
            ResizeableRam(cheese_util::memory::ResizeableRam),
            DualPortRam(cheese_util::memory::DualPortRam),
        }
    }
}
