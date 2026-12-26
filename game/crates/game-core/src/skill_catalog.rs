//! Skill catalog: 137 skills. Fixed starters (Droger 2026-12-25):
//! fire=temperature control, water=water storage, wood=packing,
//! earth=pottery, wind=swift walking, light=keen senses,
//! dark=puppetry; plus gymnastics as the only martial starter.
//! Each initial evolves along its chain into stronger magic while
//! KEEPING every earlier ability (evolution adds, never replaces).
//! Martial: gymnastics -> body art -> choose ONE weapon art to
//! specialize in (locked). Any-color clears feed the martial pool.
//! Names are i18n keys `skill.<id>`; display text lives in language files.
use crate::{orb::OrbColor, weapon::WeaponKind};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EffectKind {
    Damage,
    Heal,
    Shield,
    Control,
    Buff,
}

#[derive(Clone, Copy, Debug)]
pub struct SkillDef {
    pub id: &'static str,
    pub element: Option<OrbColor>,
    /// Tier 1-5; higher tiers need more proficiency to unlock/merge.
    pub tier: u8,
    pub effect: EffectKind,
    pub power: f32,
    /// Basic weapon this martial skill requires; None = usable with any weapon.
    pub weapon: Option<WeaponKind>,
    /// Proficiency level required before this skill can be merge material.
    pub merge_threshold: u8,
}

