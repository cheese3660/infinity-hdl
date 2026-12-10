use itertools::Itertools;
use smallbitvec::SmallBitVec;
use smallvec::SmallVec;
use crate::components::cheese_util::{compress_data, CHEESE_UTIL_VERSION};
use crate::components::ComponentInterface;
use crate::custom_data_builder::CustomDataBuilder;
use crate::data_types::Version;
use crate::Pin;
use crate::PinType::Input;

#[derive(Debug,Copy,Clone,PartialEq,Eq,Hash)]
pub enum FixedAddressSize {
    FourBitAddress,
    EightBitAddress,
    SixteenBitAddress,
}

impl FixedAddressSize {
    pub fn length(self) -> usize {
        match self {
            FixedAddressSize::FourBitAddress => 16,
            FixedAddressSize::EightBitAddress => 256,
            FixedAddressSize::SixteenBitAddress => 65536,
        }
    }

    pub fn count(self) -> u16 {
        match self {
            FixedAddressSize::FourBitAddress => 4,
            FixedAddressSize::EightBitAddress => 8,
            FixedAddressSize::SixteenBitAddress => 16,
        }
    }
}

pub struct OneBitRam {
    address_size: FixedAddressSize,
    buffer: SmallBitVec,
}

impl OneBitRam {
    pub const READ: Pin = Pin::create(Input, 0);
    pub const WRITE: Pin = Pin::create(Input, 1);
    pub const SELECT_FOR_LOAD: Pin = Pin::create(Input, 2);
    pub const DATA: Pin = Pin::create(Input, 3);

    pub fn new(address_size: FixedAddressSize) -> OneBitRam {
        OneBitRam {
            address_size,
            buffer: SmallBitVec::new()
        }
    }

    pub fn new_with_data(address_size: FixedAddressSize, data: impl IntoIterator<Item = bool>) -> OneBitRam {
        let mut result = Self::new(address_size);
        result.set_all(0, data);
        result
    }

    pub fn set(&mut self, address: usize, bit: bool) {
        assert!(address < self.address_size.length());
        if address >= self.buffer.len() {
            if !bit {
                return;
            }
            self.buffer.resize(address + 1, false);
        }
        self.buffer.set(address, bit);
    }

    pub fn set_all(&mut self, offset: usize, bits: impl IntoIterator<Item = bool>) {
        for (idx, x) in bits.into_iter().enumerate() {
            self.set(offset + idx, x)
        }
    }

    pub fn get(&self, address: usize) -> bool {
        assert!(address < self.address_size.length());
        self.buffer.get(address).unwrap_or(false)
    }

    pub fn addr_pin(&self, pin: u16) -> Pin {
        assert!(pin < self.address_size.count());
        Pin::create(Input, pin+4)
    }
}

impl ComponentInterface for OneBitRam {
    fn num_inputs(&self) -> u16 {
        4 + self.address_size.count()
    }

    fn num_outputs(&self) -> u16 {
        1
    }

    fn id(&self) -> &'static str {
        match self.address_size {
            FixedAddressSize::FourBitAddress => "CheeseUtilMod.Ram4aX1b",
            FixedAddressSize::EightBitAddress => "CheeseUtilMod.Ram8aX1b",
            FixedAddressSize::SixteenBitAddress => "CheeseUtilMod.Ram16aX1b",
        }
    }

    fn custom_data(&self) -> SmallVec<[u8; 16]> {
        /* Now we have to compress our data */
        let mut bytes = vec![0u8; self.buffer.len().div_ceil(8)];
        for (i, bit) in self.buffer.iter().enumerate() {
            if bit {
                bytes[i/8] |= 1 << (i % 8)
            }
        }
        CustomDataBuilder::default()
            .with("ClientIncomingData",0i32)
            .with("State", 0u8)
            .with("Data",
                  compress_data(bytes.as_slice()).unwrap())
            .build()
    }

    fn initial_state(&self, input_state: SmallBitVec) -> SmallBitVec {
        if !Self::READ.get(&input_state) {
            return SmallBitVec::from_elem(1, false);
        }

        let mut address = 0;
        for i in 0..self.address_size.count() {
            if self.addr_pin(i).get(&input_state) {
                address |= 1 << i;
            }
        }

        SmallBitVec::from_elem(1, self.get(address))
    }

    fn mod_info(&self) -> Option<(&'static str, Version)> {
        CHEESE_UTIL_VERSION
    }
}

pub struct FourBitRam {
    address_size: FixedAddressSize,
    buffer: Vec<u8>
}

