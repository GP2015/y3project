#![no_std]
#![no_main]

use common::{SEVEN_SEG, SWITCHES};
use core::{hint, panic::PanicInfo};

// const Y: u8 = 0b0111_0110;
// const E: u8 = 0b0100_1110;
// const S: u8 = 0b1011_0110;

const Y: u8 = 0b0110_1110;
const E: u8 = 0b0111_1001;
const S: u8 = 0b0110_1101;

const N: u8 = 0b0011_0111;
const O: u8 = 0b0011_1111;

#[panic_handler]
fn panic(_: &PanicInfo) -> ! {
    loop {
        hint::spin_loop();
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    loop {
        if SWITCHES.read_bit(0) {
            SEVEN_SEG.write((1 << 10) | u16::from(Y));
            SEVEN_SEG.write((1 << 9) | u16::from(E));
            SEVEN_SEG.write((1 << 8) | u16::from(S));
        } else {
            SEVEN_SEG.write(1 << 10);
            SEVEN_SEG.write((1 << 9) | u16::from(N));
            SEVEN_SEG.write((1 << 8) | u16::from(O));
        }
    }
}
