//! Skill trees: gymnastics->body plus one per weapon art (only the
//! chosen specialization unlocks), spend martial
//! exp pool) and one per element category (7, prerequisite unlocks).
//! Node names are i18n keys `tree.<node_id>`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TreeKind {
    Martial,
    Element,
}
#[derive(Clone, Copy, Debug)]
pub struct TreeNode {
    pub id: &'static str,
    pub skill_id: Option<&'static str>,
    pub prereq: Option<&'static str>,
    pub cost: u32,
}
#[derive(Clone, Copy, Debug)]
pub struct SkillTree {
    pub id: &'static str,
    pub kind: TreeKind,
    pub nodes: &'static [TreeNode],
}
#[rustfmt::skip]
const fn n(id:&'static str,skill:Option<&'static str>,pre:Option<&'static str>,cost:u32)->TreeNode{TreeNode{id,skill_id:skill,prereq:pre,cost}}

#[rustfmt::skip]
static SWORD_NODES: &[TreeNode] = &[
 n("sword_art",Some("sword_art"),None,0),
 n("sword_combo",None,Some("sword_art"),30),
 n("sword_armor_break",None,Some("sword_art"),30),
 n("sword_sword_wave",None,Some("sword_art"),30),
 n("sword_mastery",None,Some("sword_combo"),80),
];
#[rustfmt::skip]
static BOW_NODES: &[TreeNode] = &[
 n("bow_art",Some("bow_art"),None,0),
 n("bow_rapid",None,Some("bow_art"),30),
 n("bow_pierce",None,Some("bow_art"),30),
 n("bow_arrow_rain",None,Some("bow_art"),30),
 n("bow_mastery",None,Some("bow_rapid"),80),
];
#[rustfmt::skip]
static HAMMER_NODES: &[TreeNode] = &[
 n("hammer_art",Some("hammer_art"),None,0),
 n("hammer_quake",None,Some("hammer_art"),30),
 n("hammer_shield_break",None,Some("hammer_art"),30),
 n("hammer_spin",None,Some("hammer_art"),30),
 n("hammer_mastery",None,Some("hammer_quake"),80),
];
#[rustfmt::skip]
static WHIP_NODES: &[TreeNode] = &[
 n("whip_art",Some("whip_art"),None,0),
 n("whip_bind",None,Some("whip_art"),30),
 n("whip_disarm",None,Some("whip_art"),30),
 n("whip_dance",None,Some("whip_art"),30),
 n("whip_mastery",None,Some("whip_bind"),80),
];
#[rustfmt::skip]
static SPEAR_NODES: &[TreeNode] = &[
 n("spear_art",Some("spear_art"),None,0),
 n("spear_thrust",None,Some("spear_art"),30),
 n("spear_launch",None,Some("spear_art"),30),
 n("spear_phalanx",None,Some("spear_art"),30),
 n("spear_mastery",None,Some("spear_thrust"),80),
];
#[rustfmt::skip]
static AXE_NODES: &[TreeNode] = &[
 n("axe_art",Some("axe_art"),None,0),
 n("axe_cleave",None,Some("axe_art"),30),
 n("axe_spin",None,Some("axe_art"),30),
 n("axe_execute",None,Some("axe_art"),30),
 n("axe_mastery",None,Some("axe_cleave"),80),
];
#[rustfmt::skip]
static STAFF_NODES: &[TreeNode] = &[
 n("staff_art",Some("staff_art"),None,0),
 n("staff_strike",None,Some("staff_art"),30),
 n("staff_ward",None,Some("staff_art"),30),
 n("staff_dance",None,Some("staff_art"),30),
 n("staff_mastery",None,Some("staff_strike"),80),
];
#[rustfmt::skip]
static BODY_NODES: &[TreeNode] = &[
 n("gymnastics",Some("gymnastics"),None,0),
 n("body_art",Some("body_art"),Some("gymnastics"),0),
 n("body_combo",None,Some("body_art"),30),
 n("body_dodge",None,Some("body_art"),30),
 n("body_qi",None,Some("body_art"),30),
 n("body_mastery",None,Some("body_combo"),80),
];
#[rustfmt::skip]
static FIRE_NODES: &[TreeNode] = &[
 n("temperature_control",Some("temperature_control"),None,0),
 n("fireball",Some("fireball"),Some("temperature_control"),0),
 n("ember_spark",Some("ember_spark"),Some("temperature_control"),0),
 n("flame_arrow",Some("flame_arrow"),Some("fireball"),0),
 n("forge_heat",Some("forge_heat"),Some("temperature_control"),0),
 n("burn_ward",Some("burn_ward"),Some("ember_spark"),0),
 n("explosion_spark",Some("explosion_spark"),Some("flame_arrow"),0),
 n("flame_shield",Some("flame_shield"),Some("forge_heat"),0),
 n("campfire_blessing",Some("campfire_blessing"),Some("burn_ward"),0),
 n("magma_fist",Some("magma_fist"),Some("explosion_spark"),0),
 n("weakness_sight",Some("weakness_sight"),Some("flame_shield"),0),
 n("meteor_shower",Some("meteor_shower"),Some("campfire_blessing"),0),
 n("phoenix_feather",Some("phoenix_feather"),Some("magma_fist"),0),
 n("dragon_breath",Some("dragon_breath"),Some("weakness_sight"),0),
 n("inferno_wave",Some("inferno_wave"),Some("meteor_shower"),0),
];
#[rustfmt::skip]
static WOOD_NODES: &[TreeNode] = &[
 n("packing_knot",Some("packing_knot"),None,0),
 n("cooking",Some("cooking"),Some("packing_knot"),0),
 n("scent_mask",Some("scent_mask"),Some("packing_knot"),0),
 n("herb_gathering",Some("herb_gathering"),Some("packing_knot"),0),
 n("vine_bind",Some("vine_bind"),Some("cooking"),0),
 n("seed_shot",Some("seed_shot"),Some("scent_mask"),0),
 n("thorn_armor",Some("thorn_armor"),Some("herb_gathering"),0),
 n("poison_spore",Some("poison_spore"),Some("vine_bind"),0),
 n("beast_calming",Some("beast_calming"),Some("seed_shot"),0),
 n("bamboo_spear",Some("bamboo_spear"),Some("thorn_armor"),0),
 n("flower_fragrance",Some("flower_fragrance"),Some("poison_spore"),0),
 n("growth_blessing",Some("growth_blessing"),Some("beast_calming"),0),
 n("forest_healing",Some("forest_healing"),Some("bamboo_spear"),0),
 n("medicinal_food",Some("medicinal_food"),Some("flower_fragrance"),0),
 n("tree_guardian",Some("tree_guardian"),Some("growth_blessing"),0),
 n("world_tree_prayer",Some("world_tree_prayer"),Some("forest_healing"),0),
];
#[rustfmt::skip]
static WATER_NODES: &[TreeNode] = &[
 n("water_storage",Some("water_storage"),None,0),
 n("water_jet",Some("water_jet"),Some("water_storage"),0),
 n("healing_spring",Some("healing_spring"),Some("water_storage"),0),
 n("ice_shard",Some("ice_shard"),Some("water_storage"),0),
 n("rain_blessing",Some("rain_blessing"),Some("water_jet"),0),
 n("mist_veil",Some("mist_veil"),Some("healing_spring"),0),
 n("purification",Some("purification"),Some("ice_shard"),0),
 n("fishing_luck",Some("fishing_luck"),Some("rain_blessing"),0),
 n("frost_bind",Some("frost_bind"),Some("mist_veil"),0),
 n("water_shield",Some("water_shield"),Some("purification"),0),
 n("river_current",Some("river_current"),Some("fishing_luck"),0),
 n("steam_burst",Some("steam_burst"),Some("frost_bind"),0),
 n("hot_spring_therapy",Some("hot_spring_therapy"),Some("water_shield"),0),
 n("tidal_wave",Some("tidal_wave"),Some("river_current"),0),
 n("blizzard",Some("blizzard"),Some("steam_burst"),0),
 n("ocean_prayer",Some("ocean_prayer"),Some("hot_spring_therapy"),0),
];
#[rustfmt::skip]
static EARTH_NODES: &[TreeNode] = &[
 n("pottery",Some("pottery"),None,0),
 n("stone_wall",Some("stone_wall"),Some("pottery"),0),
 n("material_analysis",Some("material_analysis"),Some("pottery"),0),
 n("rock_throw",Some("rock_throw"),Some("pottery"),0),
 n("mining_sense",Some("mining_sense"),Some("stone_wall"),0),
 n("earth_shield",Some("earth_shield"),Some("material_analysis"),0),
 n("clay_golem",Some("clay_golem"),Some("rock_throw"),0),
 n("harvest_blessing",Some("harvest_blessing"),Some("mining_sense"),0),
 n("sandstorm",Some("sandstorm"),Some("earth_shield"),0),
 n("crystal_spike",Some("crystal_spike"),Some("clay_golem"),0),
 n("foundation_building",Some("foundation_building"),Some("harvest_blessing"),0),
 n("gravity_press",Some("gravity_press"),Some("sandstorm"),0),
 n("gem_appraisal",Some("gem_appraisal"),Some("crystal_spike"),0),
 n("earthquake",Some("earthquake"),Some("foundation_building"),0),
 n("mountain_guardian",Some("mountain_guardian"),Some("gravity_press"),0),
 n("terraforming",Some("terraforming"),Some("gem_appraisal"),0),
];
#[rustfmt::skip]
static LIGHT_NODES: &[TreeNode] = &[
 n("keen_senses",Some("keen_senses"),None,0),
 n("heal",Some("heal"),Some("keen_senses"),0),
 n("calm_aura",Some("calm_aura"),Some("keen_senses"),0),
 n("light_arrow",Some("light_arrow"),Some("keen_senses"),0),
 n("blessing",Some("blessing"),Some("heal"),0),
 n("holy_shield",Some("holy_shield"),Some("calm_aura"),0),
 n("sunbeam",Some("sunbeam"),Some("light_arrow"),0),
 n("truth_sight",Some("truth_sight"),Some("blessing"),0),
 n("festival_light",Some("festival_light"),Some("holy_shield"),0),
 n("holy_purification",Some("holy_purification"),Some("sunbeam"),0),
 n("angel_wings",Some("angel_wings"),Some("truth_sight"),0),
 n("barrier_of_dawn",Some("barrier_of_dawn"),Some("festival_light"),0),
 n("miracle_feast",Some("miracle_feast"),Some("holy_purification"),0),
 n("resurrection_light",Some("resurrection_light"),Some("angel_wings"),0),
 n("goddess_prayer",Some("goddess_prayer"),Some("barrier_of_dawn"),0),
 n("balance_scale",Some("balance_scale"),Some("miracle_feast"),0),
];
#[rustfmt::skip]
static DARK_NODES: &[TreeNode] = &[
 n("puppet_play",Some("puppet_play"),None,0),
 n("appraisal",Some("appraisal"),Some("puppet_play"),0),
 n("night_vision",Some("night_vision"),Some("puppet_play"),0),
 n("shadow_step",Some("shadow_step"),Some("puppet_play"),0),
 n("shadow_bolt",Some("shadow_bolt"),Some("appraisal"),0),
 n("curse_weaken",Some("curse_weaken"),Some("night_vision"),0),
 n("sleep_mist",Some("sleep_mist"),Some("shadow_step"),0),
 n("stealth",Some("stealth"),Some("shadow_bolt"),0),
 n("fear_aura",Some("fear_aura"),Some("curse_weaken"),0),
 n("monster_taming",Some("monster_taming"),Some("sleep_mist"),0),
 n("soul_drain",Some("soul_drain"),Some("stealth"),0),
 n("devour",Some("devour"),Some("fear_aura"),0),
 n("naming_blessing",Some("naming_blessing"),Some("monster_taming"),0),
 n("moonlight_veil",Some("moonlight_veil"),Some("soul_drain"),0),
 n("void_rift",Some("void_rift"),Some("devour"),0),
 n("eclipse",Some("eclipse"),Some("naming_blessing"),0),
];
#[rustfmt::skip]
static WIND_NODES: &[TreeNode] = &[
 n("swift_walk",Some("swift_walk"),None,0),
 n("wind_step",Some("wind_step"),Some("swift_walk"),0),
 n("breeze_blessing",Some("breeze_blessing"),Some("swift_walk"),0),
 n("wind_blade",Some("wind_blade"),Some("swift_walk"),0),
 n("updraft",Some("updraft"),Some("wind_step"),0),
 n("tailwind",Some("tailwind"),Some("breeze_blessing"),0),
 n("wind_barrier",Some("wind_barrier"),Some("wind_blade"),0),
 n("pollen_cyclone",Some("pollen_cyclone"),Some("updraft"),0),
 n("feather_fall",Some("feather_fall"),Some("tailwind"),0),
 n("dandelion_seeds",Some("dandelion_seeds"),Some("wind_barrier"),0),
 n("tornado",Some("tornado"),Some("pollen_cyclone"),0),
 n("flight",Some("flight"),Some("feather_fall"),0),
 n("wind_message",Some("wind_message"),Some("dandelion_seeds"),0),
 n("storm_gathering",Some("storm_gathering"),Some("tornado"),0),
 n("sky_prayer",Some("sky_prayer"),Some("flight"),0),
 n("hurricane",Some("hurricane"),Some("wind_message"),0),
];
pub const SKILL_TREES: &[SkillTree] = &[
    SkillTree {
        id: "tree_sword",
        kind: TreeKind::Martial,
        nodes: SWORD_NODES,
    },
    SkillTree {
        id: "tree_bow",
        kind: TreeKind::Martial,
        nodes: BOW_NODES,
    },
    SkillTree {
        id: "tree_hammer",
        kind: TreeKind::Martial,
        nodes: HAMMER_NODES,
    },
    SkillTree {
        id: "tree_whip",
        kind: TreeKind::Martial,
        nodes: WHIP_NODES,
    },
    SkillTree {
        id: "tree_spear",
        kind: TreeKind::Martial,
        nodes: SPEAR_NODES,
    },
    SkillTree {
        id: "tree_axe",
        kind: TreeKind::Martial,
        nodes: AXE_NODES,
    },
    SkillTree {
        id: "tree_staff",
        kind: TreeKind::Martial,
        nodes: STAFF_NODES,
    },
    SkillTree {
        id: "tree_body",
        kind: TreeKind::Martial,
        nodes: BODY_NODES,
    },
    SkillTree {
        id: "tree_fire",
        kind: TreeKind::Element,
        nodes: FIRE_NODES,
    },
    SkillTree {
        id: "tree_wood",
        kind: TreeKind::Element,
        nodes: WOOD_NODES,
    },
    SkillTree {
        id: "tree_water",
        kind: TreeKind::Element,
        nodes: WATER_NODES,
    },
    SkillTree {
        id: "tree_earth",
        kind: TreeKind::Element,
        nodes: EARTH_NODES,
    },
    SkillTree {
        id: "tree_light",
        kind: TreeKind::Element,
        nodes: LIGHT_NODES,
    },
    SkillTree {
        id: "tree_dark",
        kind: TreeKind::Element,
        nodes: DARK_NODES,
    },
    SkillTree {
        id: "tree_wind",
        kind: TreeKind::Element,
        nodes: WIND_NODES,
    },
];
pub fn tree(id: &str) -> Option<&'static SkillTree> {
    SKILL_TREES.iter().find(|t| t.id == id)
}
pub fn find_node(id: &str) -> Option<(&'static SkillTree, &'static TreeNode)> {
    SKILL_TREES
        .iter()
        .find_map(|t| t.nodes.iter().find(|n| n.id == id).map(|n| (t, n)))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fifteen_trees_prereqs_valid() {
        assert_eq!(SKILL_TREES.len(), 15);
        assert_eq!(
            SKILL_TREES
                .iter()
                .filter(|t| t.kind == TreeKind::Martial)
                .count(),
            8
        );
        assert_eq!(
            SKILL_TREES
                .iter()
                .filter(|t| t.kind == TreeKind::Element)
                .count(),
            7
        );
        for t in SKILL_TREES {
            for node in t.nodes {
                if let Some(p) = node.prereq {
                    assert!(t.nodes.iter().any(|x| x.id == p), "{}->{p}", node.id);
                }
            }
        }
        for t in SKILL_TREES {
            assert!((5..=16).contains(&t.nodes.len()));
        }
        assert_eq!(tree("tree_body").unwrap().nodes[0].id, "gymnastics");
        assert_eq!(find_node("body_art").unwrap().1.prereq, Some("gymnastics"));
        for (tid, root) in [
            ("tree_fire", "temperature_control"),
            ("tree_water", "water_storage"),
            ("tree_wood", "packing_knot"),
            ("tree_earth", "pottery"),
            ("tree_wind", "swift_walk"),
            ("tree_light", "keen_senses"),
            ("tree_dark", "puppet_play"),
        ] {
            assert_eq!(tree(tid).unwrap().nodes[0].id, root);
        }
        assert_eq!(
            find_node("fireball").unwrap().1.prereq,
            Some("temperature_control")
        );
    }
}

