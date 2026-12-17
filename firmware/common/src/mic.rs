use crate::{MIC_LVL, MIC_RDY, wait_until};

#[must_use]
pub fn level() -> u16 {
    wait_until!(MIC_RDY.read() != 0);
    MIC_LVL.read()
}
