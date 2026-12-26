//! Whose body the hero has in the monster story and in the god's. It changes
//! the looks, the first skill and one small thing in play; the story is the
//! same for all of them.
use crate::{level::Stats, orb::OrbColor, skill_tree::BranchBonus};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form {
    Slime,
    Goblin,
    Skeleton,
    Dragon,
    /// A god without a body, until someone lends theirs.
    Lamp,
    Noah,
    Guru,
    Mira,
}
/// Share of the health a skeleton stands up with again.
pub const SECOND_WIND: f32 = 0.35;

impl Form {
    /// The monsters, in the order of the choice.
    pub const ALL: [Self; 4] = [Self::Slime, Self::Goblin, Self::Skeleton, Self::Dragon];
    /// Those who can act for the god, in the order of the choice.
    pub const AGENTS: [Self; 3] = [Self::Noah, Self::Guru, Self::Mira];
    pub fn id(self) -> &'static str {
        [
            "slime", "goblin", "skeleton", "dragon", "lamp", "noah", "guru", "mira",
        ][self as usize]
    }
    /// Text key of what it is called.
    pub fn name_key(self) -> &'static str {
        match self {
            Self::Slime => "m1.pool.a",
            Self::Goblin => "m1.pool.b",
            Self::Skeleton => "m1.pool.c",
            Self::Dragon => "m1.pool.d",
            Self::Lamp => "npc.hero",
            Self::Noah => "npc.noah",
            Self::Guru => "npc.guru",
            Self::Mira => "npc.mira",
        }
    }
    pub fn element(self) -> OrbColor {
        match self {
            Self::Slime => OrbColor::Water,
            Self::Goblin => OrbColor::Wood,
            Self::Skeleton | Self::Guru => OrbColor::Dark,
            Self::Dragon | Self::Mira => OrbColor::Fire,
            Self::Lamp | Self::Noah => OrbColor::Light,
        }
    }
    /// Without hands a weapon only lends its strength.
    pub fn has_hands(self) -> bool {
        !matches!(self, Self::Slime | Self::Dragon | Self::Lamp)
    }
    pub(crate) fn shape(self, stats: &mut Stats) {
        match self {
            Self::Dragon => {
                stats.attack *= 1.15;
                stats.max_hp *= 0.85;
            }
            Self::Noah => stats.max_hp *= 1.2,
            _ => {}
        }
    }
    /// The old shaman knows how to get more out of a skill.
    pub(crate) fn teach(self, bonuses: &mut BranchBonus) {
        if self == Self::Guru {
            bonuses.skill_damage_mult *= 1.2;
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
    /// Share of the full health that comes back with every calmed opponent:
    /// the cook always carries a bite to eat.
    pub(crate) fn snack(self) -> f32 {
        if self == Self::Mira {
            0.08
        } else {
            0.0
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
