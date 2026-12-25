//! Skill catalog: 90 skills, 15 per element (Fire/Wood/Water/Earth/Light/Dark).
//! Names are i18n keys `skill.<id>`; display text lives in language files.
use crate::orb::OrbColor;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EffectKind { Damage, Heal, Shield, Control, Buff }

#[derive(Clone, Copy, Debug)]
pub struct SkillDef { pub id: &'static str, pub element: OrbColor,
    /// Tier 1-5; higher tiers need more proficiency to unlock/merge.
    pub tier: u8, pub effect: EffectKind, pub power: f32,
    /// Proficiency level required before this skill can be merge material.
    pub merge_threshold: u8 }

pub const SKILL_CATALOG: &[SkillDef] = &[
    // Fire: 15 skills
    SkillDef { id: "fireball", element: OrbColor::Fire, tier: 1, effect: EffectKind::Damage, power: 12.0, merge_threshold: 4 },
    SkillDef { id: "temperature_control", element: OrbColor::Fire, tier: 1, effect: EffectKind::Buff, power: 14.0, merge_threshold: 4 },
    SkillDef { id: "ember_spark", element: OrbColor::Fire, tier: 1, effect: EffectKind::Damage, power: 21.6, merge_threshold: 4 },
    SkillDef { id: "flame_arrow", element: OrbColor::Fire, tier: 2, effect: EffectKind::Damage, power: 26.4, merge_threshold: 4 },
    SkillDef { id: "forge_heat", element: OrbColor::Fire, tier: 2, effect: EffectKind::Buff, power: 26.0, merge_threshold: 4 },
    SkillDef { id: "burn_ward", element: OrbColor::Fire, tier: 2, effect: EffectKind::Shield, power: 30.0, merge_threshold: 4 },
    SkillDef { id: "explosion_spark", element: OrbColor::Fire, tier: 3, effect: EffectKind::Damage, power: 40.8, merge_threshold: 4 },
    SkillDef { id: "flame_shield", element: OrbColor::Fire, tier: 3, effect: EffectKind::Shield, power: 38.0, merge_threshold: 4 },
    SkillDef { id: "campfire_blessing", element: OrbColor::Fire, tier: 3, effect: EffectKind::Heal, power: 42.0, merge_threshold: 4 },
    SkillDef { id: "magma_fist", element: OrbColor::Fire, tier: 4, effect: EffectKind::Damage, power: 55.2, merge_threshold: 4 },
    SkillDef { id: "weakness_sight", element: OrbColor::Fire, tier: 4, effect: EffectKind::Control, power: 50.0, merge_threshold: 4 },
    SkillDef { id: "meteor_shower", element: OrbColor::Fire, tier: 4, effect: EffectKind::Damage, power: 64.8, merge_threshold: 4 },
    SkillDef { id: "phoenix_feather", element: OrbColor::Fire, tier: 5, effect: EffectKind::Heal, power: 58.0, merge_threshold: 4 },
    SkillDef { id: "dragon_breath", element: OrbColor::Fire, tier: 5, effect: EffectKind::Damage, power: 74.4, merge_threshold: 4 },
    SkillDef { id: "inferno_wave", element: OrbColor::Fire, tier: 5, effect: EffectKind::Damage, power: 79.2, merge_threshold: 4 },
    // Wood: 15 skills
    SkillDef { id: "cooking", element: OrbColor::Wood, tier: 1, effect: EffectKind::Heal, power: 10.0, merge_threshold: 4 },
    SkillDef { id: "scent_mask", element: OrbColor::Wood, tier: 1, effect: EffectKind::Buff, power: 14.0, merge_threshold: 4 },
    SkillDef { id: "herb_gathering", element: OrbColor::Wood, tier: 1, effect: EffectKind::Buff, power: 18.0, merge_threshold: 4 },
    SkillDef { id: "vine_bind", element: OrbColor::Wood, tier: 2, effect: EffectKind::Control, power: 22.0, merge_threshold: 4 },
    SkillDef { id: "seed_shot", element: OrbColor::Wood, tier: 2, effect: EffectKind::Damage, power: 31.2, merge_threshold: 4 },
    SkillDef { id: "thorn_armor", element: OrbColor::Wood, tier: 2, effect: EffectKind::Shield, power: 30.0, merge_threshold: 4 },
    SkillDef { id: "poison_spore", element: OrbColor::Wood, tier: 3, effect: EffectKind::Control, power: 34.0, merge_threshold: 4 },
    SkillDef { id: "beast_calming", element: OrbColor::Wood, tier: 3, effect: EffectKind::Control, power: 38.0, merge_threshold: 4 },
    SkillDef { id: "bamboo_spear", element: OrbColor::Wood, tier: 3, effect: EffectKind::Damage, power: 50.4, merge_threshold: 4 },
    SkillDef { id: "flower_fragrance", element: OrbColor::Wood, tier: 4, effect: EffectKind::Shield, power: 46.0, merge_threshold: 4 },
    SkillDef { id: "growth_blessing", element: OrbColor::Wood, tier: 4, effect: EffectKind::Buff, power: 50.0, merge_threshold: 4 },
    SkillDef { id: "forest_healing", element: OrbColor::Wood, tier: 4, effect: EffectKind::Heal, power: 54.0, merge_threshold: 4 },
    SkillDef { id: "medicinal_food", element: OrbColor::Wood, tier: 5, effect: EffectKind::Heal, power: 58.0, merge_threshold: 4 },
    SkillDef { id: "tree_guardian", element: OrbColor::Wood, tier: 5, effect: EffectKind::Shield, power: 62.0, merge_threshold: 4 },
    SkillDef { id: "world_tree_prayer", element: OrbColor::Wood, tier: 5, effect: EffectKind::Heal, power: 66.0, merge_threshold: 4 },
    // Water: 15 skills
    SkillDef { id: "water_jet", element: OrbColor::Water, tier: 1, effect: EffectKind::Damage, power: 12.0, merge_threshold: 4 },
    SkillDef { id: "healing_spring", element: OrbColor::Water, tier: 1, effect: EffectKind::Heal, power: 14.0, merge_threshold: 4 },
    SkillDef { id: "ice_shard", element: OrbColor::Water, tier: 1, effect: EffectKind::Damage, power: 21.6, merge_threshold: 4 },
    SkillDef { id: "rain_blessing", element: OrbColor::Water, tier: 2, effect: EffectKind::Buff, power: 22.0, merge_threshold: 4 },
    SkillDef { id: "mist_veil", element: OrbColor::Water, tier: 2, effect: EffectKind::Buff, power: 26.0, merge_threshold: 4 },
    SkillDef { id: "purification", element: OrbColor::Water, tier: 2, effect: EffectKind::Heal, power: 30.0, merge_threshold: 4 },
    SkillDef { id: "fishing_luck", element: OrbColor::Water, tier: 3, effect: EffectKind::Buff, power: 34.0, merge_threshold: 4 },
    SkillDef { id: "frost_bind", element: OrbColor::Water, tier: 3, effect: EffectKind::Control, power: 38.0, merge_threshold: 4 },
    SkillDef { id: "water_shield", element: OrbColor::Water, tier: 3, effect: EffectKind::Shield, power: 42.0, merge_threshold: 4 },
    SkillDef { id: "river_current", element: OrbColor::Water, tier: 4, effect: EffectKind::Damage, power: 55.2, merge_threshold: 4 },
    SkillDef { id: "steam_burst", element: OrbColor::Water, tier: 4, effect: EffectKind::Damage, power: 60.0, merge_threshold: 4 },
    SkillDef { id: "hot_spring_therapy", element: OrbColor::Water, tier: 4, effect: EffectKind::Heal, power: 54.0, merge_threshold: 4 },
    SkillDef { id: "tidal_wave", element: OrbColor::Water, tier: 5, effect: EffectKind::Damage, power: 69.6, merge_threshold: 4 },
    SkillDef { id: "blizzard", element: OrbColor::Water, tier: 5, effect: EffectKind::Control, power: 62.0, merge_threshold: 4 },
    SkillDef { id: "ocean_prayer", element: OrbColor::Water, tier: 5, effect: EffectKind::Heal, power: 66.0, merge_threshold: 4 },
    // Earth: 15 skills
    SkillDef { id: "stone_wall", element: OrbColor::Earth, tier: 1, effect: EffectKind::Shield, power: 10.0, merge_threshold: 4 },
    SkillDef { id: "material_analysis", element: OrbColor::Earth, tier: 1, effect: EffectKind::Buff, power: 14.0, merge_threshold: 4 },
    SkillDef { id: "rock_throw", element: OrbColor::Earth, tier: 1, effect: EffectKind::Damage, power: 21.6, merge_threshold: 4 },
    SkillDef { id: "mining_sense", element: OrbColor::Earth, tier: 2, effect: EffectKind::Buff, power: 22.0, merge_threshold: 4 },
    SkillDef { id: "earth_shield", element: OrbColor::Earth, tier: 2, effect: EffectKind::Shield, power: 26.0, merge_threshold: 4 },
    SkillDef { id: "clay_golem", element: OrbColor::Earth, tier: 2, effect: EffectKind::Shield, power: 30.0, merge_threshold: 4 },
    SkillDef { id: "harvest_blessing", element: OrbColor::Earth, tier: 3, effect: EffectKind::Buff, power: 34.0, merge_threshold: 4 },
    SkillDef { id: "sandstorm", element: OrbColor::Earth, tier: 3, effect: EffectKind::Control, power: 38.0, merge_threshold: 4 },
    SkillDef { id: "crystal_spike", element: OrbColor::Earth, tier: 3, effect: EffectKind::Damage, power: 50.4, merge_threshold: 4 },
    SkillDef { id: "foundation_building", element: OrbColor::Earth, tier: 4, effect: EffectKind::Buff, power: 46.0, merge_threshold: 4 },
    SkillDef { id: "gravity_press", element: OrbColor::Earth, tier: 4, effect: EffectKind::Control, power: 50.0, merge_threshold: 4 },
    SkillDef { id: "gem_appraisal", element: OrbColor::Earth, tier: 4, effect: EffectKind::Buff, power: 54.0, merge_threshold: 4 },
    SkillDef { id: "earthquake", element: OrbColor::Earth, tier: 5, effect: EffectKind::Damage, power: 69.6, merge_threshold: 4 },
    SkillDef { id: "mountain_guardian", element: OrbColor::Earth, tier: 5, effect: EffectKind::Shield, power: 62.0, merge_threshold: 4 },
    SkillDef { id: "terraforming", element: OrbColor::Earth, tier: 5, effect: EffectKind::Control, power: 66.0, merge_threshold: 4 },
    // Light: 15 skills
    SkillDef { id: "heal", element: OrbColor::Light, tier: 1, effect: EffectKind::Heal, power: 10.0, merge_threshold: 4 },
    SkillDef { id: "calm_aura", element: OrbColor::Light, tier: 1, effect: EffectKind::Control, power: 14.0, merge_threshold: 4 },
    SkillDef { id: "light_arrow", element: OrbColor::Light, tier: 1, effect: EffectKind::Damage, power: 21.6, merge_threshold: 4 },
    SkillDef { id: "blessing", element: OrbColor::Light, tier: 2, effect: EffectKind::Buff, power: 22.0, merge_threshold: 4 },
    SkillDef { id: "holy_shield", element: OrbColor::Light, tier: 2, effect: EffectKind::Shield, power: 26.0, merge_threshold: 4 },
    SkillDef { id: "sunbeam", element: OrbColor::Light, tier: 2, effect: EffectKind::Damage, power: 36.0, merge_threshold: 4 },
    SkillDef { id: "truth_sight", element: OrbColor::Light, tier: 3, effect: EffectKind::Buff, power: 34.0, merge_threshold: 4 },
    SkillDef { id: "festival_light", element: OrbColor::Light, tier: 3, effect: EffectKind::Buff, power: 38.0, merge_threshold: 4 },
    SkillDef { id: "holy_purification", element: OrbColor::Light, tier: 3, effect: EffectKind::Heal, power: 42.0, merge_threshold: 4 },
    SkillDef { id: "angel_wings", element: OrbColor::Light, tier: 4, effect: EffectKind::Buff, power: 46.0, merge_threshold: 4 },
    SkillDef { id: "barrier_of_dawn", element: OrbColor::Light, tier: 4, effect: EffectKind::Shield, power: 50.0, merge_threshold: 4 },
    SkillDef { id: "miracle_feast", element: OrbColor::Light, tier: 4, effect: EffectKind::Heal, power: 54.0, merge_threshold: 4 },
    SkillDef { id: "resurrection_light", element: OrbColor::Light, tier: 5, effect: EffectKind::Heal, power: 58.0, merge_threshold: 4 },
    SkillDef { id: "goddess_prayer", element: OrbColor::Light, tier: 5, effect: EffectKind::Heal, power: 62.0, merge_threshold: 4 },
    SkillDef { id: "balance_scale", element: OrbColor::Light, tier: 5, effect: EffectKind::Damage, power: 79.2, merge_threshold: 4 },
    // Dark: 15 skills
    SkillDef { id: "appraisal", element: OrbColor::Dark, tier: 1, effect: EffectKind::Buff, power: 10.0, merge_threshold: 4 },
    SkillDef { id: "night_vision", element: OrbColor::Dark, tier: 1, effect: EffectKind::Buff, power: 14.0, merge_threshold: 4 },
    SkillDef { id: "shadow_step", element: OrbColor::Dark, tier: 1, effect: EffectKind::Buff, power: 18.0, merge_threshold: 4 },
    SkillDef { id: "shadow_bolt", element: OrbColor::Dark, tier: 2, effect: EffectKind::Damage, power: 26.4, merge_threshold: 4 },
    SkillDef { id: "curse_weaken", element: OrbColor::Dark, tier: 2, effect: EffectKind::Control, power: 26.0, merge_threshold: 4 },
    SkillDef { id: "sleep_mist", element: OrbColor::Dark, tier: 2, effect: EffectKind::Control, power: 30.0, merge_threshold: 4 },
    SkillDef { id: "stealth", element: OrbColor::Dark, tier: 3, effect: EffectKind::Buff, power: 34.0, merge_threshold: 4 },
    SkillDef { id: "fear_aura", element: OrbColor::Dark, tier: 3, effect: EffectKind::Control, power: 38.0, merge_threshold: 4 },
    SkillDef { id: "monster_taming", element: OrbColor::Dark, tier: 3, effect: EffectKind::Control, power: 42.0, merge_threshold: 4 },
    SkillDef { id: "soul_drain", element: OrbColor::Dark, tier: 4, effect: EffectKind::Damage, power: 55.2, merge_threshold: 4 },
    SkillDef { id: "devour", element: OrbColor::Dark, tier: 4, effect: EffectKind::Damage, power: 60.0, merge_threshold: 4 },
    SkillDef { id: "naming_blessing", element: OrbColor::Dark, tier: 4, effect: EffectKind::Buff, power: 54.0, merge_threshold: 4 },
    SkillDef { id: "moonlight_veil", element: OrbColor::Dark, tier: 5, effect: EffectKind::Shield, power: 58.0, merge_threshold: 4 },
    SkillDef { id: "void_rift", element: OrbColor::Dark, tier: 5, effect: EffectKind::Damage, power: 74.4, merge_threshold: 4 },
    SkillDef { id: "eclipse", element: OrbColor::Dark, tier: 5, effect: EffectKind::Damage, power: 79.2, merge_threshold: 4 },
];