#[rustfmt::skip]
pub const SKILL_CATALOG: &[SkillDef] = &[
    // Fire: 15 skills
    SkillDef { id: "fireball", element: Some(OrbColor::Fire), tier: 1, effect: EffectKind::Damage, power: 12.0, weapon: None, merge_threshold: 4 },
    SkillDef { id: "temperature_control", element: Some(OrbColor::Fire), tier: 0, effect: EffectKind::Buff, power: 2.0, weapon: None, merge_threshold: 2 },
    SkillDef { id: "ember_spark", element: Some(OrbColor::Fire), tier: 1, effect: EffectKind::Damage, power: 21.6, weapon: None, merge_threshold: 4 },
    SkillDef { id: "flame_arrow", element: Some(OrbColor::Fire), tier: 2, effect: EffectKind::Damage, power: 26.4, weapon: None, merge_threshold: 5 },
    SkillDef { id: "forge_heat", element: Some(OrbColor::Fire), tier: 2, effect: EffectKind::Buff, power: 26.0, weapon: None, merge_threshold: 5 },
    SkillDef { id: "burn_ward", element: Some(OrbColor::Fire), tier: 2, effect: EffectKind::Shield, power: 30.0, weapon: None, merge_threshold: 5 },
    SkillDef { id: "explosion_spark", element: Some(OrbColor::Fire), tier: 3, effect: EffectKind::Damage, power: 40.8, weapon: None, merge_threshold: 6 },
    SkillDef { id: "flame_shield", element: Some(OrbColor::Fire), tier: 3, effect: EffectKind::Shield, power: 38.0, weapon: None, merge_threshold: 6 },
    SkillDef { id: "campfire_blessing", element: Some(OrbColor::Fire), tier: 3, effect: EffectKind::Heal, power: 42.0, weapon: None, merge_threshold: 6 },
    SkillDef { id: "magma_fist", element: Some(OrbColor::Fire), tier: 4, effect: EffectKind::Damage, power: 55.2, weapon: None, merge_threshold: 7 },
    SkillDef { id: "weakness_sight", element: Some(OrbColor::Fire), tier: 4, effect: EffectKind::Control, power: 50.0, weapon: None, merge_threshold: 7 },
    SkillDef { id: "meteor_shower", element: Some(OrbColor::Fire), tier: 4, effect: EffectKind::Damage, power: 64.8, weapon: None, merge_threshold: 7 },
    SkillDef { id: "phoenix_feather", element: Some(OrbColor::Fire), tier: 5, effect: EffectKind::Heal, power: 58.0, weapon: None, merge_threshold: 8 },
    SkillDef { id: "dragon_breath", element: Some(OrbColor::Fire), tier: 5, effect: EffectKind::Damage, power: 74.4, weapon: None, merge_threshold: 8 },
    SkillDef { id: "inferno_wave", element: Some(OrbColor::Fire), tier: 5, effect: EffectKind::Damage, power: 79.2, weapon: None, merge_threshold: 8 },
    // Wood: 15 skills
    SkillDef { id: "cooking", element: Some(OrbColor::Wood), tier: 1, effect: EffectKind::Heal, power: 10.0, weapon: None, merge_threshold: 4 },
    SkillDef { id: "scent_mask", element: Some(OrbColor::Wood), tier: 1, effect: EffectKind::Buff, power: 14.0, weapon: None, merge_threshold: 4 },
    SkillDef { id: "herb_gathering", element: Some(OrbColor::Wood), tier: 1, effect: EffectKind::Buff, power: 18.0, weapon: None, merge_threshold: 4 },
    SkillDef { id: "vine_bind", element: Some(OrbColor::Wood), tier: 2, effect: EffectKind::Control, power: 22.0, weapon: None, merge_threshold: 5 },
    SkillDef { id: "seed_shot", element: Some(OrbColor::Wood), tier: 2, effect: EffectKind::Damage, power: 31.2, weapon: None, merge_threshold: 5 },
    SkillDef { id: "thorn_armor", element: Some(OrbColor::Wood), tier: 2, effect: EffectKind::Shield, power: 30.0, weapon: None, merge_threshold: 5 },
    SkillDef { id: "poison_spore", element: Some(OrbColor::Wood), tier: 3, effect: EffectKind::Control, power: 34.0, weapon: None, merge_threshold: 6 },
    SkillDef { id: "beast_calming", element: Some(OrbColor::Wood), tier: 3, effect: EffectKind::Control, power: 38.0, weapon: None, merge_threshold: 6 },
    SkillDef { id: "bamboo_spear", element: Some(OrbColor::Wood), tier: 3, effect: EffectKind::Damage, power: 50.4, weapon: None, merge_threshold: 6 },
    SkillDef { id: "flower_fragrance", element: Some(OrbColor::Wood), tier: 4, effect: EffectKind::Shield, power: 46.0, weapon: None, merge_threshold: 7 },
    SkillDef { id: "growth_blessing", element: Some(OrbColor::Wood), tier: 4, effect: EffectKind::Buff, power: 50.0, weapon: None, merge_threshold: 7 },
    SkillDef { id: "forest_healing", element: Some(OrbColor::Wood), tier: 4, effect: EffectKind::Heal, power: 54.0, weapon: None, merge_threshold: 7 },
    SkillDef { id: "medicinal_food", element: Some(OrbColor::Wood), tier: 5, effect: EffectKind::Heal, power: 58.0, weapon: None, merge_threshold: 8 },
    SkillDef { id: "tree_guardian", element: Some(OrbColor::Wood), tier: 5, effect: EffectKind::Shield, power: 62.0, weapon: None, merge_threshold: 8 },
    SkillDef { id: "world_tree_prayer", element: Some(OrbColor::Wood), tier: 5, effect: EffectKind::Heal, power: 66.0, weapon: None, merge_threshold: 8 },
    // Water: 15 skills
    SkillDef { id: "water_jet", element: Some(OrbColor::Water), tier: 1, effect: EffectKind::Damage, power: 12.0, weapon: None, merge_threshold: 4 },
    SkillDef { id: "healing_spring", element: Some(OrbColor::Water), tier: 1, effect: EffectKind::Heal, power: 14.0, weapon: None, merge_threshold: 4 },
    SkillDef { id: "ice_shard", element: Some(OrbColor::Water), tier: 1, effect: EffectKind::Damage, power: 21.6, weapon: None, merge_threshold: 4 },
    SkillDef { id: "rain_blessing", element: Some(OrbColor::Water), tier: 2, effect: EffectKind::Buff, power: 22.0, weapon: None, merge_threshold: 5 },
    SkillDef { id: "mist_veil", element: Some(OrbColor::Water), tier: 2, effect: EffectKind::Buff, power: 26.0, weapon: None, merge_threshold: 5 },
    SkillDef { id: "purification", element: Some(OrbColor::Water), tier: 2, effect: EffectKind::Heal, power: 30.0, weapon: None, merge_threshold: 5 },
    SkillDef { id: "fishing_luck", element: Some(OrbColor::Water), tier: 3, effect: EffectKind::Buff, power: 34.0, weapon: None, merge_threshold: 6 },
    SkillDef { id: "frost_bind", element: Some(OrbColor::Water), tier: 3, effect: EffectKind::Control, power: 38.0, weapon: None, merge_threshold: 6 },
    SkillDef { id: "water_shield", element: Some(OrbColor::Water), tier: 3, effect: EffectKind::Shield, power: 42.0, weapon: None, merge_threshold: 6 },
    SkillDef { id: "river_current", element: Some(OrbColor::Water), tier: 4, effect: EffectKind::Damage, power: 55.2, weapon: None, merge_threshold: 7 },
    SkillDef { id: "steam_burst", element: Some(OrbColor::Water), tier: 4, effect: EffectKind::Damage, power: 60.0, weapon: None, merge_threshold: 7 },
    SkillDef { id: "hot_spring_therapy", element: Some(OrbColor::Water), tier: 4, effect: EffectKind::Heal, power: 54.0, weapon: None, merge_threshold: 7 },
    SkillDef { id: "tidal_wave", element: Some(OrbColor::Water), tier: 5, effect: EffectKind::Damage, power: 69.6, weapon: None, merge_threshold: 8 },
    SkillDef { id: "blizzard", element: Some(OrbColor::Water), tier: 5, effect: EffectKind::Control, power: 62.0, weapon: None, merge_threshold: 8 },
    SkillDef { id: "ocean_prayer", element: Some(OrbColor::Water), tier: 5, effect: EffectKind::Heal, power: 66.0, weapon: None, merge_threshold: 8 },
    // Earth: 15 skills
    SkillDef { id: "stone_wall", element: Some(OrbColor::Earth), tier: 1, effect: EffectKind::Shield, power: 10.0, weapon: None, merge_threshold: 4 },
    SkillDef { id: "material_analysis", element: Some(OrbColor::Earth), tier: 1, effect: EffectKind::Buff, power: 14.0, weapon: None, merge_threshold: 4 },
    SkillDef { id: "rock_throw", element: Some(OrbColor::Earth), tier: 1, effect: EffectKind::Damage, power: 21.6, weapon: None, merge_threshold: 4 },
    SkillDef { id: "mining_sense", element: Some(OrbColor::Earth), tier: 2, effect: EffectKind::Buff, power: 22.0, weapon: None, merge_threshold: 5 },
    SkillDef { id: "earth_shield", element: Some(OrbColor::Earth), tier: 2, effect: EffectKind::Shield, power: 26.0, weapon: None, merge_threshold: 5 },
    SkillDef { id: "clay_golem", element: Some(OrbColor::Earth), tier: 2, effect: EffectKind::Shield, power: 30.0, weapon: None, merge_threshold: 5 },
    SkillDef { id: "harvest_blessing", element: Some(OrbColor::Earth), tier: 3, effect: EffectKind::Buff, power: 34.0, weapon: None, merge_threshold: 6 },
    SkillDef { id: "sandstorm", element: Some(OrbColor::Earth), tier: 3, effect: EffectKind::Control, power: 38.0, weapon: None, merge_threshold: 6 },
    SkillDef { id: "crystal_spike", element: Some(OrbColor::Earth), tier: 3, effect: EffectKind::Damage, power: 50.4, weapon: None, merge_threshold: 6 },
    SkillDef { id: "foundation_building", element: Some(OrbColor::Earth), tier: 4, effect: EffectKind::Buff, power: 46.0, weapon: None, merge_threshold: 7 },
    SkillDef { id: "gravity_press", element: Some(OrbColor::Earth), tier: 4, effect: EffectKind::Control, power: 50.0, weapon: None, merge_threshold: 7 },
    SkillDef { id: "gem_appraisal", element: Some(OrbColor::Earth), tier: 4, effect: EffectKind::Buff, power: 54.0, weapon: None, merge_threshold: 7 },
    SkillDef { id: "earthquake", element: Some(OrbColor::Earth), tier: 5, effect: EffectKind::Damage, power: 69.6, weapon: None, merge_threshold: 8 },
    SkillDef { id: "mountain_guardian", element: Some(OrbColor::Earth), tier: 5, effect: EffectKind::Shield, power: 62.0, weapon: None, merge_threshold: 8 },
    SkillDef { id: "terraforming", element: Some(OrbColor::Earth), tier: 5, effect: EffectKind::Control, power: 66.0, weapon: None, merge_threshold: 8 },
    // Light: 15 skills
    SkillDef { id: "heal", element: Some(OrbColor::Light), tier: 1, effect: EffectKind::Heal, power: 10.0, weapon: None, merge_threshold: 4 },
    SkillDef { id: "calm_aura", element: Some(OrbColor::Light), tier: 1, effect: EffectKind::Control, power: 14.0, weapon: None, merge_threshold: 4 },
    SkillDef { id: "light_arrow", element: Some(OrbColor::Light), tier: 1, effect: EffectKind::Damage, power: 21.6, weapon: None, merge_threshold: 4 },
    SkillDef { id: "blessing", element: Some(OrbColor::Light), tier: 2, effect: EffectKind::Buff, power: 22.0, weapon: None, merge_threshold: 5 },
    SkillDef { id: "holy_shield", element: Some(OrbColor::Light), tier: 2, effect: EffectKind::Shield, power: 26.0, weapon: None, merge_threshold: 5 },
    SkillDef { id: "sunbeam", element: Some(OrbColor::Light), tier: 2, effect: EffectKind::Damage, power: 36.0, weapon: None, merge_threshold: 5 },
    SkillDef { id: "truth_sight", element: Some(OrbColor::Light), tier: 3, effect: EffectKind::Buff, power: 34.0, weapon: None, merge_threshold: 6 },
    SkillDef { id: "festival_light", element: Some(OrbColor::Light), tier: 3, effect: EffectKind::Buff, power: 38.0, weapon: None, merge_threshold: 6 },
    SkillDef { id: "holy_purification", element: Some(OrbColor::Light), tier: 3, effect: EffectKind::Heal, power: 42.0, weapon: None, merge_threshold: 6 },
    SkillDef { id: "angel_wings", element: Some(OrbColor::Light), tier: 4, effect: EffectKind::Buff, power: 46.0, weapon: None, merge_threshold: 7 },
    SkillDef { id: "barrier_of_dawn", element: Some(OrbColor::Light), tier: 4, effect: EffectKind::Shield, power: 50.0, weapon: None, merge_threshold: 7 },
    SkillDef { id: "miracle_feast", element: Some(OrbColor::Light), tier: 4, effect: EffectKind::Heal, power: 54.0, weapon: None, merge_threshold: 7 },
    SkillDef { id: "resurrection_light", element: Some(OrbColor::Light), tier: 5, effect: EffectKind::Heal, power: 58.0, weapon: None, merge_threshold: 8 },
    SkillDef { id: "goddess_prayer", element: Some(OrbColor::Light), tier: 5, effect: EffectKind::Heal, power: 62.0, weapon: None, merge_threshold: 8 },
    SkillDef { id: "balance_scale", element: Some(OrbColor::Light), tier: 5, effect: EffectKind::Damage, power: 79.2, weapon: None, merge_threshold: 8 },
    // Dark: 15 skills
    SkillDef { id: "appraisal", element: Some(OrbColor::Dark), tier: 1, effect: EffectKind::Buff, power: 10.0, weapon: None, merge_threshold: 4 },
    SkillDef { id: "night_vision", element: Some(OrbColor::Dark), tier: 1, effect: EffectKind::Buff, power: 14.0, weapon: None, merge_threshold: 4 },
    SkillDef { id: "shadow_step", element: Some(OrbColor::Dark), tier: 1, effect: EffectKind::Buff, power: 18.0, weapon: None, merge_threshold: 4 },
    SkillDef { id: "shadow_bolt", element: Some(OrbColor::Dark), tier: 2, effect: EffectKind::Damage, power: 26.4, weapon: None, merge_threshold: 5 },
    SkillDef { id: "curse_weaken", element: Some(OrbColor::Dark), tier: 2, effect: EffectKind::Control, power: 26.0, weapon: None, merge_threshold: 5 },
    SkillDef { id: "sleep_mist", element: Some(OrbColor::Dark), tier: 2, effect: EffectKind::Control, power: 30.0, weapon: None, merge_threshold: 5 },
    SkillDef { id: "stealth", element: Some(OrbColor::Dark), tier: 3, effect: EffectKind::Buff, power: 34.0, weapon: None, merge_threshold: 6 },
    SkillDef { id: "fear_aura", element: Some(OrbColor::Dark), tier: 3, effect: EffectKind::Control, power: 38.0, weapon: None, merge_threshold: 6 },
    SkillDef { id: "monster_taming", element: Some(OrbColor::Dark), tier: 3, effect: EffectKind::Control, power: 42.0, weapon: None, merge_threshold: 6 },
    SkillDef { id: "soul_drain", element: Some(OrbColor::Dark), tier: 4, effect: EffectKind::Damage, power: 55.2, weapon: None, merge_threshold: 7 },
    SkillDef { id: "devour", element: Some(OrbColor::Dark), tier: 4, effect: EffectKind::Damage, power: 60.0, weapon: None, merge_threshold: 7 },
    SkillDef { id: "naming_blessing", element: Some(OrbColor::Dark), tier: 4, effect: EffectKind::Buff, power: 54.0, weapon: None, merge_threshold: 7 },
    SkillDef { id: "moonlight_veil", element: Some(OrbColor::Dark), tier: 5, effect: EffectKind::Shield, power: 58.0, weapon: None, merge_threshold: 8 },
    SkillDef { id: "void_rift", element: Some(OrbColor::Dark), tier: 5, effect: EffectKind::Damage, power: 74.4, weapon: None, merge_threshold: 8 },
    SkillDef { id: "eclipse", element: Some(OrbColor::Dark), tier: 5, effect: EffectKind::Damage, power: 79.2, weapon: None, merge_threshold: 8 },
    // Wind: 15 skills (cyan/teal orbs)
    SkillDef { id: "wind_step", element: Some(OrbColor::Wind), tier: 1, effect: EffectKind::Buff, power: 14.0, weapon: None, merge_threshold: 4 },
    SkillDef { id: "breeze_blessing", element: Some(OrbColor::Wind), tier: 1, effect: EffectKind::Heal, power: 14.0, weapon: None, merge_threshold: 4 },
    SkillDef { id: "wind_blade", element: Some(OrbColor::Wind), tier: 1, effect: EffectKind::Damage, power: 21.6, weapon: None, merge_threshold: 4 },
    SkillDef { id: "updraft", element: Some(OrbColor::Wind), tier: 2, effect: EffectKind::Buff, power: 22.0, weapon: None, merge_threshold: 5 },
    SkillDef { id: "tailwind", element: Some(OrbColor::Wind), tier: 2, effect: EffectKind::Buff, power: 26.0, weapon: None, merge_threshold: 5 },
    SkillDef { id: "wind_barrier", element: Some(OrbColor::Wind), tier: 2, effect: EffectKind::Shield, power: 30.0, weapon: None, merge_threshold: 5 },
    SkillDef { id: "pollen_cyclone", element: Some(OrbColor::Wind), tier: 3, effect: EffectKind::Control, power: 34.0, weapon: None, merge_threshold: 6 },
    SkillDef { id: "feather_fall", element: Some(OrbColor::Wind), tier: 3, effect: EffectKind::Buff, power: 38.0, weapon: None, merge_threshold: 6 },
    SkillDef { id: "dandelion_seeds", element: Some(OrbColor::Wind), tier: 3, effect: EffectKind::Heal, power: 42.0, weapon: None, merge_threshold: 6 },
    SkillDef { id: "tornado", element: Some(OrbColor::Wind), tier: 4, effect: EffectKind::Damage, power: 55.2, weapon: None, merge_threshold: 7 },
    SkillDef { id: "flight", element: Some(OrbColor::Wind), tier: 4, effect: EffectKind::Buff, power: 50.0, weapon: None, merge_threshold: 7 },
    SkillDef { id: "wind_message", element: Some(OrbColor::Wind), tier: 4, effect: EffectKind::Buff, power: 46.0, weapon: None, merge_threshold: 7 },
    SkillDef { id: "storm_gathering", element: Some(OrbColor::Wind), tier: 5, effect: EffectKind::Control, power: 62.0, weapon: None, merge_threshold: 8 },
    SkillDef { id: "sky_prayer", element: Some(OrbColor::Wind), tier: 5, effect: EffectKind::Heal, power: 62.0, weapon: None, merge_threshold: 8 },
    SkillDef { id: "hurricane", element: Some(OrbColor::Wind), tier: 5, effect: EffectKind::Damage, power: 74.4, weapon: None, merge_threshold: 8 },
    // Basic martial arts: no element, all owned from start, upgraded
    // by spending the shared martial exp pool (any-color clears).
    SkillDef { id: "sword_art", element: None, tier: 1, effect: EffectKind::Damage, power: 16.0, weapon: Some(WeaponKind::Sword), merge_threshold: 4 },
    SkillDef { id: "bow_art", element: None, tier: 1, effect: EffectKind::Damage, power: 14.0, weapon: Some(WeaponKind::Bow), merge_threshold: 4 },
    SkillDef { id: "hammer_art", element: None, tier: 1, effect: EffectKind::Damage, power: 17.0, weapon: Some(WeaponKind::Hammer), merge_threshold: 4 },
    SkillDef { id: "whip_art", element: None, tier: 1, effect: EffectKind::Control, power: 14.0, weapon: Some(WeaponKind::Whip), merge_threshold: 4 },
    SkillDef { id: "spear_art", element: None, tier: 1, effect: EffectKind::Damage, power: 15.0, weapon: Some(WeaponKind::Spear), merge_threshold: 4 },
    SkillDef { id: "axe_art", element: None, tier: 1, effect: EffectKind::Damage, power: 17.0, weapon: Some(WeaponKind::Axe), merge_threshold: 4 },
    SkillDef { id: "staff_art", element: None, tier: 1, effect: EffectKind::Damage, power: 14.0, weapon: Some(WeaponKind::Staff), merge_threshold: 4 },
    SkillDef { id: "body_art", element: None, tier: 1, effect: EffectKind::Damage, power: 12.0, weapon: Some(WeaponKind::Fist), merge_threshold: 4 },
    // Weak life skills (tier 0): seemingly useless, combine to evolve.
    SkillDef { id: "lukewarm_touch", element: None, tier: 0, effect: EffectKind::Buff, power: 2.0, weapon: None, merge_threshold: 2 },
    SkillDef { id: "packing_knot", element: Some(OrbColor::Wood), tier: 0, effect: EffectKind::Buff, power: 1.0, weapon: None, merge_threshold: 2 },
    SkillDef { id: "weight_feel", element: None, tier: 0, effect: EffectKind::Buff, power: 1.0, weapon: None, merge_threshold: 2 },
    SkillDef { id: "step_assist", element: None, tier: 0, effect: EffectKind::Buff, power: 2.0, weapon: None, merge_threshold: 2 },
    SkillDef { id: "morning_stretch", element: None, tier: 0, effect: EffectKind::Heal, power: 2.0, weapon: None, merge_threshold: 2 },
    SkillDef { id: "healthy_habit", element: None, tier: 0, effect: EffectKind::Heal, power: 2.0, weapon: None, merge_threshold: 2 },
    SkillDef { id: "keen_senses", element: Some(OrbColor::Light), tier: 0, effect: EffectKind::Buff, power: 3.0, weapon: None, merge_threshold: 2 },
    SkillDef { id: "report_contact", element: None, tier: 0, effect: EffectKind::Buff, power: 1.0, weapon: None, merge_threshold: 2 },
    SkillDef { id: "clumsy_hands", element: None, tier: 0, effect: EffectKind::Buff, power: 1.0, weapon: None, merge_threshold: 2 },
    SkillDef { id: "puppet_play", element: Some(OrbColor::Dark), tier: 0, effect: EffectKind::Control, power: 2.0, weapon: None, merge_threshold: 2 },
    SkillDef { id: "hermit_life", element: None, tier: 0, effect: EffectKind::Heal, power: 3.0, weapon: None, merge_threshold: 2 },
    SkillDef { id: "jobless", element: None, tier: 0, effect: EffectKind::Buff, power: 1.0, weapon: None, merge_threshold: 2 },
    SkillDef { id: "tidy_room", element: None, tier: 0, effect: EffectKind::Buff, power: 1.0, weapon: None, merge_threshold: 2 },
    SkillDef { id: "small_talk", element: None, tier: 0, effect: EffectKind::Buff, power: 2.0, weapon: None, merge_threshold: 2 },
    SkillDef { id: "direction_sense", element: None, tier: 0, effect: EffectKind::Buff, power: 2.0, weapon: None, merge_threshold: 2 },
    SkillDef { id: "night_owl", element: None, tier: 0, effect: EffectKind::Buff, power: 2.0, weapon: None, merge_threshold: 2 },
    SkillDef { id: "snack_craft", element: None, tier: 0, effect: EffectKind::Heal, power: 3.0, weapon: None, merge_threshold: 2 },
    SkillDef { id: "laundry", element: None, tier: 0, effect: EffectKind::Buff, power: 1.0, weapon: None, merge_threshold: 2 },
    SkillDef { id: "tiny_gardening", element: None, tier: 0, effect: EffectKind::Heal, power: 2.0, weapon: None, merge_threshold: 2 },
    SkillDef { id: "fishing_patience", element: None, tier: 0, effect: EffectKind::Buff, power: 2.0, weapon: None, merge_threshold: 2 },
    // Fixed elemental initials (tier 0) + gymnastics martial starter.
    SkillDef { id: "water_storage", element: Some(OrbColor::Water), tier: 0, effect: EffectKind::Buff, power: 2.0, weapon: None, merge_threshold: 2 },
    SkillDef { id: "pottery", element: Some(OrbColor::Earth), tier: 0, effect: EffectKind::Buff, power: 2.0, weapon: None, merge_threshold: 2 },
    SkillDef { id: "swift_walk", element: Some(OrbColor::Wind), tier: 0, effect: EffectKind::Buff, power: 2.0, weapon: None, merge_threshold: 2 },
    SkillDef { id: "gymnastics", element: None, tier: 0, effect: EffectKind::Buff, power: 2.0, weapon: None, merge_threshold: 2 },
];
/// Fixed initial skill per element, owned from game start.
#[rustfmt::skip]
pub const INITIAL_SKILLS: [(OrbColor, &str); 7] = [
    (OrbColor::Fire, "temperature_control"), (OrbColor::Water, "water_storage"),
    (OrbColor::Wood, "packing_knot"), (OrbColor::Earth, "pottery"),
    (OrbColor::Wind, "swift_walk"), (OrbColor::Light, "keen_senses"),
    (OrbColor::Dark, "puppet_play")];
