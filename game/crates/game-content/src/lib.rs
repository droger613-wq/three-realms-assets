//! Static game data definitions. Names are i18n keys, never display text.
//! Data files live in data/*.json and are embedded at compile time for Phase 0.
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RaceDef {
    pub id: String,
    pub name_key: String,
    pub model: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SkillDef {
    pub id: String,
    pub name_key: String,
    pub color: String,
    pub tier: u8,
    pub effect: String,
    pub power: f32,
    pub merge_threshold: u8,
    /// Basic weapon kind for martial skills; None = any weapon.
    #[serde(default)]
    pub weapon: Option<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SkillRecipeDef {
    pub a: String,
    pub b: String,
    pub result: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WeaponDef {
    pub id: String,
    pub name_key: String,
    pub kind: String,
    pub model: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TreeNodeDef {
    pub id: String,
    pub skill_id: Option<String>,
    pub prereq: Option<String>,
    pub cost: u32,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SkillTreeDef {
    pub id: String,
    pub kind: String,
    pub nodes: Vec<TreeNodeDef>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BuildingDef {
    pub id: String,
    pub name_key: String,
    pub model: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct InitialSkillDef {
    pub element: String,
    pub skill: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct EvolutionChainDef {
    pub element: String,
    pub chain: Vec<String>,
    pub keeps_previous: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MartialEvolutionDef {
    pub starter: String,
    pub body_art: String,
    pub weapon_arts: Vec<String>,
    pub choose_one_weapon_locked: bool,
    pub body_art_kept: bool,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Content {
    pub races: Vec<RaceDef>,
    pub skills: Vec<SkillDef>,
    pub weapons: Vec<WeaponDef>,
    pub buildings: Vec<BuildingDef>,
    #[serde(default)]
    pub skill_recipes: Vec<SkillRecipeDef>,
    #[serde(default)]
    pub skill_trees: Vec<SkillTreeDef>,
    #[serde(default)]
    pub initial_skills: Vec<InitialSkillDef>,
    #[serde(default)]
    pub evolution_chains: Vec<EvolutionChainDef>,
    pub martial_evolution: Option<MartialEvolutionDef>,
}
impl Content {
    pub fn embedded() -> Self {
        serde_json::from_str(include_str!("../data/content.json")).expect("content.json valid")
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn content_loads() {
        let c = Content::embedded();
        assert!(c.races.len() >= 4);
        assert_eq!(c.skills.len(), 137);
        assert_eq!(c.skills.iter().filter(|s| s.tier == 0).count(), 25);
        for color in ["Fire", "Wood", "Water", "Earth", "Light", "Dark", "Wind"] {
            let n = c.skills.iter().filter(|s| s.color == color).count();
            assert!((15..=20).contains(&n), "{color} has {n}");
        }
        assert!(c
            .skills
            .iter()
            .all(|s| s.name_key == format!("skill.{}", s.id)
                && s.tier <= 5
                && s.power > 0.0
                && s.merge_threshold >= 2));
        assert!(c.skill_recipes.len() >= 37);
        assert_eq!(c.skill_trees.len(), 15);
        assert_eq!(
            c.skill_trees.iter().filter(|t| t.kind == "Martial").count(),
            8
        );
        assert_eq!(
            c.skill_trees.iter().filter(|t| t.kind == "Element").count(),
            7
        );
        assert!(c
            .skill_recipes
            .iter()
            .any(|r| r.a == "cooking" && r.b == "heal" && r.result == "medicinal_food"));
        let colors: Vec<&str> = c.skills[..6].iter().map(|s| s.color.as_str()).collect();
        assert_eq!(colors, ["Fire", "Wood", "Water", "Earth", "Light", "Dark"]);
        assert!(c.races.iter().all(|r| r.name_key.starts_with("race.")));
        // 8 martial arts: no element (color "None"), one per weapon.
        let martial: Vec<_> = c
            .skills
            .iter()
            .filter(|s| s.weapon.is_some())
            .map(|s| {
                (
                    s.color.as_str(),
                    s.weapon.as_deref().unwrap(),
                    s.id.as_str(),
                )
            })
            .collect();
        assert_eq!(
            martial,
            [
                ("None", "sword", "sword_art"),
                ("None", "bow", "bow_art"),
                ("None", "hammer", "hammer_art"),
                ("None", "whip", "whip_art"),
                ("None", "spear", "spear_art"),
                ("None", "axe", "axe_art"),
                ("None", "staff", "staff_art"),
                ("None", "fist", "body_art")
            ]
        );
        // Fixed initials + evolution chains keep previous abilities.
        let initials: Vec<_> = c.initial_skills.iter().map(|i| i.skill.as_str()).collect();
        assert_eq!(
            initials,
            [
                "temperature_control",
                "water_storage",
                "packing_knot",
                "pottery",
                "swift_walk",
                "keen_senses",
                "puppet_play"
            ]
        );
        assert_eq!(c.evolution_chains.len(), 7);
        assert!(c
            .evolution_chains
            .iter()
            .all(|e| e.keeps_previous && e.chain.len() == 5));
        let m = c.martial_evolution.as_ref().unwrap();
        assert_eq!(m.starter, "gymnastics");
        assert!(m.choose_one_weapon_locked && m.body_art_kept);
        assert_eq!(m.weapon_arts.len(), 7);
    }
}