/// Cross-element merge/evolution recipes (a, b, result); each element
/// participates in at least two. Result skills are in the catalog.
pub const SKILL_RECIPES: &[(&str, &str, &str)] = &[
    ("cooking", "heal", "medicinal_food"),
    ("fireball", "appraisal", "weakness_sight"),
    ("temperature_control", "water_jet", "steam_burst"),
    ("flame_shield", "stone_wall", "magma_fist"),
    ("vine_bind", "rain_blessing", "growth_blessing"),
    ("herb_gathering", "heal", "forest_healing"),
    ("ice_shard", "shadow_step", "moonlight_veil"),
    ("stone_wall", "holy_shield", "barrier_of_dawn"),
    ("mining_sense", "appraisal", "gem_appraisal"),
    ("light_arrow", "shadow_bolt", "eclipse"),
    ("campfire_blessing", "cooking", "miracle_feast"),
];

pub fn skill_def(id: &str) -> Option<&'static SkillDef> {
    SKILL_CATALOG.iter().find(|s| s.id == id)
}
pub fn skills_of(element: OrbColor) -> impl Iterator<Item = &'static SkillDef> {
    SKILL_CATALOG.iter().filter(move |s| s.element == element)
}

#[cfg(test)] mod tests { use super::*;
    #[test] fn ninety_skills_fifteen_per_element() {
        assert_eq!(SKILL_CATALOG.len(), 90);
        for e in OrbColor::ALL {
            let n = skills_of(e).count();
            assert!((10..=20).contains(&n), "{e:?} has {n}");
            assert_eq!(n, 15); }
        let mut ids: Vec<_> = SKILL_CATALOG.iter().map(|s| s.id).collect();
        ids.sort(); ids.dedup(); assert_eq!(ids.len(), 90); }
    #[test] fn recipes_cross_element_each_element_twice() {
        for (a, b, r) in SKILL_RECIPES {
            let (da, db) = (skill_def(a).unwrap(), skill_def(b).unwrap());
            assert_ne!(da.element, db.element);
            assert!(skill_def(r).is_some()); }
        for e in OrbColor::ALL {
            let n = SKILL_RECIPES.iter().filter(|(a, b, _)|
                skill_def(a).unwrap().element == e
                || skill_def(b).unwrap().element == e).count();
            assert!(n >= 2, "{e:?} in {n} recipes"); }
        assert!(SKILL_RECIPES.contains(&("cooking", "heal", "medicinal_food"))); } }
