use std::fs;
use cgmath::{Euler, One, Quaternion, Deg, Rotation3};
use blotter_lib::fixed::{Fixed, FixedVec3};
use blotter_lib::{CheeseUtilWorld, ComponentHandle, Pin, VanillaWorld};
use blotter_lib::components::cheese_util::display::{SevenSegment, SevenSegmentSize};
use blotter_lib::WorldType::World;
use blotter_lib::components::cheese_util::utility::{BinaryTOBCDSize, BinaryToBCD};
use blotter_lib::components::circuitry::DLatch;
use blotter_lib::PinType::{Input, Output};

static SAVE_PATH: &'static str = "C:\\Program Files (x86)\\Steam\\steamapps\\common\\Logic World\\saves\\Test World\\data.logicworld";

//noinspection RsTraitObligations
fn main() {
    let mut vw = CheeseUtilWorld::new(World);

    let up = Quaternion::from_angle_z(Deg(180.0));
    let forwards = Quaternion::from(Euler::new(Deg(0.0), Deg(180.0), Deg(180.0)));

    let mut n = 245353235;
    let mut x = CheeseUtilWorld::CELL_OFFSET;
    let z = CheeseUtilWorld::CELL_OFFSET;

    let bcd_x = CheeseUtilWorld::CELL_OFFSET + CheeseUtilWorld::cell_edge_to_global(4);
    let bcd_z = CheeseUtilWorld::CELL_OFFSET + CheeseUtilWorld::cell_edge_to_global(5);

    let bcd_handle = vw.place(BinaryToBCD::new(BinaryTOBCDSize::ThirtyTwoBit), ComponentHandle::ROOT, FixedVec3 {
        x: bcd_x,
        y: Fixed(0),
        z: bcd_z,
    }, up);

    let digits = BinaryToBCD::digits_from_bits(32);

    let mut idx = 0;
    while n > 0 {
        let bit = n & 1 == 1;
        let pos = FixedVec3 {
            x,
            y: Fixed(0),
            z
        };
        x = x + VanillaWorld::GLOBAL_SCALE;
        let handle = vw.place(DLatch(bit), ComponentHandle::ROOT, pos, up);
        vw.connect(handle, Pin::create(Output, 0), bcd_handle, Pin::create(Input, idx));
        idx += 1;
        n >>= 1;
    }

    let mut display_z = CheeseUtilWorld::CELL_OFFSET + CheeseUtilWorld::cell_edge_to_global(10);
    for n in 0..digits {
        let display_x = CheeseUtilWorld::cell_edge_to_global(n as i32) + CheeseUtilWorld::CELL_OFFSET;
        let pos = FixedVec3 {
            x: display_x,
            y: Fixed(0),
            z: display_z
        };
        let display_handle = vw.place(SevenSegment::new(SevenSegmentSize::OneByTwo, true), ComponentHandle::ROOT, pos, forwards);
        vw.connect(bcd_handle, Pin::create(Output, n*4 + 0), display_handle, Pin::create(Input, 0));
        vw.connect(bcd_handle, Pin::create(Output, n*4 + 1), display_handle, Pin::create(Input, 1));
        vw.connect(bcd_handle, Pin::create(Output, n*4 + 2), display_handle, Pin::create(Input, 2));
        vw.connect(bcd_handle, Pin::create(Output, n*4 + 3), display_handle, Pin::create(Input, 3));
    }

    let built = vw.build::<Vec<u8>>();
    fs::write(SAVE_PATH, built).unwrap();
}