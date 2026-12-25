//! Static game data definitions. Names are i18n keys, never display text.
//! Data files live in data/*.json and are embedded at compile time for Phase 0.
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RaceDef { pub id: String, pub name_key: String, pub model: String }
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SkillDef { pub id: String, pub name_key: String, pub color: String,
    pub tier: u8, pub effect: String, pub power: f32, pub merge_threshold: u8,
    /// Basic weapon kind for martial skills; None = any weapon.
    #[serde(default)] pub weapon: Option<String> }
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SkillRecipeDef { pub a: String, pub b: String, pub result: String }
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WeaponDef { pub id: String, pub name_key: String, pub kind: String, pub model: String }
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BuildingDef { pub id: String, pub name_key: String, pub model: String }

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Content {
    pub races: Vec<RaceDef>, pub skills: Vec<SkillDef>,
    pub weapons: Vec<WeaponDef>, pub buildings: Vec<BuildingDef>,
    #[serde(default)] pub skill_recipes: Vec<SkillRecipeDef>,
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
        assert!(c.races.len() >= 4);
        assert_eq!(c.skills.len(), 120);
        for color in ["Fire", "Wood", "Water", "Earth", "Light", "Dark"] {
            let n = c.skills.iter().filter(|s| s.color == color).count();
            assert!((10..=20).contains(&n), "{color} has {n}"); assert_eq!(n, 20); }
        assert!(c.skills.iter().all(|s| s.name_key == format!("skill.{}", s.id)
            && (1..=5).contains(&s.tier) && s.power > 0.0 && s.merge_threshold == 4));
        assert!(c.skill_recipes.len() >= 12 - 1);
        assert!(c.skill_recipes.iter().any(|r| r.a == "cooking"
            && r.b == "heal" && r.result == "medicinal_food"));
        let colors: Vec<&str> = c.skills[..6].iter().map(|s| s.color.as_str()).collect();
        assert_eq!(colors, ["Fire", "Wood", "Water", "Earth", "Light", "Dark"]);
        assert!(c.races.iter().all(|r| r.name_key.starts_with("race.")));
        // Every element x every basic weapon has at least one martial skill.
        assert_eq!(c.weapons.len(), 10);
        for color in ["Fire", "Wood", "Water", "Earth", "Light", "Dark"] {
            for w in &c.weapons {
                assert!(c.skills.iter().any(|s| s.color == color
                    && s.weapon.as_deref() == Some(w.kind.as_str())),
                    "{color} x {} missing", w.kind); } }
    }
}