/// Evolution chains: initial -> ... -> strongest. Evolving grants the
/// next skill and KEEPS all earlier ones. Stage i (1-based) requires
/// the previous skill at level >= 2*i.
#[rustfmt::skip]
pub const EVOLUTION_CHAINS: [(OrbColor, &[&str]); 7] = [
    (OrbColor::Fire, &["temperature_control","fireball","explosion_spark","meteor_shower","inferno_wave"]),
    (OrbColor::Water, &["water_storage","water_jet","frost_bind","tidal_wave","blizzard"]),
    (OrbColor::Wood, &["packing_knot","vine_bind","thorn_armor","tree_guardian","world_tree_prayer"]),
    (OrbColor::Earth, &["pottery","clay_golem","crystal_spike","mountain_guardian","terraforming"]),
    (OrbColor::Wind, &["swift_walk","wind_step","flight","tornado","hurricane"]),
    (OrbColor::Light, &["keen_senses","truth_sight","holy_purification","resurrection_light","balance_scale"]),
    (OrbColor::Dark, &["puppet_play","shadow_step","monster_taming","devour","eclipse"])];
pub fn evolution_chain(element: OrbColor) -> &'static [&'static str] {
    EVOLUTION_CHAINS
        .iter()
        .find(|(e, _)| *e == element)
        .unwrap()
        .1
}
/// Weapon arts the player may specialize in (exactly one, locked).
pub const WEAPON_ARTS: [&str; 7] = [
    "sword_art",
    "bow_art",
    "hammer_art",
    "whip_art",
    "spear_art",
    "axe_art",
    "staff_art",
];

