#![no_std]
#![no_main]

use common::{SWITCHES, seg};
use core::{hint, panic::PanicInfo};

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
            seg::write_digit(2, seg::Y);
            seg::write_digit(1, seg::E);
            seg::write_digit(0, seg::S);
        } else {
            seg::write_digit(2, 0);
            seg::write_digit(1, seg::N);
            seg::write_digit(0, seg::O);
        }
    }
}