impl FourBitRam {
    pub const READ: Pin = Pin::create(Input, 0);
    pub const WRITE: Pin = Pin::create(Input, 1);
    pub const SELECT_FOR_LOAD: Pin = Pin::create(Input, 2);
    pub const fn data_pin(pin: u16) -> Pin {
        assert!(pin < 4);
        Pin::create(Input, pin + 3)
    }

    pub fn new(address_size: FixedAddressSize) -> FourBitRam {
        FourBitRam {
            address_size,
            buffer: Vec::new()
        }
    }

    pub fn new_with_data(address_size: FixedAddressSize, data: impl IntoIterator<Item = u8>) -> FourBitRam {
        let mut result = Self::new(address_size);
        result.set_all(0, data);
        result
    }

    pub fn set(&mut self, address: usize, value: u8) {
        assert!(address < self.address_size.length());
        assert!(value < 16);

        let true_address = address.div_ceil(2);
        if true_address >= self.buffer.len() {
            if value == 0 {
                return;
            }
            self.buffer.resize(true_address+1,0);
        }
        if address & 1 == 0 {
            self.buffer[true_address] &= 0b11110000;
            self.buffer[true_address] |= value;
        }
        else {
            self.buffer[true_address] &= 0b00001111;
            self.buffer[true_address] |= value << 4;
        }
    }

    pub fn set_all(&mut self, offset: usize, words: impl IntoIterator<Item = u8>) {
        for (idx, x) in words.into_iter().enumerate() {
            self.set(offset + idx, x)
        }
    }

    pub fn get(&self, address: usize) -> u8 {
        assert!(address < self.address_size.length());
        let true_address = address.div_ceil(2);
        if true_address >= self.buffer.len() {
            return 0;
        }
        let v = self.buffer[true_address];
        if address & 1 == 0 {
            v & 0b00001111
        } else {
            v >> 4
        }
    }

    pub fn addr_pin(&self, pin: u16) -> Pin {
        assert!(pin < self.address_size.count());
        Pin::create(Input, pin+7)
    }
}

impl ComponentInterface for FourBitRam {
    fn num_inputs(&self) -> u16 {
        7 + self.address_size.count()
    }

    fn num_outputs(&self) -> u16 {
        4
    }

    fn id(&self) -> &'static str {
        match self.address_size {
            FixedAddressSize::FourBitAddress => "CheeseUtilMod.Ram4aX4b",
            FixedAddressSize::EightBitAddress => "CheeseUtilMod.Ram8aX4b",
            FixedAddressSize::SixteenBitAddress => "CheeseUtilMod.Ram16aX4b",
        }
    }

    fn custom_data(&self) -> SmallVec<[u8; 16]> {
        CustomDataBuilder::default()
            .with("ClientIncomingData",0i32)
            .with("State", 0u8)
            .with("Data",
                  compress_data(self.buffer.as_slice()).unwrap())
            .build()
    }

    fn initial_state(&self, input_state: SmallBitVec) -> SmallBitVec {
        if !Self::READ.get(&input_state) {
            return SmallBitVec::from_elem(4, false);
        }
        let mut address = 0;
        for i in 0..self.address_size.count() {
            if self.addr_pin(i).get(&input_state) {
                address |= 1 << i;
            }
        }

        let mut value = self.get(address);
        let mut result = SmallBitVec::new();
        for _ in 0..4 {
            result.push(value & 1 == 0);
            value >>= 1;
        }
        result
    }

    fn mod_info(&self) -> Option<(&'static str, Version)> {
        CHEESE_UTIL_VERSION
    }
}


pub struct EightBitRam {
    address_size: FixedAddressSize,
    buffer: Vec<u8>
}

impl EightBitRam {
    pub const READ: Pin = Pin::create(Input, 0);
    pub const WRITE: Pin = Pin::create(Input, 1);
    pub const SELECT_FOR_LOAD: Pin = Pin::create(Input, 2);
    pub const fn data_pin(pin: u16) -> Pin {
        assert!(pin < 8);
        Pin::create(Input, pin + 3)
    }

    pub fn new(address_size: FixedAddressSize) -> EightBitRam {
        EightBitRam {
            address_size,
            buffer: Vec::new()
        }
    }
    pub fn new_with_data(address_size: FixedAddressSize, data: impl IntoIterator<Item = u8>) -> EightBitRam {

        let mut result = Self::new(address_size);
        result.set_all(0, data);
        result
    }


    pub fn set(&mut self, address: usize, value: u8) {
        assert!(address < self.address_size.length());
        if address >= self.buffer.len() {
            if value == 0 {
                return;
            }
            self.buffer.resize(address+1, 0);
        }
        self.buffer[address] = value;
    }