/// Cross-element merge/evolution recipes (a, b, result); each element
/// participates in at least two. Result skills are in the catalog.
#[rustfmt::skip]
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
    ("wind_blade", "flame_arrow", "explosion_spark"),
    ("breeze_blessing", "herb_gathering", "pollen_cyclone"),
    // Weak+weak = strong, weak+element = advanced.
    ("lukewarm_touch", "weight_feel", "forge_heat"),
    ("packing_knot", "tidy_room", "foundation_building"),
    ("keen_senses", "direction_sense", "truth_sight"),
    ("morning_stretch", "healthy_habit", "calm_aura"),
    ("step_assist", "direction_sense", "wind_step"),
    ("puppet_play", "clumsy_hands", "clay_golem"),
    ("small_talk", "report_contact", "monster_taming"),
    ("snack_craft", "tiny_gardening", "cooking"),
    ("laundry", "lukewarm_touch", "purification"),
    ("fishing_patience", "keen_senses", "fishing_luck"),
    ("night_owl", "keen_senses", "night_vision"),
    ("hermit_life", "jobless", "naming_blessing"),
    ("lukewarm_touch", "fireball", "explosion_spark"),
    ("packing_knot", "vine_bind", "thorn_armor"),
    ("weight_feel", "rock_throw", "crystal_spike"),
    ("keen_senses", "appraisal", "weakness_sight"),
    ("step_assist", "wind_step", "flight"),
    ("morning_stretch", "heal", "forest_healing"),
    ("puppet_play", "clay_golem", "tree_guardian"),
    ("hermit_life", "calm_aura", "barrier_of_dawn"),
    ("jobless", "appraisal", "gem_appraisal"),
    ("direction_sense", "tailwind", "wind_message"),
    ("snack_craft", "cooking", "miracle_feast"),
    ("night_owl", "shadow_step", "stealth"),
];

