use bumpalo::Bump;
use std::ops::{Index, Range};

#[derive(Debug, Clone, Copy)]
pub struct BitString<'alloc> {
    len: usize,
    dont_care: &'alloc [usize],
    bits: &'alloc [usize]
}

impl<'alloc> BitString<'alloc> {
    pub fn from_binary(bin: impl AsRef<str>, alloc: &'alloc Bump) -> Self {
        let r = bin.as_ref();
        let bit_count = r.chars().filter(|&c| c != '_').count();
        let len = bit_count.div_ceil(usize::BITS as usize);
        let mut bits = alloc.alloc_slice_fill_copy(len, 0usize);
        let mut dont_care = alloc.alloc_slice_fill_copy(len, 0usize);

        let mut current_bits = 0usize;
        let mut current_dc = 0usize;
        let mut shift = 0u32;
        let mut index = 0usize;

        for ch in r.chars().rev().filter(|&c| c != '_') {
            match ch {
                '1' => {
                    current_bits |= 1 << shift;
                }
                '0' => {}
                'x' | 'X' => {
                    current_dc |= 1 << shift;
                }
                _ => {
                    panic!("Invalid binary character '{ch}'");
                }
            }

            shift += 1;
            if shift == usize::BITS {
                shift = 0;
                bits[index] = current_bits;
                dont_care[index] = current_dc;
                index += 1;
                current_bits = 0;
                current_dc = 0;
            }
        }

        if current_bits != 0 {
            bits[index] = current_bits;
        }

        if current_dc != 0 {
            dont_care[index] = current_dc;
        }

        Self {
            len: bit_count,
            bits,
            dont_care
        }
    }

    pub fn from_octal(octal: impl AsRef<str>, alloc: &'alloc Bump) -> Self {
        let r = octal.as_ref();
        let bit_count = r.chars().filter(|&c| c != '_').count() * 3;
        let len = bit_count.div_ceil(usize::BITS as usize);

        let mut bits = alloc.alloc_slice_fill_copy(len, 0usize);
        let mut dont_care = alloc.alloc_slice_fill_copy(len, 0usize);

        let mut current_bits = 0usize;
        let mut current_dc = 0usize;
        let mut shift = 0u32;
        let mut index = 0usize;

        for ch in r.chars().rev().filter(|&c| c != '_') {
            let (val, is_dc) = if ch == 'x' || ch == 'X' {
                (0b111usize, true)
            } else if let Some(d) = ch.to_digit(8) {
                (d as usize, false)
            } else {
                panic!("Invalid octal character: '{ch}'");
            };

            let target = if is_dc {
                &mut current_dc
            } else {
                &mut current_bits
            };
            *target |= val << shift;

            shift += 3;
            if shift >= usize::BITS {
                bits[index] = current_bits;
                dont_care[index] = current_dc;
                index += 1;

                shift -= usize::BITS;
                current_bits = 0;
                current_dc = 0;

                if shift > 0 {
                    let spilled = val >> (3 - shift);
                    if is_dc {
                        current_dc = spilled;
                    } else {
                        current_bits = spilled;
                    }
                }
            }
        }

        if current_bits != 0 {
            bits[index] = current_bits;
        }

        if current_dc != 0 {
            dont_care[index] = current_dc;
        }

        Self {
            len: bit_count,
            bits,
            dont_care
        }
    }

    pub fn from_hex(hex: impl AsRef<str>, alloc: &'alloc Bump) -> Self {
        let r = hex.as_ref();
        let bit_count = r.chars().filter(|&c| c != '_').count() * 4;
        let len = bit_count.div_ceil(usize::BITS as usize);
        let mut bits = alloc.alloc_slice_fill_copy(len, 0usize);
        let mut dont_care = alloc.alloc_slice_fill_copy(len, 0usize);

        let mut current_bits = 0usize;
        let mut current_dc = 0usize;
        let mut shift = 0u32;
        let mut index = 0usize;

        for ch in r.chars().rev().filter(|&c| c != '_') {
            if ch == 'x' || ch == 'X' {
                current_dc |= 0xF << shift;
            } else if let Some(d) = ch.to_digit(16) {
                current_dc |= (d as usize) << shift;
            } else {
                panic!("Invalid hex character: '{ch}'");
            }
            shift += 4;
            if shift == usize::BITS {
                shift = 0;
                bits[index] = current_bits;
                dont_care[index] = current_dc;
                index += 1;
                current_bits = 0;
                current_dc = 0;
            }
        }

        if current_bits != 0 {
            bits[index] = current_bits;
        }

        if current_dc != 0 {
            dont_care[index] = current_dc;
        }

        Self {
            len: bit_count,
            bits,
            dont_care
        }
    }

    pub fn dont_care(len: usize, alloc: &'alloc Bump) -> Self {
        Self {
            len,
            bits: alloc.alloc_slice_fill_copy(len.div_ceil(usize::BITS as usize), 0usize),
            dont_care: alloc.alloc_slice_fill_copy(len.div_ceil(usize::BITS as usize), usize::MAX)
        }
    }

    pub fn zero(len: usize, alloc: &'alloc Bump) -> Self {
        Self {
            len,
            bits: alloc.alloc_slice_fill_copy(len.div_ceil(usize::BITS as usize), 0usize),
            dont_care: alloc.alloc_slice_fill_copy(len.div_ceil(usize::BITS as usize), 0usize)
        }
    }