    pub fn set_all(&mut self, offset: usize, data: impl IntoIterator<Item = u8>) {
        for (o, i) in data.into_iter().enumerate() {
            self.set(offset + o,i);
        }
    }

    pub fn get(&self, address: usize) -> u8 {
        assert!(address < self.address_size.length());
        if address < self.buffer.len() {
            self.buffer[address]
        } else {
            0
        }
    }

    pub fn addr_pin(&self, pin: u16) -> Pin {
        assert!(pin < self.address_size.count());
        Pin::create(Input, pin + 11)
    }
}

impl ComponentInterface for EightBitRam {
    fn num_inputs(&self) -> u16 {
        11 + self.address_size.count()
    }

    fn num_outputs(&self) -> u16 {
        8
    }

    fn id(&self) -> &'static str {
        match self.address_size {
            FixedAddressSize::FourBitAddress => "CheeseUtilMod.Ram4aX8b",
            FixedAddressSize::EightBitAddress => "CheeseUtilMod.Ram8aX8b",
            FixedAddressSize::SixteenBitAddress => "CheeseUtilMod.Ram16aX8b",
        }
    }

    fn custom_data(&self) -> SmallVec<[u8; 16]> {
        CustomDataBuilder::default()
            .with("ClientIncomingData",0i32)
            .with("State", 0u8)
            .with("Data",
                  compress_data(self.buffer.as_slice()).unwrap())
            .build()
    }

    fn initial_state(&self, input_state: SmallBitVec) -> SmallBitVec {
        if !Self::READ.get(&input_state) {
            return SmallBitVec::from_elem(8, false);
        }

        let mut address = 0;
        for i in 0..self.address_size.count() {
            if self.addr_pin(i).get(&input_state) {
                address |= 1 << i;
            }
        }
        let mut value = self.get(address);
        let mut result = SmallBitVec::new();
        for _ in 0..8 {
            result.push(value & 1 == 0);
            value >>= 1;
        }
        result
    }

    fn mod_info(&self) -> Option<(&'static str, Version)> {
        CHEESE_UTIL_VERSION
    }
}

pub struct SixteenBitRam {
    address_size: FixedAddressSize,
    buffer: Vec<u16>
}


impl SixteenBitRam {
    pub const READ: Pin = Pin::create(Input, 0);
    pub const WRITE: Pin = Pin::create(Input, 1);
    pub const SELECT_FOR_LOAD: Pin = Pin::create(Input, 2);
    pub const fn data_pin(pin: u16) -> Pin {
        assert!(pin < 16);
        Pin::create(Input, pin + 3)
    }

    pub fn new(address_size: FixedAddressSize) -> SixteenBitRam {
        SixteenBitRam {
            address_size,
            buffer: Vec::new()
        }
    }
    pub fn new_with_data(address_size: FixedAddressSize, data: impl IntoIterator<Item = u16>) -> SixteenBitRam {
        let mut result = Self::new(address_size);
        result.set_all(0, data);
        result
    }


    pub fn set(&mut self, address: usize, value: u16) {
        assert!(address < self.address_size.length());
        if address >= self.buffer.len() {
            if value == 0 {
                return;
            }
            self.buffer.resize(address+1, 0);
        }
        self.buffer[address] = value;
    }

    pub fn set_all(&mut self, offset: usize, data: impl IntoIterator<Item = u16>) {
        for (o, i) in data.into_iter().enumerate() {
            self.set(offset + o,i);
        }
    }

    pub fn get(&self, address: usize) -> u16 {
        assert!(address < self.address_size.length());
        if address < self.buffer.len() {
            self.buffer[address]
        } else {
            0
        }
    }

    pub fn addr_pin(&self, pin: u16) -> Pin {
        assert!(pin < self.address_size.count());
        Pin::create(Input, pin + 19)
    }
}

impl ComponentInterface for SixteenBitRam {
    fn num_inputs(&self) -> u16 {
        11 + self.address_size.count()
    }

    fn num_outputs(&self) -> u16 {
        8
    }

