use smallbitvec::SmallBitVec;
use std::fmt::{Display, Formatter};

pub struct BitString {
    pub bits: SmallBitVec,
    pub dont_care: SmallBitVec
}

impl BitString {
    pub fn from_binary(bin: &str) -> BitString {
        let mut bits = SmallBitVec::new();
        let mut dont_care = SmallBitVec::new();
        for ch in bin.chars().filter(|x| *x != '_').rev() {
            bits.push(ch == '1');
            dont_care.push(ch == 'x');
        }
        BitString { bits, dont_care }
    }

    pub fn from_octal(oct: &str) -> BitString {
        let mut bits = SmallBitVec::new();
        let mut dont_care = SmallBitVec::new();
        for ch in oct.chars().filter(|x| *x != '_').rev() {
            if ch == 'x' {
                bits.push(false);
                bits.push(false);
                bits.push(false);
                dont_care.push(true);
                dont_care.push(true);
                dont_care.push(true);
            } else {
                let mut num = ch.to_digit(8).unwrap();
                for i in 0..3 {
                    dont_care.push(false);
                    bits.push(num & 1 == 1);
                    num >>= 1;
                }
            }
        }
        BitString { bits, dont_care }
    }

    pub fn from_hex(oct: &str) -> BitString {
        let mut bits = SmallBitVec::new();
        let mut dont_care = SmallBitVec::new();
        for ch in oct.chars().filter(|x| *x != '_').rev() {
            if ch == 'x' {
                bits.push(false);
                bits.push(false);
                bits.push(false);
                bits.push(false);
                dont_care.push(true);
                dont_care.push(true);
                dont_care.push(true);
                dont_care.push(true);
            } else {
                let mut num = ch.to_digit(16).unwrap();
                for i in 0..4 {
                    dont_care.push(false);
                    bits.push(num & 1 == 1);
                    num >>= 1;
                }
            }
        }
        BitString { bits, dont_care }
    }
}

impl Display for BitString {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        for i in (0..self.bits.len()).rev() {
            if self.dont_care[i] {
                write!(f, "x")?;
            } else {
                write!(f, "{}", if self.bits[i] { 1 } else { 0 })?;
            }
        }
        Ok(())
    }
}
