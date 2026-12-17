use crate::SEVEN_SEG;

pub const DIG: [u8; 10] = [
    0b0011_1111,
    0b0000_0110,
    0b0101_1011,
    0b0100_1111,
    0b0110_0110,
    0b0110_1101,
    0b0111_1101,
    0b0000_0111,
    0b0111_1111,
    0b0110_1111,
];

pub const A: u8 = 0b0111_0111;
pub const B: u8 = 0b0111_1100;
pub const C: u8 = 0b0011_1001;
pub const D: u8 = 0b0101_1110;
pub const E: u8 = 0b0111_1001;
pub const F: u8 = 0b0111_0001;
pub const G: u8 = 0b0110_1111;
pub const H: u8 = 0b0111_0110;
pub const I: u8 = 0b0000_0110;
pub const J: u8 = 0b0000_1110;
pub const L: u8 = 0b0011_1000;
pub const N: u8 = 0b0011_0111;
pub const O: u8 = 0b0011_1111;
pub const P: u8 = 0b0111_0011;
pub const Q: u8 = 0b0110_0111;
pub const R: u8 = 0b0101_0000;
pub const S: u8 = 0b0110_1101;
pub const T: u8 = 0b0111_1000;
pub const U: u8 = 0b0011_1110;
pub const Y: u8 = 0b0110_1110;
pub const Z: u8 = 0b0101_1011;

pub const EQ: u8 = 0b0100_1000;

pub fn write_digit(digit_idx: usize, pattern: u8) {
    let digit_idx = digit_idx % 10;
    SEVEN_SEG.write((1u16 << (digit_idx + 8)) | u16::from(pattern));
}

pub fn write_multiple<const START_IDX: usize>(patterns: &[u8]) {
    const { assert!(START_IDX < 8) }
    for (pat_idx, &pat) in patterns.iter().enumerate() {
        write_digit(pat_idx + START_IDX, pat);
    }
}

pub fn clear() {
    for i in 0..8 {
        write_digit(i, 0);
    }
}