    fn id(&self) -> &'static str {
        match self.address_size {
            FixedAddressSize::FourBitAddress => "CheeseUtilMod.Ram4aX16b",
            FixedAddressSize::EightBitAddress => "CheeseUtilMod.Ram8aX16b",
            FixedAddressSize::SixteenBitAddress => "CheeseUtilMod.Ram16aX16b",
        }
    }

    fn custom_data(&self) -> SmallVec<[u8; 16]> {
        let split_buffer = self.buffer.iter().flat_map(|x| x.to_le_bytes() ).collect::<Vec<_>>();
        CustomDataBuilder::default()
            .with("ClientIncomingData",0i32)
            .with("State", 0u8)
            .with("Data",
                  compress_data(split_buffer.as_slice()).unwrap())
            .build()
    }

    fn initial_state(&self, input_state: SmallBitVec) -> SmallBitVec {
        if !Self::READ.get(&input_state) {
            return SmallBitVec::from_elem(16, false);
        }

        let mut address = 0;
        for i in 0..self.address_size.count() {
            if self.addr_pin(i).get(&input_state) {
                address |= 1 << i;
            }
        }
        let mut value = self.get(address);
        let mut result = SmallBitVec::new();
        for _ in 0..16 {
            result.push(value & 1 == 0);
            value >>= 1;
        }
        result
    }

    fn mod_info(&self) -> Option<(&'static str, Version)> {
        CHEESE_UTIL_VERSION
    }
}

pub struct ResizeableRam {
    data_bits: u16,
    addr_bits: u16,
    buffer: Vec<u8>
}

impl ResizeableRam {
    pub const READ: Pin = Pin::create(Input, 0);
    pub const WRITE: Pin = Pin::create(Input, 1);
    pub const SELECT_FOR_LOAD: Pin = Pin::create(Input, 2);

    pub fn new(data_bits: u16, addr_bits: u16) -> ResizeableRam {
        assert!(data_bits <= 64);
        assert!(addr_bits <= 32);
        ResizeableRam {
            data_bits,
            addr_bits,
            buffer: Vec::new()
        }
    }

    pub fn new_with_data(data_bits: u16, addr_bits: u16, data: impl IntoIterator<Item = u64>) -> ResizeableRam {
        let mut result = Self::new(data_bits, addr_bits);
        result.set_all(0, data);
        result
    }

    fn byte_width(&self) -> usize {
        self.data_bits.div_ceil(8) as usize
    }

    pub fn set(&mut self, address: usize, mut value: u64) {
        assert!(address < 1 << self.addr_bits);
        assert!(self.data_bits == 64 || (value < 1 << self.data_bits));


        let bw = self.byte_width();
        let true_addr = address * bw;

        if true_addr >= self.buffer.len() {
            if value == 0 {
                return;
            }
            self.buffer.resize(address+bw, 0);
        }

        for i in 0..bw {
            self.buffer[true_addr + i] = (value & 0xff) as u8;
            value >>= 8;
        }
    }

    pub fn set_all(&mut self, offset: usize, data: impl IntoIterator<Item = u64>) {
        for (o, i) in data.into_iter().enumerate() {
            self.set(offset + o,i);
        }
    }

    pub fn get(&self, address: usize) -> usize {
        let bw = self.byte_width();
        let true_addr = address * bw;
        let mut result = 0usize;
        for i in 0..bw {
            if true_addr + i >= self.buffer.len() {
                break;
            }

            result |= (self.buffer[true_addr + i] as usize) << (8 * i);
        }
        result
    }

    pub fn data_pin(&self, pin: u16) -> Pin {
        assert!(pin < self.data_bits);
        Pin::create(Input, pin+3)
    }

    pub fn addr_pin(&self, pin: u16) -> Pin {
        assert!(pin < self.addr_bits);
        Pin::create(Input, pin+3+self.data_bits)
    }
}

impl ComponentInterface for ResizeableRam {
    fn num_inputs(&self) -> u16 {
        3+self.data_bits+self.addr_bits
    }

    fn num_outputs(&self) -> u16 {
        self.data_bits
    }

    fn id(&self) -> &'static str {
        "CheeseUtilMod.RamResizable"
    }

    fn custom_data(&self) -> SmallVec<[u8; 16]> {
        CustomDataBuilder::default()
            .with("ClientIncomingData",0i32)
            .with("State", 0u8)
            .with("Data",
                  compress_data(self.buffer.as_slice()).unwrap())
            .build()
    }

    fn initial_state(&self, input_state: SmallBitVec) -> SmallBitVec {
        if !Self::READ.get(&input_state) {
            return SmallBitVec::from_elem(self.data_bits as usize, false);
        }

        let mut result = SmallBitVec::new();

        let mut address = 0;
        for i in 0..self.addr_bits {
            if self.addr_pin(i).get(&input_state) {
                address |= 1 << i;
            }
        }

        let mut value = self.get(address);

        for i in 0..self.data_bits {
            result.push(value & 1 == 0);
            value >>= 1;
        }
        result
    }

    fn mod_info(&self) -> Option<(&'static str, Version)> {
        CHEESE_UTIL_VERSION
    }
}



pub struct DualPortRam {
    data_bits: u16,
    addr_bits: u16,
    buffer: Vec<u8>
}

