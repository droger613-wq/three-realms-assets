//! Skill proficiency: use-based experience, thresholds unlock merging.
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Skill {
    pub id: String,
    pub level: u8,
    pub exp: u32,
}

pub fn exp_for_next(level: u8) -> u32 {
    10 * (level as u32 + 1)
}

impl Skill {
    pub fn new(id: &str) -> Self {
        Self {
            id: id.into(),
            level: 1,
            exp: 0,
        }
    }
    pub fn gain(&mut self, amount: u32) {
        self.exp += amount;
        while self.level < 9 && self.exp >= exp_for_next(self.level) {
            self.exp -= exp_for_next(self.level);
            self.level += 1;
        }
    }
    /// Lv4+ can be merge material; Lv7+ can be taught to companions.
    pub fn can_merge(&self) -> bool {
        self.level >= 4
    }
    pub fn can_teach(&self) -> bool {
        self.level >= 7
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn levels_up() {
        let mut s = Skill::new("fireball");
        s.gain(10_000);
        assert_eq!(s.level, 9);
        assert!(s.can_merge() && s.can_teach());
    }
}
