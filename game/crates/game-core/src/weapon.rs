//! Basic weapons: equipped weapon sets the basic-attack baseline in battle
//! and gates which martial skills are usable (see skill_catalog::usable_with).
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum WeaponKind {
    Sword,
    Fist,
    Bow,
    Staff,
    Whip,
    #[serde(alias = "SpearShield")]
    Spear,
    Axe,
    Hammer,
    Shield,
    Dagger,
}
impl WeaponKind {
    pub const ALL: [Self; 10] = [
        Self::Sword,
        Self::Fist,
        Self::Bow,
        Self::Staff,
        Self::Whip,
        Self::Spear,
        Self::Axe,
        Self::Hammer,
        Self::Shield,
        Self::Dagger,
    ];
    pub fn id(&self) -> &'static str {
        match self {
            Self::Sword => "sword",
            Self::Fist => "fist",
            Self::Bow => "bow",
            Self::Staff => "staff",
            Self::Whip => "whip",
            Self::Spear => "spear",
            Self::Axe => "axe",
            Self::Hammer => "hammer",
            Self::Shield => "shield",
            Self::Dagger => "dagger",
        }
    }
    pub fn name_key(&self) -> String {
        format!("weapon.{}", self.id())
    }
    /// How far a swing reaches in the harvest field, relative to the sword.
    pub fn reach(&self) -> f32 {
        (1.0 + (self.stats().1 - 3.0) * 0.06).clamp(0.94, 1.36)
    }
    /// Basic-attack baseline: (dps, range, knockback).
    pub fn stats(&self) -> (f32, f32, f32) {
        match self {
            Self::Sword => (14.0, 3.0, 0.4),
            Self::Fist => (12.0, 2.0, 0.6),
            Self::Bow => (10.0, 9.0, 0.1),
            Self::Staff => (12.0, 7.0, 0.8),
            Self::Whip => (9.0, 5.0, 0.3),
            Self::Spear => (11.0, 4.5, 0.9),
            Self::Axe => (16.0, 2.5, 0.7),
            Self::Hammer => (15.0, 2.5, 1.4),
            Self::Shield => (7.0, 3.0, 1.6),
            Self::Dagger => (13.0, 2.0, 0.2),
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ten_weapons_unique_ids() {
        assert_eq!(WeaponKind::ALL.len(), 10);
        let mut ids: Vec<_> = WeaponKind::ALL.iter().map(|w| w.id()).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), 10);
        assert!(WeaponKind::ALL.iter().all(|w| w.stats().0 > 0.0));
    }
}