impl DualPortRam {
    pub const SELECT_FOR_LOAD: Pin = Pin::create(Input, 0);
    pub const A_READ: Pin = Pin::create(Input, 1);
    pub const A_WRITE: Pin = Pin::create(Input, 2);
    pub const B_READ: Pin = Pin::create(Input, 3);
    pub const B_WRITE: Pin = Pin::create(Input, 4);

    pub fn new(data_bits: u16, addr_bits: u16) -> DualPortRam {
        assert!(data_bits <= 64);
        assert!(addr_bits <= 32);
        DualPortRam {
            data_bits,
            addr_bits,
            buffer: Vec::new()
        }
    }

    pub fn new_with_data(data_bits: u16, addr_bits: u16, data: impl IntoIterator<Item = u64>) -> DualPortRam {
        let mut result = Self::new(data_bits, addr_bits);
        result.set_all(0, data);
        result
    }

    fn byte_width(&self) -> usize {
        self.data_bits.div_ceil(8) as usize
    }

    pub fn set(&mut self, address: usize, mut value: u64) {
        assert!(address < 1 << self.addr_bits);
        assert!(self.data_bits == 64 || (value < 1 << self.data_bits));


        let bw = self.byte_width();
        let true_addr = address * bw;

        if true_addr >= self.buffer.len() {
            if value == 0 {
                return;
            }
            self.buffer.resize(address+bw, 0);
        }

        for i in 0..bw {
            self.buffer[true_addr + i] = (value & 0xff) as u8;
            value >>= 8;
        }
    }

    pub fn set_all(&mut self, offset: usize, data: impl IntoIterator<Item = u64>) {
        for (o, i) in data.into_iter().enumerate() {
            self.set(offset + o,i);
        }
    }

    pub fn get(&self, address: usize) -> usize {
        let bw = self.byte_width();
        let true_addr = address * bw;
        let mut result = 0usize;
        for i in 0..bw {
            if true_addr + i >= self.buffer.len() {
                break;
            }

            result |= (self.buffer[true_addr + i] as usize) << (8 * i);
        }
        result
    }

    pub fn data_pin_a(&self, pin: u16) -> Pin {
        assert!(pin < self.data_bits);
        Pin::create(Input, pin+5+self.addr_bits+self.addr_bits)
    }

    pub fn addr_pin_a(&self, pin: u16) -> Pin {
        assert!(pin < self.addr_bits);
        Pin::create(Input, pin+5)
    }

    pub fn data_pin_b(&self, pin: u16) -> Pin {
        assert!(pin < self.data_bits);
        Pin::create(Input, pin+5+self.addr_bits+self.addr_bits+self.data_bits)
    }
    pub fn addr_pin_b(&self, pin: u16) -> Pin {
        assert!(pin < self.addr_bits);
        Pin::create(Input, pin+5+self.addr_bits)
    }
}

impl ComponentInterface for DualPortRam {
    fn num_inputs(&self) -> u16 {
        5+self.data_bits+self.data_bits+self.addr_bits+self.addr_bits
    }

    fn num_outputs(&self) -> u16 {
        self.data_bits
    }

    fn id(&self) -> &'static str {
        "CheeseUtilMod.DualPortRamResizable"
    }

    fn custom_data(&self) -> SmallVec<[u8; 16]> {
        CustomDataBuilder::default()
            .with("ClientIncomingData",0i32)
            .with("State", 0u8)
            .with("Data",
                  compress_data(self.buffer.as_slice()).unwrap())
            .build()
    }

    fn initial_state(&self, input_state: SmallBitVec) -> SmallBitVec {

        let mut result_a = 0;
        let mut result_b = 0;

        if Self::A_READ.get(&input_state) {
            let mut address = 0;
            for i in 0..self.addr_bits {
                if self.addr_pin_a(i).get(&input_state) {
                    address |= 1 << i;
                }
            }
            result_a = self.get(address);
        }

        if Self::B_READ.get(&input_state) {
            let mut address = 0;
            for i in 0..self.addr_bits {
                if self.addr_pin_a(i).get(&input_state) {
                    address |= 1 << i;
                }
            }
            result_b = self.get(address);
        }

        let mut result = SmallBitVec::new();

        for _ in 0..self.data_bits {
            result.push(result_a & 1 == 0);
            result_a >>= 1;
        }
        for _ in 0..self.data_bits {
            result.push(result_b & 1 == 0);
            result_b >>= 1;
        }

        result
    }

    fn mod_info(&self) -> Option<(&'static str, Version)> {
        CHEESE_UTIL_VERSION
    }
}