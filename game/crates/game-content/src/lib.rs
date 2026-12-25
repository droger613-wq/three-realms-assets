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
        assert_eq!(c.skills.len(), 113);
        for color in ["Fire", "Wood", "Water", "Earth", "Light", "Dark", "Wind"] {
            let n = c.skills.iter().filter(|s| s.color == color).count();
            assert!((15..=20).contains(&n), "{color} has {n}"); assert_eq!(n, 16); }
        assert!(c.skills.iter().all(|s| s.name_key == format!("skill.{}", s.id)
            && (1..=5).contains(&s.tier) && s.power > 0.0 && s.merge_threshold == 4));
        assert!(c.skill_recipes.len() >= 13);
        assert!(c.skill_recipes.iter().any(|r| r.a == "cooking"
            && r.b == "heal" && r.result == "medicinal_food"));
        let colors: Vec<&str> = c.skills[..6].iter().map(|s| s.color.as_str()).collect();
        assert_eq!(colors, ["Fire", "Wood", "Water", "Earth", "Light", "Dark"]);
        assert!(c.races.iter().all(|r| r.name_key.starts_with("race.")));
        // One representative martial weapon per attribute (wind included);
        // body art alone sits outside the seven orb colors.
        let martial: Vec<_> = c.skills.iter().filter(|s| s.weapon.is_some())
            .map(|s| (s.color.as_str(), s.weapon.as_deref().unwrap(), s.id.as_str()))
            .collect();
        assert_eq!(martial, [("Fire", "sword", "flame_sword"),
            ("Water", "bow", "water_bow"), ("Earth", "hammer", "earth_hammer"),
            ("Light", "spear", "holy_spear"), ("Dark", "axe", "dark_axe"),
            ("Wood", "staff", "wood_staff"), ("Wind", "whip", "wind_whip"),
            ("Body", "fist", "body_art")]); }
}
