//! What the hero of the monster story is. It changes the looks, the first
//! skill and one small thing in play; the story is the same for all four.
use crate::{level::Stats, orb::OrbColor};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form {
    Slime,
    Goblin,
    Skeleton,
    Dragon,
}
/// Share of the health a skeleton stands up with again.
pub const SECOND_WIND: f32 = 0.35;

impl Form {
    /// In the order of the choice.
    pub const ALL: [Self; 4] = [Self::Slime, Self::Goblin, Self::Skeleton, Self::Dragon];
    pub fn id(self) -> &'static str {
        ["slime", "goblin", "skeleton", "dragon"][self as usize]
    }
    pub fn element(self) -> OrbColor {
        match self {
            Self::Slime => OrbColor::Water,
            Self::Goblin => OrbColor::Wood,
            Self::Skeleton => OrbColor::Dark,
            Self::Dragon => OrbColor::Fire,
        }
    }
    /// Without hands a weapon only lends its strength.
    pub fn has_hands(self) -> bool {
        matches!(self, Self::Goblin | Self::Skeleton)
    }
    pub(crate) fn shape(self, stats: &mut Stats) {
        if self == Self::Dragon {
            stats.attack *= 1.15;
            stats.max_hp *= 0.85;
        }
    }
    /// Damage taken, compared to others.
    pub(crate) fn softness(self) -> f32 {
        if self == Self::Slime {
            0.85
        } else {
            1.0
        }
    }
    /// What `n` gathered pieces turn into.
    pub(crate) fn gathered(self, n: u32) -> u32 {
        if self == Self::Goblin {
            n + (n + 3) / 7
        } else {
            n
        }
    }
}
