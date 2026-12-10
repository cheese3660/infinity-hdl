use smallbitvec::SmallBitVec;
use crate::components::ComponentInterface;

pub enum BinaryTOBCDSize {
    FourBit,
    EightBit,
    SixteenBit,
    ThirtyTwoBit,
}

pub struct BinaryToBCD {
    size: BinaryTOBCDSize,
}

impl BinaryToBCD {
    pub fn new(size: BinaryTOBCDSize) -> BinaryToBCD {
        BinaryToBCD { size }
    }

    pub fn digits_from_bits(bits: u16) -> u16 {
        let mut max_num = (1u64 << bits) - 1;
        let mut num_digits = 0;
        while max_num > 0 {
            num_digits += 1;
            max_num /= 10;
        }
        num_digits
    }
}

impl ComponentInterface for BinaryToBCD {
    fn num_inputs(&self) -> u16 {
        match self.size {
            BinaryTOBCDSize::FourBit => 4,
            BinaryTOBCDSize::EightBit => 8,
            BinaryTOBCDSize::SixteenBit => 16,
            BinaryTOBCDSize::ThirtyTwoBit => 32
        }
    }


    fn num_outputs(&self) -> u16 {
        Self::digits_from_bits(self.num_inputs()) * 4
    }

    fn id(&self) -> &'static str {
        match self.size {
            BinaryTOBCDSize::FourBit => "CheeseUtilMod.BCD4",
            BinaryTOBCDSize::EightBit => "CheeseUtilMod.BCD8",
            BinaryTOBCDSize::SixteenBit => "CheeseUtilMod.BCD16",
            BinaryTOBCDSize::ThirtyTwoBit => "CheeseUtilMod.BCD32",
        }
    }

    fn initial_state(&self, input_state: SmallBitVec) -> SmallBitVec {
        let digits = BinaryToBCD::digits_from_bits(self.num_inputs()) as usize;
        let mut val = 0;
        for i in 0..digits {
            if input_state[i] {
                val |= 1 << i;
            }
        }

        let mut output = SmallBitVec::from_elem(digits * 4, false);

        let mut digit = 0usize;

        while val > 0 {
            let mut bc = val % 10;

            output.set(digit * 4, bc & 1 == 1);
            bc >>= 1;
            output.set(digit * 4 + 1, bc & 1 == 1);
            bc >>= 1;
            output.set(digit * 4 + 2, bc & 1 == 1);
            bc >>= 1;
            output.set(digit * 4 + 3, bc & 1 == 1);

            val /= 10
        }

        output
    }
}