//! The four metals weapons are forged from: the stronger, the rarer.
use crate::rng::Rng;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Metal {
    Copper,
    Iron,
    Mithril,
    Orichalcum,
}
/// Where ore comes from decides how likely the better metals are.
#[derive(Clone, Copy, Debug)]
pub enum Source {
    Rock,
    Elite,
}
impl Metal {
    pub const ALL: [Self; 4] = [Self::Copper, Self::Iron, Self::Mithril, Self::Orichalcum];
    pub fn name_key(self) -> &'static str {
        [
            "metal.copper",
            "metal.iron",
            "metal.mithril",
            "metal.orichalcum",
        ][self as usize]
    }
    pub fn ore(self) -> &'static str {
        ["ore_copper", "ore_iron", "ore_mithril", "ore_orichalcum"][self as usize]
    }
    /// Attack compared with the weapon on sale.
    pub fn attack(self) -> f32 {
        [1.1, 1.2, 1.35, 1.5][self as usize]
    }
    /// Strength of skills that share the weapon's element.
    pub fn skill(self) -> f32 {
        [1.2, 1.3, 1.45, 1.6][self as usize]
    }
    /// Percent chance of its ore. Rocks often hold none; elites always bring one.
    pub fn chance(self, source: Source) -> u64 {
        match source {
            Source::Rock => [30, 16, 6, 2][self as usize],
            Source::Elite => [40, 34, 19, 7][self as usize],
        }
    }
    pub fn find(source: Source, rng: &mut Rng) -> Option<Self> {
        let mut roll = rng.below(100);
        for m in Self::ALL {
            let chance = m.chance(source);
            if roll < chance {
                return Some(m);
            }
            roll -= chance;
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stronger_metals_are_rarer() {
        for w in Metal::ALL.windows(2) {
            assert!(w[1].attack() > w[0].attack() && w[1].skill() > w[0].skill());
            for s in [Source::Rock, Source::Elite] {
                assert!(w[1].chance(s) < w[0].chance(s) && w[1].chance(s) > 0);
            }
        }
        let elite: u64 = Metal::ALL.iter().map(|m| m.chance(Source::Elite)).sum();
        assert_eq!(elite, 100);
    }
    #[test]
    fn finds_follow_the_chances() {
        let mut rng = Rng::new(5);
        let mut found = [0u64; 4];
        for _ in 0..20_000 {
            if let Some(m) = Metal::find(Source::Rock, &mut rng) {
                found[m as usize] += 1;
            }
        }
        for m in Metal::ALL {
            let percent = found[m as usize] as f32 / 200.0;
            let want = m.chance(Source::Rock) as f32;
            assert!((percent - want).abs() < 1.0, "{m:?} {percent}");
        }
    }
}
