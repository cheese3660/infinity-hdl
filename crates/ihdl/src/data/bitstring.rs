use crate::clone_in::CloneIn;
use bumpalo::Bump;
use std::{
    fmt::{Display, Formatter},
    hash::{Hash, Hasher},
    ops::{Bound, Index, RangeBounds}
};

/// A copyable bit-string that represents 3 state logic
#[derive(Debug, Clone, Copy)]
pub struct BitString<'alloc> {
    /// How many bits are contained in the bit string
    len: usize,
    /// A packed set of values from LSB at offset 0 to MSB at offset usize::BITS-1 per value such
    /// that a 1 in said bit position represents an 'x' or "don't care" value.
    dont_care: &'alloc [usize],
    /// A packed set of values from LSB at offset 0 to MSB at offset usize::BITS-1 per value such
    /// that a 0 in said bit position represents a '0', and 1 in said bit position represents a '1'
    ///
    /// If dont_care is set for a particular bit, the bit value here should then be 0.
    bits: &'alloc [usize]
}

impl<'alloc> BitString<'alloc> {
    /// Convert a binary string with the characters '0/1' (for digits), 'x/X' (for don't care), and
    /// '_' (for separation) to a bit string.
    ///
    /// The input string goes from MSB to LSB
    ///
    /// # Examples
    ///
    /// Creating a new bitstring from binary
    /// ```
    /// use ihdl::data::bitstring::BitString;
    /// # use bumpalo::Bump;
    /// # let alloc = Bump::new();
    ///
    /// BitString::from_binary("11xx_001x", &alloc);
    /// ```
    ///
    /// Creating one using a format string
    /// ```
    /// use ihdl::data::bitstring::BitString;
    /// # use bumpalo::Bump;
    /// # let alloc = Bump::new();
    ///
    /// BitString::from_binary(format!("111_{}01", '1'), &alloc);
    /// ```
    ///
    /// # Panics
    ///
    /// Panics with "invalid character" if any character is not of the input set
    ///
    /// ```should_panic
    /// # use bumpalo::Bump;
    /// use ihdl::data::bitstring::BitString;
    /// # let alloc = Bump::new();
    /// BitString::from_binary("something", &alloc);
    /// ```
    pub fn from_binary(bin: impl AsRef<str>, alloc: &'alloc Bump) -> Self {
        let r = bin.as_ref();
        let bit_count = r.chars().filter(|&c| c != '_').count();
        let len = bit_count.div_ceil(usize::BITS as usize);
        let bits = alloc.alloc_slice_fill_copy(len, 0usize);
        let dont_care = alloc.alloc_slice_fill_copy(len, 0usize);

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

    /// Convert an octal string with the characters '0-7' (for digits), 'x/X' (for don't care), and
    /// '_' (for separation) to a bit string.
    ///
    /// The input string goes from MSB to LSB
    ///
    /// # Examples
    ///
    /// Creating a new bitstring from octal
    /// ```
    /// use ihdl::data::bitstring::BitString;
    /// # use bumpalo::Bump;
    /// # let alloc = Bump::new();
    ///
    /// BitString::from_octal("75xx_335x", &alloc);
    /// ```
    ///
    /// Creating one using a format string
    /// ```
    /// use ihdl::data::bitstring::BitString;
    /// # use bumpalo::Bump;
    /// # let alloc = Bump::new();
    ///
    /// BitString::from_octal(format!("436_{}13", '7'), &alloc);
    /// ```
    ///
    /// # Panics
    ///
    /// Panics with "invalid character" if any character is not of the input set
    ///
    /// ```should_panic
    /// # use bumpalo::Bump;
    /// use ihdl::data::bitstring::BitString;
    /// # let alloc = Bump::new();
    /// BitString::from_octal("something", &alloc);
    /// ```
    pub fn from_octal(octal: impl AsRef<str>, alloc: &'alloc Bump) -> Self {
        let r = octal.as_ref();
        let bit_count = r.chars().filter(|&c| c != '_').count() * 3;
        let len = bit_count.div_ceil(usize::BITS as usize);

        let bits = alloc.alloc_slice_fill_copy(len, 0usize);
        let dont_care = alloc.alloc_slice_fill_copy(len, 0usize);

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

    /// Convert a hexadecimal string with the characters '0-9/a-f/A-F' (for digits), 'x/X'
    /// (for don't care), and '_' (for separation) to a bit string.
    ///
    /// The input string goes from MSB to LSB
    ///
    /// # Examples
    ///
    /// Creating a new bitstring from hex
    /// ```
    /// use ihdl::data::bitstring::BitString;
    /// # use bumpalo::Bump;
    /// # let alloc = Bump::new();
    ///
    /// BitString::from_hex("AFxx_335x", &alloc);
    /// ```
    ///
    /// Creating one using a format string
    /// ```
    /// use ihdl::data::bitstring::BitString;
    /// # use bumpalo::Bump;
    /// # let alloc = Bump::new();
    ///
    /// BitString::from_hex(format!("4Fb___{}13", 'A'), &alloc);
    /// ```
    ///
    /// # Panics
    ///
    /// Panics with "invalid character" if any character is not of the input set
    ///
    /// ```should_panic
    /// # use bumpalo::Bump;
    /// use ihdl::data::bitstring::BitString;
    /// # let alloc = Bump::new();
    /// BitString::from_hex("something", &alloc);
    /// ```
    pub fn from_hex(hex: impl AsRef<str>, alloc: &'alloc Bump) -> Self {
        let r = hex.as_ref();
        let bit_count = r.chars().filter(|&c| c != '_').count() * 4;
        let len = bit_count.div_ceil(usize::BITS as usize);
        let bits = alloc.alloc_slice_fill_copy(len, 0usize);
        let dont_care = alloc.alloc_slice_fill_copy(len, 0usize);

        let mut current_bits = 0usize;
        let mut current_dc = 0usize;
        let mut shift = 0u32;
        let mut index = 0usize;

        for ch in r.chars().rev().filter(|&c| c != '_') {
            if ch == 'x' || ch == 'X' {
                current_dc |= 0xF << shift;
            } else if let Some(d) = ch.to_digit(16) {
                current_bits |= (d as usize) << shift;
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

    /// Create a bitstring consisting solely of `len` 'x' (don't care) values
    ///
    /// # Examples
    ///
    /// ```
    /// use ihdl::data::bitstring::BitString;
    /// # use bumpalo::Bump;
    /// # let alloc = Bump::new();
    ///
    /// let dcs = BitString::dont_care(4, &alloc);
    /// assert_eq!(dcs, BitString::from_hex("x", &alloc));
    /// ```
    pub fn dont_care(len: usize, alloc: &'alloc Bump) -> Self {
        Self {
            len,
            bits: alloc.alloc_slice_fill_copy(len.div_ceil(usize::BITS as usize), 0usize),
            dont_care: alloc.alloc_slice_fill_copy(len.div_ceil(usize::BITS as usize), usize::MAX)
        }
    }

    /// Create a bitstring consisting solely of `len` '0' values
    ///
    /// # Examples
    ///
    /// ```
    /// use ihdl::data::bitstring::BitString;
    /// # use bumpalo::Bump;
    /// # let alloc = Bump::new();
    ///
    /// let zs = BitString::zero(4, &alloc);
    /// assert_eq!(zs, BitString::from_hex("0", &alloc));
    /// ```
    pub fn zero(len: usize, alloc: &'alloc Bump) -> Self {
        Self {
            len,
            bits: alloc.alloc_slice_fill_copy(len.div_ceil(usize::BITS as usize), 0usize),
            dont_care: alloc.alloc_slice_fill_copy(len.div_ceil(usize::BITS as usize), 0usize)
        }
    }

    /// Create a bitstring consisting solely of `len` '1' values
    ///
    /// # Examples
    ///
    /// ```
    /// use ihdl::data::bitstring::BitString;
    /// # use bumpalo::Bump;
    /// # let alloc = Bump::new();
    ///
    /// let os = BitString::one(4, &alloc);
    /// assert_eq!(os, BitString::from_hex("F", &alloc));
    /// ```
    pub fn one(len: usize, alloc: &'alloc Bump) -> Self {
        Self {
            len,
            bits: alloc.alloc_slice_fill_copy(len.div_ceil(usize::BITS as usize), usize::MAX),
            dont_care: alloc.alloc_slice_fill_copy(len.div_ceil(usize::BITS as usize), 0usize)
        }
    }

    /// Get the bit at index `bit` w/ the LSB at 0, returning `None` for don't care values.
    ///
    /// # Examples
    /// ```
    /// use ihdl::data::bitstring::BitString;
    /// # use bumpalo::Bump;
    /// # let alloc = Bump::new();
    ///
    /// let test = BitString::from_binary("10x", &alloc);
    ///
    /// assert_eq!(test.at(0), None);
    /// assert_eq!(test.at(1), Some(false));
    /// assert_eq!(test.at(2), Some(true));
    /// ```
    /// # Panics
    ///
    /// This will panic with "Index out of bounds" if the bit index is greater than or equal to the
    /// length of the bit string
    ///
    /// ```should_panic
    /// use ihdl::data::bitstring::BitString;
    /// # use bumpalo::Bump;
    /// # let alloc = Bump::new();
    ///
    /// let test = BitString::from_hex("67", &alloc);
    /// test.at(43);
    /// ```
    pub const fn at(self, bit: usize) -> Option<bool> {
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

    /// Get a range of bits from the bitstring
    ///
    /// # Examples
    ///
    /// ```
    /// use ihdl::data::bitstring::BitString;
    /// # use bumpalo::Bump;
    /// # let alloc = Bump::new();
    ///
    /// let test = BitString::from_hex("420X", &alloc);
    ///
    /// assert_eq!(test.index(0..=3, &alloc), BitString::from_hex("X", &alloc));
    /// assert_eq!(test.index(4.., &alloc), BitString::from_hex("420", &alloc));
    /// assert_eq!(test.index(..8, &alloc), BitString::from_hex("0X", &alloc));
    /// ```
    ///
    /// # Panics
    ///
    /// This will panic if the range start is greater than the range end
    /// ```should_panic
    /// use ihdl::data::bitstring::BitString;
    /// # use bumpalo::Bump;
    /// # let alloc = Bump::new();
    ///
    /// let test = BitString::from_hex("420", &alloc);
    /// test.index(5..3, &alloc);
    /// ```
    ///
    /// This will panic if the range end is greater than the bitstrings length
    /// ```should_panic
    /// use ihdl::data::bitstring::BitString;
    /// # use bumpalo::Bump;
    /// # let alloc = Bump::new();
    ///
    /// let test = BitString::from_hex("420", &alloc);
    /// test.index(3..44154323, &alloc);
    /// ```
    pub fn index(self, range: impl RangeBounds<usize>, alloc: &Bump) -> BitString<'_> {
        let start = match range.start_bound() {
            Bound::Included(&n) => n,
            Bound::Excluded(&n) => n + 1,
            Bound::Unbounded => 0
        };

        let end = match range.end_bound() {
            Bound::Included(&n) => n + 1,
            Bound::Excluded(&n) => n,
            Bound::Unbounded => self.len
        };

        // TODO: Allow for reverse indexing :3
        if start > end || end > self.len {
            panic!(
                "Slice range {}..{} out of bounds for BitString of length {}",
                start, end, self.len
            );
        }
        let bit_count = end - start;
        let len = bit_count.div_ceil(usize::BITS as usize);
        let bits = alloc.alloc_slice_fill_copy(len, 0usize);
        let dont_care = alloc.alloc_slice_fill_copy(len, 0usize);

        if bit_count == 0 {
            return BitString {
                len: 0,
                bits,
                dont_care
            };
        }

        let start_word = start / (usize::BITS as usize);
        let offset = start % (usize::BITS as usize);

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

    /// Compute the bitwise `and` with another bitstring of the same length
    ///
    /// Three state logic is handled as follows:
    /// - `1 & X = X`
    /// - `0 & X = 0`
    /// - `X & X = X`
    ///
    /// # Examples
    ///
    /// ```
    /// use ihdl::data::bitstring::BitString;
    /// # use bumpalo::Bump;
    /// # let alloc = Bump::new();
    ///
    /// // Typical and rules
    /// assert_eq!(
    ///     BitString::from_binary("111_000", &alloc)
    ///         .and(BitString::from_binary("001_111", &alloc), &alloc),
    ///     BitString::from_binary("001_000", &alloc)
    /// );
    ///
    /// // 1 & X = X
    /// assert_eq!(
    ///     BitString::from_binary("1", &alloc).and(BitString::from_binary("x", &alloc), &alloc),
    ///     BitString::from_binary("x", &alloc)
    /// );
    ///
    /// // 0 & X = 0
    /// assert_eq!(
    ///     BitString::from_binary("0", &alloc).and(BitString::from_binary("x", &alloc), &alloc),
    ///     BitString::from_binary("0", &alloc)
    /// );
    /// ```
    ///
    /// # Panics
    ///
    /// Panics with "Lengths do not match!" if the bitstrings are of differing lengths
    ///
    /// ```should_panic
    /// use ihdl::data::bitstring::BitString;
    /// # use bumpalo::Bump;
    /// # let alloc = Bump::new();
    ///
    /// BitString::from_binary("00", &alloc).and(BitString::from_binary("000", &alloc), &alloc);
    /// ```
    pub fn and<'b>(self, other: BitString, alloc: &'b Bump) -> BitString<'b> {
        if self.len != other.len {
            panic!("Lengths do not match!");
        }

        let len = self.bits.len();
        let bits = alloc.alloc_slice_fill_copy(len, 0usize);
        let dont_care = alloc.alloc_slice_fill_copy(len, 0usize);

        for i in 0..len {
            let (a_b, a_d) = (self.bits[i], self.dont_care[i]);
            let (b_b, b_d) = (other.bits[i], other.dont_care[i]);
            let a_one = a_b & !a_d;
            let b_one = b_b & !b_d;
            let a_zero = !a_b & !a_d;
            let b_zero = !b_b & !b_d;

            let res_b = a_one & b_one;
            let res_d = !(res_b | a_zero | b_zero);

            bits[i] = res_b;
            dont_care[i] = res_d;
        }

        BitString {
            len: self.len,
            bits,
            dont_care
        }
    }

    /// Compute the bitwise `or` with another bitstring of the same length
    ///
    /// Three state logic is handled as follows:
    /// - `1 | X = 1`
    /// - `0 | X = X`
    /// - `X | X = X`
    ///
    /// # Examples
    ///
    /// ```
    /// use ihdl::data::bitstring::BitString;
    /// # use bumpalo::Bump;
    /// # let alloc = Bump::new();
    ///
    /// // Typical or rules
    /// assert_eq!(
    ///     BitString::from_binary("111_000", &alloc)
    ///         .or(BitString::from_binary("001_111", &alloc), &alloc),
    ///     BitString::from_binary("111_111", &alloc)
    /// );
    ///
    /// // 1 | X = X
    /// assert_eq!(
    ///     BitString::from_binary("1", &alloc).or(BitString::from_binary("x", &alloc), &alloc),
    ///     BitString::from_binary("1", &alloc)
    /// );
    ///
    /// // 0 & X = 0
    /// assert_eq!(
    ///     BitString::from_binary("0", &alloc).or(BitString::from_binary("x", &alloc), &alloc),
    ///     BitString::from_binary("x", &alloc)
    /// );
    /// ```
    /// # Panics
    ///
    /// Panics with "Lengths do not match!" if the bitstrings are of differing lengths
    ///
    /// ```should_panic
    /// use ihdl::data::bitstring::BitString;
    /// # use bumpalo::Bump;
    /// # let alloc = Bump::new();
    ///
    /// BitString::from_binary("00", &alloc).or(BitString::from_binary("000", &alloc), &alloc);
    /// ```
    pub fn or<'b>(self, other: BitString, alloc: &'b Bump) -> BitString<'b> {
        if self.len != other.len {
            panic!("Lengths do not match!");
        }

        let len = self.bits.len();
        let bits = alloc.alloc_slice_fill_copy(len, 0usize);
        let dont_care = alloc.alloc_slice_fill_copy(len, 0usize);

        for i in 0..len {
            let (a_b, a_d) = (self.bits[i], self.dont_care[i]);
            let (b_b, b_d) = (other.bits[i], other.dont_care[i]);
            let a_one = a_b & !a_d;
            let b_one = b_b & !b_d;
            let a_zero = !a_b & !a_d;
            let b_zero = !b_b & !b_d;

            let res_b = a_one | b_one; // or: a_one | b_one
            let res_d = !(res_b | (a_zero & b_zero)); // or: !(res_b | (a_zero & b_zero))

            bits[i] = res_b;
            dont_care[i] = res_d;
        }

        BitString {
            len: self.len,
            bits,
            dont_care
        }
    }

    /// Compute the bitwise `xor` with another bitstring of the same length
    ///
    /// Three state logic is handled as follows:
    /// - `1 ^ X = X
    /// - `0 ^ X = X`
    /// - `X ^ X = X`
    ///
    /// # Examples
    ///
    /// ```
    /// use ihdl::data::bitstring::BitString;
    /// # use bumpalo::Bump;
    /// # let alloc = Bump::new();
    ///
    /// // Typical xor rules
    /// assert_eq!(
    ///     BitString::from_binary("111_000", &alloc)
    ///         .xor(BitString::from_binary("001_111", &alloc), &alloc),
    ///     BitString::from_binary("110_111", &alloc)
    /// );
    ///
    /// // 1 ^ X = X
    /// assert_eq!(
    ///     BitString::from_binary("1", &alloc).xor(BitString::from_binary("x", &alloc), &alloc),
    ///     BitString::from_binary("x", &alloc)
    /// );
    ///
    /// // 0 ^ X = X
    /// assert_eq!(
    ///     BitString::from_binary("0", &alloc).xor(BitString::from_binary("x", &alloc), &alloc),
    ///     BitString::from_binary("x", &alloc)
    /// );
    /// ```
    /// # Panics
    ///
    /// Panics with "Lengths do not match!" if the bitstrings are of differing lengths
    ///
    /// ```should_panic
    /// use ihdl::data::bitstring::BitString;
    /// # use bumpalo::Bump;
    /// # let alloc = Bump::new();
    ///
    /// BitString::from_binary("00", &alloc).xor(BitString::from_binary("000", &alloc), &alloc);
    /// ```
    pub fn xor<'b>(self, other: BitString, alloc: &'b Bump) -> BitString<'b> {
        if self.len != other.len {
            panic!("Lengths do not match!");
        }

        // Compute don't care first because we want to preserve
        // bits being 0 when don't care is true to make the
        // partial eq implementation work properly
        let dont_care = alloc.alloc_slice_fill_iter(
            self.dont_care
                .iter()
                .zip(other.dont_care.iter())
                .map(|(&x, &y)| x | y)
        );
        let bits = alloc.alloc_slice_fill_iter(
            self.bits
                .iter()
                .zip(other.bits.iter())
                .zip(dont_care.iter())
                .map(|((&x, &y), &dc)| (x ^ y) & !dc)
        );
        BitString {
            len: self.len,
            dont_care,
            bits
        }
    }

