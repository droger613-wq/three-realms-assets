//! Static data the rules do not need: races, weapon and building models.
//! Names are i18n keys, never display text.
//!
//! Skills, recipes, evolution chains and skill trees live only in
//! `game_core::skill_catalog` and `game_core::skill_tree`. They used to be
//! copied here as well and two values had already drifted apart.
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RaceDef {
    pub id: String,
    pub name_key: String,
    pub model: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WeaponDef {
    pub id: String,
    pub name_key: String,
    pub kind: String,
    pub model: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BuildingDef {
    pub id: String,
    pub name_key: String,
    pub model: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Content {
    pub races: Vec<RaceDef>,
    pub weapons: Vec<WeaponDef>,
    pub buildings: Vec<BuildingDef>,
}
impl Content {
    pub fn embedded() -> Self {
        serde_json::from_str(include_str!("../data/content.json")).expect("content.json is valid")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use game_core::weapon::WeaponKind;

    #[test]
    fn content_matches_the_rules() {
        let c = Content::embedded();
        assert!(c.races.len() >= 4);
        assert!(c.races.iter().all(|r| r.name_key.starts_with("race.")));
        assert!(!c.buildings.is_empty());
        for kind in WeaponKind::ALL {
            assert!(c.weapons.iter().any(|w| w.kind == kind.id()), "{kind:?}");
        }
    }
}
