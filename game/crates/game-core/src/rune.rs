//! Rune channels fed by orb clears; release mode chosen by player.
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum ReleaseMode {
    Instant,
    Magazine { max_charges: u8 },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RuneChannel {
    pub energy: u32,
    pub threshold: u32,
    pub charges: u8,
    pub mode: ReleaseMode,
}
impl RuneChannel {
    pub fn new(threshold: u32, mode: ReleaseMode) -> Self {
        Self {
            energy: 0,
            threshold,
            charges: 0,
            mode,
        }
    }
    /// Feed cleared orbs. Returns how many times the skill fires now.
    pub fn feed(&mut self, orbs: u32) -> u32 {
        self.energy += orbs;
        let mut fires = 0;
        while self.energy >= self.threshold {
            self.energy -= self.threshold;
            match self.mode {
                ReleaseMode::Instant => fires += 1,
                ReleaseMode::Magazine { max_charges } => {
                    if self.charges < max_charges {
                        self.charges += 1;
                    }
                }
            }
        }
        fires
    }
    /// Manual release (Magazine mode). Returns charges spent.
    pub fn release(&mut self) -> u8 {
        let c = self.charges;
        self.charges = 0;
        c
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn instant_fires() {
        let mut c = RuneChannel::new(5, ReleaseMode::Instant);
        assert_eq!(c.feed(12), 2);
        assert_eq!(c.energy, 2);
    }
    #[test]
    fn magazine_stores() {
        let mut c = RuneChannel::new(5, ReleaseMode::Magazine { max_charges: 3 });
        assert_eq!(c.feed(100), 0);
        assert_eq!(c.charges, 3);
        assert_eq!(c.release(), 3);
        assert_eq!(c.charges, 0);
    }
}
