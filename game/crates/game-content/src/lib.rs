//! Static game data definitions. Names are i18n keys, never display text.
//! Data files live in data/*.json and are embedded at compile time for Phase 0.
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RaceDef { pub id: String, pub name_key: String, pub model: String }
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SkillDef { pub id: String, pub name_key: String, pub color: String }
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WeaponDef { pub id: String, pub name_key: String, pub kind: String, pub model: String }
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BuildingDef { pub id: String, pub name_key: String, pub model: String }

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Content {
    pub races: Vec<RaceDef>, pub skills: Vec<SkillDef>,
    pub weapons: Vec<WeaponDef>, pub buildings: Vec<BuildingDef>,
}
impl Content {
    pub fn embedded() -> Self {
        serde_json::from_str(include_str!("../data/content.json")).expect("content.json valid")
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn content_loads() {
        let c = Content::embedded();
        assert!(c.races.len() >= 4 && c.skills.len() >= 12);
        let colors: Vec<&str> = c.skills[..6].iter().map(|s| s.color.as_str()).collect();
        assert_eq!(colors, ["Fire", "Wood", "Water", "Earth", "Light", "Dark"]);
        assert!(c.races.iter().all(|r| r.name_key.starts_with("race.")));
    }
}
