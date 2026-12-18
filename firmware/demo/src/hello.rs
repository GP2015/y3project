use common::{seg, wait};

pub fn run() -> ! {
    loop {
        seg::clear();
        seg::write_multiple::<0>(&[seg::O, seg::L, seg::L, seg::E, seg::H]);
        wait::millis(2000);
        seg::clear();
        seg::write_multiple::<0>(&[seg::G, seg::I, seg::U, seg::N]);
        wait::millis(2000);
    }
}