pub fn skill_def(id: &str) -> Option<&'static SkillDef> {
    SKILL_CATALOG.iter().find(|s| s.id == id)
}
pub fn skills_of(element: OrbColor) -> impl Iterator<Item = &'static SkillDef> {
    SKILL_CATALOG
        .iter()
        .filter(move |s| s.element == Some(element))
}
/// All 8 basic martial skills (weapon-tagged, element-free).
/// Weak tier-0 life skills: starter pool and merge material.
pub fn weak_skills() -> impl Iterator<Item = &'static SkillDef> {
    SKILL_CATALOG.iter().filter(|s| s.tier == 0)
}
pub fn is_weak(id: &str) -> bool {
    skill_def(id).map_or(false, |d| d.tier == 0)
}
pub fn is_martial(id: &str) -> bool {
    id == "gymnastics" || skill_def(id).map_or(false, |d| d.weapon.is_some())
}
pub fn martial_skills() -> impl Iterator<Item = &'static SkillDef> {
    SKILL_CATALOG.iter().filter(|s| is_martial(s.id))
}
/// Equipped weapon gates martial skills; non-weapon skills always usable.
pub fn usable_with(skill: &SkillDef, equipped: WeaponKind) -> bool {
    skill.weapon.map_or(true, |w| w == equipped)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn skills_fifteen_per_element_plus_martial() {
        assert_eq!(SKILL_CATALOG.len(), 137);
        assert_eq!(weak_skills().count(), 25);
        assert!(weak_skills().all(|s| s.weapon.is_none() && s.power <= 3.0));
        for e in OrbColor::ALL {
            let n = skills_of(e).count();
            assert!((15..=20).contains(&n), "{e:?} has {n}");
        }
        assert_eq!(
            SKILL_CATALOG.iter().filter(|s| s.element.is_none()).count(),
            26
        );
        let mut ids: Vec<_> = SKILL_CATALOG.iter().map(|s| s.id).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), 137);
    }
    #[test]
    fn recipes_cross_element_each_element_twice() {
        for (a, b, r) in SKILL_RECIPES {
            let (da, db) = (skill_def(a).unwrap(), skill_def(b).unwrap());
            assert!(
                da.element != db.element || is_weak(a) || is_weak(b),
                "{a}+{b}"
            );
            assert!(skill_def(r).is_some());
        }
        for e in OrbColor::ALL {
            let n = SKILL_RECIPES
                .iter()
                .filter(|(a, b, _)| {
                    skill_def(a).unwrap().element == Some(e)
                        || skill_def(b).unwrap().element == Some(e)
                })
                .count();
            assert!(n >= 2, "{e:?} in {n} recipes");
        }
        assert!(SKILL_RECIPES.contains(&("cooking", "heal", "medicinal_food")));
        // Weak combos produce stronger skills.
        let weak_recipes: Vec<_> = SKILL_RECIPES
            .iter()
            .filter(|(a, b, _)| is_weak(a) || is_weak(b))
            .collect();
        assert!(weak_recipes.len() >= 20);
        for (a, b, r) in &weak_recipes {
            assert!(skill_def(r).unwrap().tier >= 1, "{a}+{b}->{r}");
        }
        assert!(SKILL_RECIPES.contains(&("lukewarm_touch", "weight_feel", "forge_heat")));
        assert!(SKILL_RECIPES.contains(&("step_assist", "wind_step", "flight")));
    }
    #[test]
    fn initials_and_chains() {
        let want = [
            "temperature_control",
            "water_storage",
            "packing_knot",
            "pottery",
            "swift_walk",
            "keen_senses",
            "puppet_play",
        ];
        for ((e, id), w) in INITIAL_SKILLS.iter().zip(want) {
            assert_eq!(*id, w);
            let d = skill_def(id).unwrap();
            assert_eq!(d.element, Some(*e));
            assert_eq!(d.tier, 0);
        }
        for (e, chain) in EVOLUTION_CHAINS {
            assert_eq!(
                chain[0],
                INITIAL_SKILLS.iter().find(|(x, _)| *x == e).unwrap().1
            );
            assert_eq!(chain.len(), 5);
            for id in chain {
                assert_eq!(skill_def(id).unwrap().element, Some(e));
            }
        }
    }
    #[test]
    fn martial_arts_have_no_element() {
        let ids: Vec<_> = martial_skills().map(|s| s.id).collect();
        assert_eq!(
            ids,
            [
                "sword_art",
                "bow_art",
                "hammer_art",
                "whip_art",
                "spear_art",
                "axe_art",
                "staff_art",
                "body_art",
                "gymnastics"
            ]
        );
        assert!(martial_skills().all(|s| s.element.is_none()));
        assert!(usable_with(
            skill_def("sword_art").unwrap(),
            WeaponKind::Sword
        ));
        assert!(!usable_with(
            skill_def("sword_art").unwrap(),
            WeaponKind::Bow
        ));
        assert!(usable_with(skill_def("cooking").unwrap(), WeaponKind::Bow));
    }
}