    pub fn one(len: usize, alloc: &'alloc Bump) -> Self {
        Self {
            len,
            bits: alloc.alloc_slice_fill_copy(len.div_ceil(usize::BITS as usize), usize::MAX),
            dont_care: alloc.alloc_slice_fill_copy(len.div_ceil(usize::BITS as usize), 0usize)
        }
    }

    pub fn clone<'a>(&self, alloc: &'a mut Bump) -> BitString<'a> {
        BitString {
            len: self.len,
            dont_care: alloc.alloc_slice_copy(self.dont_care),
            bits: alloc.alloc_slice_copy(self.bits)
        }
    }

    pub fn at(&self, bit: usize) -> Option<bool> {
        if bit >= self.len {
            panic!("Index out of bounds");
        }

        let word = bit / (usize::BITS as usize);
        let bit = bit % (usize::BITS as usize);
        if (self.dont_care[word] >> bit) & 1 == 1 {
            None
        } else if (self.bits[word] >> bit) & 1 == 1 {
            Some(true)
        } else {
            Some(false)
        }
    }

    pub fn index<'a>(&self, range: Range<usize>, alloc: &'a Bump) -> BitString<'a> {
        if range.start > range.end || range.end > self.len {
            panic!(
                "Slice range {}..{} out of bounds for BitString of length {}",
                range.start, range.end, self.len
            );
        }
        let bit_count = range.len();
        let len = bit_count.div_ceil(usize::BITS as usize);
        let mut bits = alloc.alloc_slice_fill_copy(len, 0usize);
        let mut dont_care = alloc.alloc_slice_fill_copy(len, 0usize);

        if bit_count == 0 {
            return BitString {
                len: 0,
                bits,
                dont_care
            };
        }

        let start_word = range.start / (usize::BITS as usize);
        let offset = range.start % (usize::BITS as usize);

        if offset == 0 {
            bits.copy_from_slice(&self.bits[start_word..start_word + len]);
            dont_care.copy_from_slice(&self.dont_care[start_word..start_word + len]);
        } else {
            let inv_offset = (usize::BITS as usize) - offset;
            for dst in 0..len {
                let src = start_word + dst;
                let mut b = self.bits[src] >> offset;
                let mut dc = self.dont_care[src] >> offset;

                if src + 1 < self.bits.len() {
                    b |= self.bits[src + 1] << inv_offset;
                    dc |= self.dont_care[src + 1] << inv_offset;
                }

                bits[dst] = b;
                dont_care[dst] = dc;
            }
        }

        BitString {
            len: bit_count,
            bits,
            dont_care
        }
    }

    pub fn and<'a, 'b>(&self, other: &BitString<'a>, alloc: &'b Bump) -> BitString<'b> {
        if self.len != other.len {
            panic!("Lengths do not match!");
        }

        BitString {
            len: self.len,
            bits: alloc.alloc_slice_fill_iter(
                self.dont_care
                    .iter()
                    .zip(other.dont_care.iter())
                    .map(|(&x, &y)| x & y)
            ),
            dont_care: alloc.alloc_slice_fill_iter(
                self.dont_care
                    .iter()
                    .zip(other.dont_care.iter())
                    .map(|(&x, &y)| x | y)
            )
        }
    }

    pub fn or<'a, 'b>(&self, other: &BitString<'a>, alloc: &'b Bump) -> BitString<'b> {
        if self.len != other.len {
            panic!("Lengths do not match!");
        }

        BitString {
            len: self.len,
            bits: alloc.alloc_slice_fill_iter(
                self.dont_care
                    .iter()
                    .zip(other.dont_care.iter())
                    .map(|(&x, &y)| x & y)
            ),
            dont_care: alloc.alloc_slice_fill_iter(
                self.dont_care
                    .iter()
                    .zip(other.dont_care.iter())
                    .map(|(&x, &y)| x | y)
            )
        }
    }
}

impl Index<usize> for BitString<'_> {
    type Output = Option<bool>;
    fn index(&self, index: usize) -> &Self::Output {
        if index >= self.len {
            panic!("Index out of bounds");
        };

        match self.at(index) {
            Some(false) => &Some(false),
            Some(true) => &Some(true),
            None => &None
        }
    }
}

impl<'a, 'b> PartialEq<BitString<'b>> for BitString<'a> {
    fn eq(&self, other: &BitString<'b>) -> bool {
        if self.len != other.len {
            return false;
        }
        if self.len == 0 {
            return true;
        }

        let word_bits = usize::BITS as usize;
        let full_words = self.len / word_bits;

        if self.bits[..full_words] != other.bits[..full_words]
            || self.dont_care[..full_words] != other.dont_care[..full_words]
        {
            return false;
        }

        // Do a fast branchless mask for the last part
        let rem = self.len % word_bits;
        if rem == 0 {
            return true;
        }

        let mask = (1usize << rem) - 1;
        ((self.bits[full_words] ^ other.bits[full_words]) & mask) == 0
            && ((self.dont_care[full_words] ^ other.dont_care[full_words]) & mask) == 0
    }
}