    /// Compute the bitwise not preserving `X` values
    ///
    /// # Examples
    ///
    /// ```
    /// use ihdl::data::bitstring::BitString;
    /// # use bumpalo::Bump;
    /// # let alloc = Bump::new();
    ///
    /// assert_eq!(
    ///     BitString::from_binary("1100_xx11", &alloc).not(&alloc),
    ///     BitString::from_binary("0011_xx00", &alloc)
    /// )
    /// ```
    pub fn not(self, alloc: &Bump) -> BitString<'_> {
        BitString {
            len: self.len,
            bits: alloc.alloc_slice_fill_iter(
                self.bits
                    .iter()
                    .zip(self.dont_care.iter())
                    .map(|(&x, &skip)| !skip & !x)
            ),
            dont_care: alloc.alloc_slice_copy(self.dont_care)
        }
    }

    /// Compare to another bitstring, checking for three-state equality.
    ///
    /// Equality is determined by the following rules for bitstrings of the same length.
    ///
    /// - `0 == 0`
    /// - `1 == 1`
    /// - `0 == X`
    /// - `1 == X`
    /// - `X == X`
    ///
    /// # Examples
    ///
    /// ```
    /// use ihdl::data::bitstring::BitString;
    /// # use bumpalo::Bump;
    /// # let alloc = Bump::new();
    ///
    /// // Basic equality matching
    /// assert!(BitString::from_hex("45", &alloc).matches(BitString::from_hex("45", &alloc)));
    ///
    /// // Wildcard matching
    /// assert!(BitString::from_hex("45", &alloc).matches(BitString::from_hex("4X", &alloc)));
    /// assert!(BitString::from_hex("4A", &alloc).matches(BitString::from_hex("4X", &alloc)));
    /// ```
    pub const fn matches(self, other: BitString) -> bool {
        if self.len != other.len {
            return false;
        }

        // Let's do this one word at a time
        if self.len == 0 {
            return true;
        }

        let word_bits = usize::BITS as usize;
        let full_words = self.len / word_bits;

        let mut i = 0;

        while i < full_words {
            let care = !(self.dont_care[i] | other.dont_care[i]);
            // If there is an difference in any bit we care about bail
            if ((self.bits[i] ^ other.bits[i]) & care) != 0 {
                return false;
            }
            i += 1;
        }

        let rem = self.len % word_bits;
        if rem == 0 {
            return true;
        }

        let mask = (1usize << rem) - 1;
        let care = !(self.dont_care[full_words] | other.dont_care[full_words]);
        ((self.bits[full_words] ^ other.bits[full_words]) & care & mask) == 0
    }

    /// Concatenate with another bitstring, with the second bitstring appending past the MSB
    /// position
    ///
    /// # Examples
    ///
    /// ```
    /// use ihdl::data::bitstring::BitString;
    /// # use bumpalo::Bump;
    /// # let alloc = Bump::new();
    ///
    /// assert_eq!(
    ///     BitString::from_hex("3", &alloc).concat(BitString::from_binary("0010", &alloc), &alloc),
    ///     BitString::from_hex("23", &alloc)
    /// )
    /// ```
    pub fn concat<'b>(self, other: BitString, alloc: &'b Bump) -> BitString<'b> {
        let word_bits = usize::BITS as usize;
        let len_bits = self.len + other.len;
        let len = len_bits.div_ceil(word_bits);

        let bits = alloc.alloc_slice_fill_copy(len, 0usize);
        let dont_care = alloc.alloc_slice_fill_copy(len, 0usize);

        // First copy over all the bits that are going to be the same
        // for i in 0..self.bits.len() {
        //     bits[i] = self.bits[i];
        //     dont_care[i] = self.dont_care[i];
        // }
        let self_words = self.bits.len();
        bits[..self_words].copy_from_slice(self.bits);
        dont_care[..self_words].copy_from_slice(self.dont_care);

        // Now we are at the junction point
        //
        // So basically, we need to split each bit in
        // twain,
        let offset = self.len % word_bits;

        if offset == 0 {
            bits[self_words..].copy_from_slice(other.bits);
            dont_care[self_words..].copy_from_slice(other.dont_care);
        } else {
            // We have
            // XYZ_____ append ABCDEFGH IJKLMNOP
            // Offset == 3
            // Inv offset == 5
            // Upper_mask = 00000111
            // Lower_mask = 11100000
            //
            // We have allocated
            //
            // XYZ?????? ________ ________
            //
            // Iteration 1
            // Index = 1, therefore
            //
            // XYZ????? &= 11100000 -> XYZ00000
            // XYZ00000 |= 000ABCDE -> XYZABCDE
            //
            // ________ = (ABCDEFGH & 00000111) >> 5 = (00000FGH) >> 5, = FGH00000
            //
            // Iteration 2
            // Index = 2, therefore
            //
            // FGH00000 &= 11100000 -> FGH00000
            // FGH00000 |= 000IJKLM -> FGHIJKLM
            //
            // ________ = (IJKLMNOP & 00000111) >> 5 = (00000NOP) >> 5 = NOP00000
            //
            // Resulting in
            // XYZABCDE FGHIJKLM NOP_____
            let inv_offset = word_bits - offset;
            let lower_mask = !(usize::MAX << offset);

            let mut index = self.bits.len();
            for i in 0..other.bits.len() {
                if index > 0 {
                    bits[index - 1] &= lower_mask;
                    dont_care[index - 1] &= lower_mask;

                    bits[index - 1] |= other.bits[i] << offset;
                    dont_care[index - 1] |= other.dont_care[i] << offset;
                }

                if index < bits.len() {
                    bits[index] = other.bits[i] >> inv_offset;
                    dont_care[index] = other.dont_care[i] >> inv_offset;
                    index += 1;
                }
            }
        }

        BitString {
            len: len_bits,
            bits,
            dont_care
        }
    }

    /// Create an iterator that iterates over this bitstring efficiently.
    pub const fn iter(self) -> BitStringIter<'alloc> {
        BitStringIter {
            bs: self,
            cur_remaining: 0,
            cur_d: 0,
            cur_b: 0,
            bits_remaining: self.len(),
            index: 0
        }
    }

    /// Get the length of this bitstring
    pub const fn len(self) -> usize {
        self.len
    }

    pub const fn is_empty(self) -> bool {
        self.len == 0
    }
}

