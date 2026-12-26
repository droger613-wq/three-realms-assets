//! Leveling: exp curve, stat growth, level-up skill choice (1 of 3).
//! No level cap: starter-village grinding stays valid forever, exp from
//! much weaker sources diminishes but never reaches zero.
use crate::{rng::Rng, skill_catalog::SKILL_CATALOG};
use serde::{Deserialize, Serialize};

/// Skills offered on level-up: weak tier-0 life skills and low-tier
/// (<=2) element skills only. Strong tier 3+ skills come from weak
/// combinations / tree unlocks, never from level-up offers.
pub fn learnable() -> impl Iterator<Item = &'static str> {
    SKILL_CATALOG
        .iter()
        .filter(|s| s.tier <= 2 && !crate::skill_catalog::is_martial(s.id))
        .map(|s| s.id)
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Stats {
    pub max_hp: f32,
    pub attack: f32,
    pub defense: f32,
    pub speed: f32,
}
impl Stats {
    pub fn at_level(level: u32) -> Self {
        let l = level.saturating_sub(1) as f32;
        Self {
            max_hp: 100.0 + l * 14.0,
            attack: 10.0 + l * 2.2,
            defense: 5.0 + l * 1.4,
            speed: 5.0 + l * 0.08,
        }
    }
}

/// Exp needed to go from `level` to `level + 1`. Grows without a cap.
pub fn exp_for_next(level: u32) -> u32 {
    let l = level.saturating_sub(1);
    30 + l * 20 + l * l * 2
}

/// Diminishing returns when out-leveling the source; minimum 1 exp,
/// so grinding in the starter village never fully stops working.
pub fn scaled_exp(base: u32, source_level: u32, player_level: u32) -> u32 {
    let over = player_level.saturating_sub(source_level);
    if over <= 2 {
        base
    } else {
        (base / (over - 1)).max(1)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Progression {
    pub level: u32,
    pub exp: u32,
    /// Queued level-up offers; each is a 1-of-3 skill choice.
    pub pending_choices: Vec<[String; 3]>,
}
impl Default for Progression {
    fn default() -> Self {
        Self {
            level: 1,
            exp: 0,
            pending_choices: vec![],
        }
    }
}
impl Progression {
    pub fn stats(&self) -> Stats {
        Stats::at_level(self.level)
    }
    /// Gain exp from a source of `source_level`; returns levels gained.
    /// Each level queues a 1-of-3 choice from skills not yet owned.
    pub fn gain_exp(
        &mut self,
        base: u32,
        source_level: u32,
        owned: &[String],
        rng: &mut Rng,
    ) -> u32 {
        self.exp += scaled_exp(base, source_level, self.level);
        let mut gained = 0;
        while self.exp >= exp_for_next(self.level) {
            self.exp -= exp_for_next(self.level);
            self.level += 1;
            gained += 1;
            self.pending_choices.push(offer(owned, rng));
        }
        gained
    }
    /// Take choice `idx` from the oldest pending offer.
    pub fn choose(&mut self, idx: usize) -> Option<String> {
        if self.pending_choices.is_empty() || idx >= 3 {
            return None;
        }
        Some(self.pending_choices.remove(0)[idx].clone())
    }
}

fn offer(owned: &[String], rng: &mut Rng) -> [String; 3] {
    let mut pool: Vec<&str> = learnable()
        .filter(|id| !owned.iter().any(|o| o == id))
        .collect();
    if pool.len() < 3 {
        pool = learnable().collect();
    }
    let mut picks = Vec::new();
    while picks.len() < 3 {
        let id = pool[rng.below(pool.len() as u64) as usize];
        if !picks.contains(&id) {
            picks.push(id);
        }
    }
    [picks[0].into(), picks[1].into(), picks[2].into()]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn curve_and_stats_grow() {
        assert!(exp_for_next(10) > exp_for_next(2));
        assert!(Stats::at_level(20).attack > Stats::at_level(1).attack);
        assert!(Stats::at_level(100).max_hp > Stats::at_level(50).max_hp);
    }
    #[test]
    fn no_cap_diminishing_not_zero() {
        assert_eq!(scaled_exp(100, 1, 3), 100);
        assert!(scaled_exp(100, 1, 20) < 100);
        assert_eq!(scaled_exp(5, 1, 999), 1);
        let mut p = Progression {
            level: 50,
            ..Default::default()
        };
        let mut rng = Rng::new(1);
        for _ in 0..100_000 {
            p.gain_exp(10, 1, &[], &mut rng);
        }
        assert!(p.level > 50, "starter grinding must keep leveling");
    }
    #[test]
    fn level_up_offers_1_of_3() {
        let mut p = Progression::default();
        let mut rng = Rng::new(4);
        assert_eq!(p.gain_exp(exp_for_next(1), 1, &[], &mut rng), 1);
        assert_eq!(p.level, 2);
        let offer = p.pending_choices[0].clone();
        assert_eq!(offer.len(), 3);
        assert_ne!(offer[0], offer[1]);
        assert_ne!(offer[1], offer[2]);
        assert_eq!(p.choose(1).as_deref(), Some(offer[1].as_str()));
        assert!(p.pending_choices.is_empty());
        assert!(p.choose(0).is_none());
    }
}
