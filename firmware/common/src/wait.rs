pub fn millis(millis: usize) {
    for _ in 0..millis {
        crate::delay::<10_000>();
    }
}

#[macro_export]
macro_rules! wait_until {
    ($cond:expr) => {
        while !$cond {
            core::hint::spin_loop()
        }
    };
}