impl CloneIn for BitString<'_> {
    type Cloned<'a> = BitString<'a>;

    /// Clone this bitstring into another arena.
    ///
    /// # Examples
    ///
    /// ```
    /// use ihdl::data::bitstring::BitString;
    /// # use ihdl::clone_in::CloneIn;
    /// # use bumpalo::Bump;
    /// # let alloc = Bump::new();
    /// # let alloc2 = Bump::new();
    ///
    /// let original = BitString::from_hex("1F", &alloc);
    /// let cloned = original.clone_in(&alloc2);
    /// assert_eq!(original, cloned);
    fn clone_in(self, alloc: &Bump) -> BitString<'_> {
        BitString {
            len: self.len,
            dont_care: alloc.alloc_slice_copy(self.dont_care),
            bits: alloc.alloc_slice_copy(self.bits)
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

impl PartialEq for BitString<'_> {
    fn eq(&self, other: &Self) -> bool {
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

impl<'a> Eq for BitString<'a> {}

// We need to do a custom "hash implementation" as data might be trailing off the end
impl<'a> Hash for BitString<'a> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.len.hash(state);

        let word_bits = usize::BITS as usize;
        let full_words = self.len / word_bits;
        let rem = self.len % word_bits;

        for i in 0..full_words {
            self.bits[i].hash(state);
            self.dont_care[i].hash(state);
        }
        if rem == 0 {
            return;
        }
        let mask = (1usize << rem) - 1;
        (self.bits[full_words] & mask).hash(state);
        (self.dont_care[full_words] & mask).hash(state);
    }
}

