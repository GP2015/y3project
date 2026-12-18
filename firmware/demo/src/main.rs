#![no_std]
#![no_main]

mod blackjack;
mod error;
mod hello;
mod pitch;

use common::{SWITCHES, seg};
use core::{hint, panic::PanicInfo};

#[panic_handler]
fn panic(_: &PanicInfo) -> ! {
    seg::clear();
    seg::write_multiple::<0>(&[seg::C, seg::I, seg::N, seg::A, seg::P]);
    loop {
        hint::spin_loop();
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    let switches = SWITCHES.read();

    if (switches >> 15) & 1 == 1 {
        hello::run()
    } else if (switches >> 14) & 1 == 1 {
        pitch::run()
    } else if (switches >> 13) & 1 == 1 {
        error::run()
    } else {
        blackjack::run()
    }
}