/// Combat bonuses granted by unlocked branch/mastery nodes. Element
/// nodes grant skills (their power is the bonus); martial branch nodes
/// have no skill of their own, so they feed these multipliers instead.
/// Multipliers start at 1.0; knockback is additive.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct BranchBonus {
    pub skill_damage_mult: f32,
    pub basic_dps_mult: f32,
    pub knockback_add: f32,
    pub enemy_speed_mult: f32,
    pub base_damage_mult: f32,
}
impl Default for BranchBonus {
    fn default() -> Self {
        Self {
            skill_damage_mult: 1.0,
            basic_dps_mult: 1.0,
            knockback_add: 0.0,
            enemy_speed_mult: 1.0,
            base_damage_mult: 1.0,
        }
    }
}
/// (skill_dmg, basic_dps, knockback, enemy_speed, base_dmg) per node.
/// Branch = +15-20% in its lane; mastery = +25% skill & basic.
fn node_bonus(id: &str) -> Option<(f32, f32, f32, f32, f32)> {
    Some(match id {
        // Sword: combo chains, armor break, sword wave.
        "sword_combo" => (1.15, 1.0, 0.0, 1.0, 1.0),
        "sword_armor_break" => (1.0, 1.20, 0.0, 1.0, 1.0),
        "sword_sword_wave" => (1.10, 1.0, 0.6, 1.0, 1.0),
        // Bow: rapid fire, piercing, arrow rain.
        "bow_rapid" => (1.0, 1.20, 0.0, 1.0, 1.0),
        "bow_pierce" => (1.20, 1.0, 0.0, 1.0, 1.0),
        "bow_arrow_rain" => (1.15, 1.0, 0.3, 1.0, 1.0),
        // Hammer: quake knockback, shield break, spin.
        "hammer_quake" => (1.0, 1.0, 0.8, 1.0, 1.0),
        "hammer_shield_break" => (1.0, 1.20, 0.0, 1.0, 1.0),
        "hammer_spin" => (1.15, 1.0, 0.3, 1.0, 1.0),
        // Whip: bind slows, disarm weakens base damage, dance.
        "whip_bind" => (1.0, 1.0, 0.0, 0.85, 1.0),
        "whip_disarm" => (1.0, 1.0, 0.0, 1.0, 0.80),
        "whip_dance" => (1.15, 1.0, 0.2, 1.0, 1.0),
        // Spear: thrust, launch, phalanx defense.
        "spear_thrust" => (1.0, 1.20, 0.0, 1.0, 1.0),
        "spear_launch" => (1.0, 1.0, 0.9, 1.0, 1.0),
        "spear_phalanx" => (1.0, 1.0, 0.0, 1.0, 0.80),
        // Axe: cleave, spin, execute.
        "axe_cleave" => (1.20, 1.0, 0.0, 1.0, 1.0),
        "axe_spin" => (1.15, 1.0, 0.3, 1.0, 1.0),
        "axe_execute" => (1.0, 1.25, 0.0, 1.0, 1.0),
        // Staff: strike, ward defense, dance.
        "staff_strike" => (1.0, 1.20, 0.0, 1.0, 1.0),
        "staff_ward" => (1.0, 1.0, 0.0, 1.0, 0.80),
        "staff_dance" => (1.15, 1.0, 0.2, 1.0, 1.0),
        // Body: combo fists, dodge, qi.
        "body_combo" => (1.0, 1.15, 0.0, 1.0, 1.0),
        "body_dodge" => (1.0, 1.0, 0.0, 1.0, 0.85),
        "body_qi" => (1.15, 1.0, 0.0, 1.0, 1.0),
        _ if id.ends_with("_mastery") => (1.25, 1.25, 0.2, 1.0, 1.0),
        _ => return None,
    })
}
pub fn branch_bonus(unlocked: &[String]) -> BranchBonus {
    let mut b = BranchBonus::default();
    for id in unlocked {
        if let Some((s, d, k, e, base)) = node_bonus(id) {
            b.skill_damage_mult *= s;
            b.basic_dps_mult *= d;
            b.knockback_add += k;
            b.enemy_speed_mult *= e;
            b.base_damage_mult *= base;
        }
    }
    b
}
#[cfg(test)]
mod bonus_tests {
    use super::*;
    #[test]
    fn branch_bonus_stacks() {
        assert_eq!(branch_bonus(&[]), BranchBonus::default());
        let b = branch_bonus(&[
            "sword_combo".into(),
            "sword_armor_break".into(),
            "sword_sword_wave".into(),
            "sword_mastery".into(),
            "temperature_control".into(),
        ]); // element node: no multiplier
        assert!((b.skill_damage_mult - 1.15 * 1.10 * 1.25).abs() < 0.001);
        assert!((b.basic_dps_mult - 1.20 * 1.25).abs() < 0.001);
        assert!((b.knockback_add - 0.8).abs() < 0.001);
        let w = branch_bonus(&["whip_bind".into(), "whip_disarm".into()]);
        assert!(w.enemy_speed_mult < 1.0 && w.base_damage_mult < 1.0);
        // Every martial branch/mastery node has a defined bonus.
        for t in SKILL_TREES.iter().filter(|t| t.kind == TreeKind::Martial) {
            for node in t.nodes.iter().filter(|n| n.skill_id.is_none()) {
                assert!(node_bonus(node.id).is_some(), "{}", node.id);
            }
        }
    }
}