impl Display for BitString<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        // Unfortunately we have to reverse iterate it here, and I really don't want
        // to have to implement double ended iter just yet
        for v in self.iter().collect::<Vec<_>>().into_iter().rev() {
            match v {
                Some(false) => write!(f, "0")?,
                Some(true) => write!(f, "1")?,
                None => write!(f, "x")?
            }
        }
        Ok(())
    }
}

pub struct BitStringIter<'a> {
    bs: BitString<'a>,
    index: usize,
    bits_remaining: usize,
    cur_b: usize,
    cur_d: usize,
    cur_remaining: u32
}

impl Iterator for BitStringIter<'_> {
    type Item = Option<bool>;
    fn next(&mut self) -> Option<Self::Item> {
        if self.bits_remaining == 0 {
            return None;
        }
        if self.cur_remaining == 0 {
            self.cur_b = self.bs.bits[self.index];
            self.cur_d = self.bs.dont_care[self.index];
            self.index += 1;
            self.cur_remaining = usize::BITS;
        }

        let d = (self.cur_d & 1) == 1;
        let b = (self.cur_b & 1) == 1;
        self.bits_remaining -= 1;
        self.cur_remaining -= 1;
        self.cur_d >>= 1;
        self.cur_b >>= 1;
        Some(if d { None } else { Some(b) })
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    #[test]
    pub fn bitstring_to_string_round_trips() {
        let alloc = Bump::new();
        assert_eq!(BitString::from_binary("10x", &alloc).to_string(), "10x");
    }
}
