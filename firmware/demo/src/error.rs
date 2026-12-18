use common::{seg, wait};

pub fn run() -> ! {
    seg::clear();

    for i in (1..=5).rev() {
        seg::write_digit(0, seg::DIG[i]);
        wait::millis(1000);
    }

    panic!();
}
