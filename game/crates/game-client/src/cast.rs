//! Who plays whom: every choice of character and monster model that depends on
//! the situation. `game/CHARACTERS.md` lists the models still waiting for a part.
use crate::actors::Clip;
use game_core::{
    armory::Make,
    form::Form,
    harvest::Area,
    story::{Fight, Story},
    town::Kind,
    weapon::WeaponKind,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    pub model: &'static str,
    pub size: f32,
    /// Height at size 1, for the health bar.
    pub tall: f32,
    /// Walk cycle; None for still models, which wobble instead.
    pub walk: Option<Clip>,
    /// How far above the ground it flies.
    pub lift: f32,
}
const fn look(model: &'static str, size: f32, tall: f32, walk: Option<Clip>) -> Look {
    Look {
        model,
        size,
        tall,
        walk,
        lift: 0.0,
    }
}
pub const HERO: &str = "models/characters_art/char_25_blonde_coat_hero.glb";
/// The hero: human, one of the four monsters, or whoever acts for the god.
/// Without an agent the god has no body, and this one stays hidden.
pub fn hero(form: Option<Form>) -> Look {
    let (model, size) = match form {
        None | Some(Form::Lamp) => (HERO, 0.75),
        Some(Form::Noah) => (NOAH, 0.8),
        Some(Form::Guru) => (GURU, 0.8),
        Some(Form::Mira) => (MIRA, 0.8),
        Some(Form::Slime) => ("models/catalog_d01/d01_02_slime_blue.glb", 1.3),
        Some(Form::Goblin) => ("models/characters_art/char_21_goblin_adventurer.glb", 0.86),
        Some(Form::Skeleton) => ("models/monsters/skeleton_minion.glb", 0.75),
        Some(Form::Dragon) => ("models/characters_art/char_22_baby_dragon.glb", 1.35),
    };
    look(model, size, 2.0, Some(Clip::Walk))
}
/// The hero as the story has it by now: monsters grow in the second chapter.
pub fn grown(form: Form) -> Option<Look> {
    let (model, size, tall) = match form {
        Form::Slime => ("models/catalog_d01/d01_05_slime_king.glb", 1.15, 1.5),
        Form::Goblin => ("models/catalog_d01/d01_10_goblin_king.glb", 0.92, 2.2),
        Form::Skeleton => ("models/catalog_d02/d02_02_skel_knt.glb", 0.86, 2.4),
        Form::Dragon => ("models/monsters/monster_adult_dragon.glb", 0.95, 2.2),
        _ => return None,
    };
    Some(look(model, size, tall, Some(Clip::Walk)))
}
pub fn hero_now(story: &Story) -> Look {
    let form = story.form();
    let grown = form.filter(|_| story.grown()).and_then(grown);
    grown.unwrap_or_else(|| hero(form))
}
pub fn hero_face_now(story: &Story) -> &'static str {
    match story.form().filter(|_| story.grown()) {
        Some(Form::Slime) => "face_big_slime",
        Some(Form::Goblin) => "face_big_goblin",
        Some(Form::Skeleton) => "face_big_skeleton",
        Some(Form::Dragon) => "face_big_dragon",
        form => hero_face(form),
    }
}
/// The one that hatched: red, blue or violet.
pub fn young_dragon(color: u8, grown: bool) -> Look {
    if grown {
        let model = [
            "models/monsters/dragon_grown_red.glb",
            "models/monsters/dragon_grown_blue.glb",
            "models/monsters/dragon_grown_violet.glb",
        ][color as usize % 3];
        return look(model, 1.15, 2.2, Some(Clip::Walk));
    }
    let model = [
        "models/catalog_d03/d03_02_fire_drg.glb",
        "models/catalog_d03/d03_03_ice_drg.glb",
        "models/catalog_d03/d03_04_storm_drg.glb",
    ][color as usize % 3];
    look(model, 0.55, 1.6, Some(Clip::Walk))
}
pub fn young_dragon_face(color: u8, grown: bool) -> &'static str {
    if grown {
        return ["face_grown_red", "face_grown_blue", "face_grown_violet"][color as usize % 3];
    }
    ["face_young_red", "face_young_blue", "face_young_violet"][color as usize % 3]
}
/// Portrait of the hero.
pub fn hero_face(form: Option<Form>) -> &'static str {
    match form {
        None => "face_hero",
        Some(Form::Slime) => "face_me_slime",
        Some(Form::Goblin) => "face_me_goblin",
        Some(Form::Skeleton) => "face_me_skeleton",
        Some(Form::Dragon) => "face_me_dragon",
        Some(Form::Lamp) => "face_me_lamp",
        Some(Form::Noah) => "face_noah",
        Some(Form::Guru) => "face_guru",
        Some(Form::Mira) => "face_mira",
    }
}
const MARCH: Option<Clip> = Some(Clip::March);
const WADDLE: Option<Clip> = Some(Clip::Waddle);

const WATER_SLIME: Look = look("models/monsters/slime_water.glb", 1.25, 1.12, None);
const BLACK_SLIME: Look = look("models/monsters/slime_black_crystal.glb", 1.25, 1.12, None);
const GREEN_SLIME: Look = look(
    "models/catalog_d01/d01_03_slime_green.glb",
    1.0,
    1.1,
    WADDLE,
);
const KING_SLIME: Look = look(
    "models/characters_art/char_20_king_slime.glb",
    1.9,
    1.3,
    WADDLE,
);
/// The big boar of the caravan.
const MOCHI: Look = look("models/monsters/mob_boar_lp.glb", 2.7, 0.87, MARCH);
/// Wolves with a black look, and the oldest tree of the woods.
const BLACK_WOLF: Look = look("models/catalog_d02/d02_06_dire_wolf.glb", 0.62, 2.5, MARCH);
const OLD_TREE: Look = look("models/catalog_d02/d02_09_treant.glb", 1.5, 2.7, MARCH);
/// Robbers in the cloaks of the kingdom, and without them.
const SOLDIERS: [Look; 2] = [
    look("models/catalog_b01/b01_03_lancer.glb", 0.78, 2.6, MARCH),
    look(
        "models/catalog_b01/b01_07_shield_guard.glb",
        0.78,
        2.6,
        MARCH,
    ),
];
const ROBBERS: [Look; 2] = [
    look("models/catalog_b03/b03_06_mercenary.glb", 0.78, 3.0, MARCH),
    look("models/catalog_b03/b03_05_pirate.glb", 0.78, 3.0, MARCH),
];
/// The hero's own shape, darkened where it is spawned.
const SHADOW_ON_FOOT: Look = look(HERO, 0.75, 2.0, Some(Clip::Walk));
/// What stirs on the stairs.
const SHADE: Look = look("models/monsters/slime_black_crystal.glb", 1.0, 1.12, None);
/// Those who fight for a seat or a sentence, and who get up again to clap.
const CONTESTANTS: [Look; 2] = [
    look("models/catalog_b03/b03_07_gladiator.glb", 0.78, 3.0, MARCH),
    look("models/catalog_b01/b01_08_brawler.glb", 0.78, 2.8, MARCH),
];
/// The same in the demon castle.
const HORNED: [Look; 2] = [
    look("models/catalog_d04/d04_01_orc_war.glb", 0.85, 2.5, MARCH),
    look("models/catalog_c04/c04_07_minotaur.glb", 0.82, 2.8, MARCH),
];
const STATUE: Look = look("models/catalog_b01/b01_02_knight.glb", 0.95, 2.8, MARCH);
/// Guards of the palace, and a cold draft.
const GUARD: Look = look(
    "models/catalog_b01/b01_07_shield_guard.glb",
    0.85,
    2.6,
    MARCH,
);
const DRAFT: Look = look("models/monsters/slime_black_crystal.glb", 0.95, 1.12, None);
/// Painted dark: nobody can tell what they were.
const NAMELESS: Look = look("models/monsters/slime_black_crystal.glb", 1.05, 1.12, None);
/// Put together in `summit.rs`.
const BLANK: Look = look("models/dungeon/pillar.glb", 0.95, 3.6, None);
/// Both put together in `balance.rs`.
const STAMP: Look = look("models/dungeon/pillar.glb", 0.8, 2.1, None);
const SCALE: Look = look("models/dungeon/pillar.glb", 1.05, 3.7, None);
/// These have no model of their own.
pub fn handmade(fight: Option<Fight>) -> bool {
    use Fight::{Blank, Frost, Scale, Stamps};
    matches!(fight, Some(Blank | Frost | Scale | Stamps))
}
/// Put together where it is spawned; only its measures count here.
pub const FROST_KING: Look = look("models/dungeon/pillar.glb", 1.0, 3.5, None);
const EMPTY_ARMOR: Look = look("models/catalog_c01/c01_08_paladin.glb", 1.5, 2.6, MARCH);
/// Opponents of a contest, which looks different on either bank.
pub fn contestant(castle: bool, index: usize) -> Look {
    let both = if castle { HORNED } else { CONTESTANTS };
    both[index % 2]
}
/// Opponents that only turn up in one fight of the story.
pub fn story_enemy(fight: Fight, index: usize) -> Option<Look> {
    match fight {
        Fight::Duel => Some(RIVAL),
        Fight::Cloaks => Some(SOLDIERS[index % 2]),
        Fight::Horns => Some(ROBBERS[index % 2]),
        Fight::Mochi => Some(MOCHI),
        Fight::Eyes => Some(BLACK_WOLF),
        Fight::Tree => Some(OLD_TREE),
        Fight::Statues => Some(STATUE),
        Fight::Armor => Some(EMPTY_ARMOR),
        Fight::Shades => Some(SHADE),
        Fight::Guards => Some(GUARD),
        Fight::Chills => Some(DRAFT),
        Fight::Frost => Some(FROST_KING),
        Fight::Forgotten => Some(NAMELESS),
        Fight::Blank => Some(BLANK),
        Fight::Stamps => Some(STAMP),
        Fight::Scale => Some(SCALE),
        Fight::Shadow => Some(Look {
            size: 1.5,
            walk: MARCH,
            ..SHADOW_ON_FOOT
        }),
        _ => None,
    }
}
pub const MUSHROOM: Look = look("models/monsters/mushroom.glb", 0.42, 3.5, WADDLE);
const MUSHROOM_KING: Look = look("models/monsters/mushroom_king.glb", 0.72, 3.8, WADDLE);
const BEAST: Look = look(
    "models/monsters/boss_black_crystal_beast.glb",
    0.9,
    3.2,
    MARCH,
);
// Light enough for a crowd.
const SMALL_GOBLIN: Look = look("models/monsters/mob_goblin_lp.glb", 1.3, 1.13, MARCH);
const SMALL_WOLF: Look = look("models/monsters/mob_wolf_lp.glb", 1.15, 1.05, MARCH);
/// The first opponent, alone on the lane.
const STORY_WOLF: Look = look("models/monsters/mob_wolf_lp.glb", 1.9, 1.05, MARCH);
const SMALL_BOAR: Look = look("models/monsters/mob_boar_lp.glb", 1.4, 0.87, MARCH);
const SMALL_BAT: Look = Look {
    lift: 0.7,
    ..look("models/monsters/mob_bat_lp.glb", 1.15, 0.7, MARCH)
};
const GOBLIN: Look = look("models/catalog_d01/d01_07_goblin_war.glb", 0.78, 2.1, MARCH);
const GOBLIN_ARCHER: Look = look(
    "models/catalog_d01/d01_08_goblin_arch.glb",
    0.78,
    2.1,
    MARCH,
);
// Not the king of the goblins: a hero may become one.
const ORC: Look = look("models/catalog_d04/d04_01_orc_war.glb", 1.1, 2.5, MARCH);
const BONES: Look = look("models/monsters/skeleton_minion.glb", 0.75, 2.35, MARCH);
const BONES_ROGUE: Look = look("models/monsters/skeleton_rogue.glb", 0.75, 2.35, MARCH);
const BONES_MAGE: Look = look("models/monsters/skeleton_mage.glb", 0.75, 2.35, MARCH);
const BONES_KNIGHT: Look = look(
    "models/characters_art/char_23_skeleton_knight.glb",
    1.1,
    2.35,
    MARCH,
);
const SPIDER: Look = look("models/catalog_d02/d02_05_spider_mob.glb", 0.75, 2.2, MARCH);
const WOLF: Look = look("models/catalog_d02/d02_06_dire_wolf.glb", 0.75, 2.5, MARCH);
const BAT: Look = look("models/catalog_d02/d02_07_bat_fiend.glb", 0.72, 2.5, MARCH);
const GARGOYLE: Look = look("models/catalog_d02/d02_10_gargoyle.glb", 1.1, 3.0, MARCH);

/// Enemy in a battle; floor 0 is the road to the village. The dungeon repeats
/// its three themes: goblins, the undead, creatures of the dark. `last` is the
/// one that arrives at the end, alone in the first fight of the story.
pub fn enemy(floor: u32, boss: bool, index: usize, last: bool) -> Look {
    if floor == 0 {
        return match index {
            0 if last => STORY_WOLF,
            _ if last => BEAST,
            i if i % 2 == 1 => MUSHROOM,
            _ => BLACK_SLIME,
        };
    }
    let (chief, crowd) = match (floor - 1) % 3 {
        0 => (ORC, [GOBLIN, WATER_SLIME, GOBLIN_ARCHER]),
        1 => (BONES_KNIGHT, [BONES, BONES_ROGUE, BONES_MAGE]),
        _ => (GARGOYLE, [SPIDER, BAT, WOLF]),
    };
    if boss && index == 0 {
        chief
    } else {
        crowd[index % 3]
    }
}

/// Icon for the monsters of a dungeon floor.
pub fn floor_icon(floor: u32) -> &'static str {
    ["goblin", "skeleton", "bat"][(floor.max(1) as usize - 1) % 3]
}

/// Monster of a harvest run. The light animals fill the crowd together with
/// slimes; the detailed characters stay rare because dozens of foes are on
/// screen at once.
pub fn foe(area: Area, id: u32, elite: bool) -> Look {
    let (common, animals, rare, chiefs) = match area {
        Area::Meadow => (
            WATER_SLIME,
            [SMALL_BOAR, GREEN_SLIME],
            MUSHROOM,
            [KING_SLIME, MUSHROOM_KING],
        ),
        Area::Woods => (
            BLACK_SLIME,
            [SMALL_WOLF, SMALL_GOBLIN],
            SMALL_BOAR,
            [ORC; 2],
        ),
        Area::Quarry => (
            BLACK_SLIME,
            [SMALL_BAT, SMALL_BAT],
            BONES,
            [BONES_KNIGHT; 2],
        ),
    };
    let look = match (elite, id % 8) {
        (true, _) => return chiefs[(id % 2) as usize],
        (_, 0) => rare,
        (_, 2 | 6) => animals[0],
        (_, 4) => animals[1],
        _ => common,
    };
    Look {
        size: look.size * 0.86,
        ..look
    }
}

/// Building and its size. Homes, fields and smelters change their looks at
/// levels 3 and 5; the others only grow a little.
pub fn building(kind: Kind, level: u8) -> (&'static str, f32) {
    let step = |looks: [(&'static str, f32); 3]| {
        let (model, size) = looks[(level.clamp(1, 5) as usize - 1) / 2];
        (model, size * if level % 2 == 0 { 1.05 } else { 1.0 })
    };
    let grow = |model, size: f32| (model, size * (0.9 + 0.035 * level as f32));
    match kind {
        Kind::House => step([
            ("models/buildings_tiers/house_lv1.glb", 1.12),
            ("models/buildings_tiers/house_lv3.glb", 0.96),
            ("models/buildings_tiers/house_lv5.glb", 0.88),
        ]),
        Kind::Farm => step([
            ("models/buildings_tiers/farm_lv1.glb", 1.34),
            ("models/buildings_tiers/farm_lv3.glb", 1.04),
            ("models/buildings_tiers/farm_lv5.glb", 0.88),
        ]),
        Kind::Smelter => step([
            ("models/buildings_tiers/workshop_lv1.glb", 1.25),
            ("models/buildings_tiers/workshop_lv3.glb", 0.96),
            ("models/buildings_tiers/workshop_lv5.glb", 0.86),
        ]),
        Kind::HerbGarden => grow("models/facilities/fac_herb_garden.glb", 1.0),
        Kind::Mill => grow("models/facilities/fac_wind_mill.glb", 0.95),
        Kind::Apothecary => grow("models/facilities/fac_apothecary_shop.glb", 0.95),
        Kind::Restaurant => grow("models/facilities/fac_restaurant.glb", 0.92),
    }
}

/// Who works at a settlement building; monsters look after their own.
pub fn worker(kind: Kind, nest: bool) -> Option<&'static str> {
    if nest && kind != Kind::House {
        return Some(match kind {
            Kind::Farm | Kind::HerbGarden => SMALL_GOBLIN.model,
            Kind::Apothecary => SHAMAN,
            Kind::Smelter => BONES.model,
            _ => GOBLIN.model,
        });
    }
    Some(match kind {
        Kind::House => return None,
        Kind::Farm => "models/catalog_a01/a01_01_farmer_f.glb",
        Kind::HerbGarden => "models/catalog_a01/a01_08_gardener_f.glb",
        Kind::Mill => "models/catalog_a01/a01_09_baker_m.glb",
        Kind::Apothecary => "models/catalog_a02/a02_06_apothecary.glb",
        Kind::Restaurant => "models/catalog_a01/a01_10_chef_m.glb",
        Kind::Smelter => "models/catalog_a02/a02_01_blacksmith.glb",
    })
}
/// Residents without a job, out for a stroll.
pub const RESIDENTS: [&str; 6] = [
    "models/characters_art/char_07_village_medic.glb",
    "models/characters_art/char_27_elf_female_archer.glb",
    "models/catalog_a03/a03_04_child.glb",
    "models/characters_art/char_21_goblin_adventurer.glb",
    "models/characters_art/char_01_wolf_archer.glb",
    "models/characters_art/char_02_dwarf_smith.glb",
];

/// The same in the nest: goblins, and whoever heard that it is safe there.
pub const NEST_RESIDENTS: [&str; 6] = [
    SMALL_GOBLIN.model,
    GREEN_SLIME.model,
    SMALL_GOBLIN.model,
    BONES.model,
    SMALL_WOLF.model,
    MUSHROOM.model,
];

/// Around the shrine everybody walks past everybody.
pub const HILL_RESIDENTS: [&str; 6] = [
    "models/catalog_a03/a03_04_child.glb",
    SMALL_GOBLIN.model,
    "models/characters_art/char_07_village_medic.glb",
    GREEN_SLIME.model,
    "models/characters_art/char_01_wolf_archer.glb",
    SMALL_WOLF.model,
];

/// Model of a weapon; forged ones have one for every element.
pub fn weapon(make: Make) -> String {
    let (plain, forged) = match make.kind {
        WeaponKind::Sword => ("models/weapons/sword_black_crystal.glb", "sword"),
        WeaponKind::Fist => ("models/weapons/gauntlet_iron.glb", "gauntlet"),
        WeaponKind::Bow => ("models/weapons/bow_hunter.glb", "bow"),
        WeaponKind::Staff => ("models/weapons/staff_nature_heal.glb", "staff"),
        WeaponKind::Whip => ("models/weapons/whip_leather.glb", "whip"),
        WeaponKind::Spear => ("models/weapons/spear_guard.glb", "spear"),
        WeaponKind::Axe => ("models/weapons/axe_woodcutter.glb", "axe"),
        WeaponKind::Hammer => ("models/weapons/warhammer_forge.glb", "warhammer"),
        WeaponKind::Shield => ("models/weapons/shield_oak_crest.glb", "shield"),
        WeaponKind::Dagger => ("models/weapons/dagger_scout.glb", "dagger"),
    };
    match make.forged {
        None => plain.into(),
        Some((e, _)) => format!("models/weapons_elem/{forged}_{}.glb", e.id()),
    }
}

pub const LIKA: &str = "models/characters_art/char_29_lika.glb";
pub const BARU: &str = "models/characters_art/char_28_baru_and_dragon.glb";
/// The three who can act for the god.
const NOAH: &str = "models/catalog_c01/c01_08_paladin.glb";
const GURU: &str = "models/characters_art/char_08_guru_goblin_elder.glb";
const MIRA: &str = "models/characters_art/char_16_mira_elf_chef.glb";
const SHAMAN: &str = "models/catalog_d01/d01_09_goblin_sham.glb";
/// The first follower, once he has a name.
pub const BUDDY: &str = GOBLIN.model;
/// The hunter who tests the hero, seen on the lane.
pub const RIVAL: Look = look("models/catalog_a01/a01_03_hunter_m.glb", 0.8, 2.4, MARCH);
/// People and creatures of the story, by the id of their `Npc`.
pub fn person(id: &str) -> Look {
    let human = |model| look(model, 0.7, 2.5, MARCH);
    match id.trim_end_matches(char::is_numeric) {
        "lika" => human(LIKA),
        "baru" => human(BARU),
        "chief" => human("models/characters_art/char_04_village_chief_ram.glb"),
        "fio" => human("models/characters_art/char_03_fio_fox_merchant.glb"),
        "sephia" => human("models/characters_art/char_09_goddess_sephia.glb"),
        "ryan" => human("models/characters_art/char_10_hero_ryan.glb"),
        "taxman" => human("models/catalog_c01/c01_01_noble_m.glb"),
        "koyuki" => human("models/characters_art/char_17_koyuki_miko.glb"),
        "noah" => human(NOAH),
        "guru" => human(GURU),
        "mira" => human(MIRA),
        "gob" => Look {
            size: 1.05,
            ..SMALL_GOBLIN
        },
        "buddy" => GOBLIN,
        "shaman" => human(SHAMAN),
        "kid" => look("models/catalog_a03/a03_04_child.glb", 0.5, 2.5, MARCH),
        "hunter" => human(RIVAL.model),
        "envoy" => GARGOYLE,
        "captain" => human("models/catalog_b04/b04_01_captain.glb"),
        "noble" => human("models/catalog_c01/c01_02_noble_f.glb"),
        "scholar" => human("models/catalog_c01/c01_03_scholar.glb"),
        "gladiator" => human("models/catalog_b03/b03_07_gladiator.glb"),
        "king" => human("models/catalog_a03/a03_03_grandpa.glb"),
        "pope" => human("models/catalog_b02/b02_05_cleric.glb"),
        "armor" => human("models/catalog_c01/c01_08_paladin.glb"),
        "chef" => human("models/catalog_e04/e04_06_pig_chef.glb"),
        "ox" => human("models/catalog_c04/c04_07_minotaur.glb"),
        "serpent" => human("models/catalog_c04/c04_05_lamia.glb"),
        "owl" => human("models/catalog_c04/c04_10_owlfolk.glb"),
        "tiger" => human("models/catalog_c03/c03_01_tiger.glb"),
        "sentry" => human("models/catalog_c01/c01_10_guard.glb"),
        "dad" => human("models/catalog_a02/a02_02_carpenter.glb"),
        "mom" => human("models/catalog_c01/c01_07_farm_wife.glb"),
        "granny" => human("models/catalog_a03/a03_02_granny.glb"),
        "soldier" => human(SOLDIERS[id.ends_with('1') as usize].model),
        "guard" => human(GUARD.model),
        "knight" => human("models/catalog_b01/b01_02_knight.glb"),
        "fishman" => human("models/catalog_a01/a01_02_fisherman_m.glb"),
        "umbrella" | "haru" => look(
            "models/characters_art/char_13_nameless.glb",
            0.75,
            2.5,
            MARCH,
        ),
        "shadow" => SHADOW_ON_FOOT,
        "turtle" => human("models/catalog_f04/f04_02_tort_merch.glb"),
        "cloak" | "ichi" => human("models/catalog_f04/f04_09_crow_thief.glb"),
        "mochi" => Look { size: 2.2, ..MOCHI },
        "bandit" => human(ROBBERS[id.ends_with('1') as usize].model),
        "youth" => human("models/catalog_b03/b03_10_gunner.glb"),
        "trader" => human("models/catalog_a02/a02_07_merchant.glb"),
        "hiel" => human("models/characters_art/char_07_village_medic.glb"),
        "sisi" => human("models/characters_art/char_06_sisi_arachne_compact.glb"),
        "alicia" => human("models/characters_art/char_11_saintess_alicia.glb"),
        "adventurer" => human(match id.as_bytes().last() {
            Some(b'0') => "models/catalog_b01/b01_01_swordsman.glb",
            Some(b'1') => "models/catalog_b01/b01_04_archer.glb",
            _ => "models/catalog_b01/b01_05_axe_warrior.glb",
        }),
        "stonefolk" => human(if id.ends_with('1') {
            "models/catalog_a03/a03_07_mother.glb"
        } else {
            "models/catalog_a03/a03_08_father.glb"
        }),
        "oldtree" => Look {
            size: 2.0,
            ..OLD_TREE
        },
        "oldman" | "grum" => human("models/characters_art/char_12_demon_king_grum.glb"),
        "bat" => SMALL_BAT,
        "wolf" => STORY_WOLF,
        "beast" => Look { size: 0.7, ..BEAST },
        "slime" => Look {
            size: 0.55,
            ..WATER_SLIME
        },
        _ => human("models/characters_art/char_30_old_jack.glb"),
    }
}
/// Who stands at the door of a village building.
pub const KEEPERS: [(&str, &str); 4] = [
    ("shop", "models/catalog_a02/a02_07_merchant.glb"),
    ("tavern", "models/catalog_a02/a02_09_tavern_maid.glb"),
    ("restaurant", "models/catalog_a01/a01_10_chef_m.glb"),
    ("farm", "models/catalog_a01/a01_01_farmer_f.glb"),
];

#[cfg(test)]
mod tests {
    use super::*;
    use game_core::{metal::Metal, orb::OrbColor};

    #[test]
    fn every_model_exists() {
        let mut all: Vec<&str> = RESIDENTS.to_vec();
        all.extend(KEEPERS.map(|k| k.1));
        let people = [
            "sephia",
            "lika",
            "baru",
            "villager",
            "chief",
            "fio",
            "ryan",
            "taxman",
            "wolf",
            "beast",
            "slime0",
            "gob0",
            "buddy",
            "shaman",
            "kid0",
            "hunter0",
            "envoy",
            "koyuki",
            "noah",
            "guru",
            "mira",
            "turtle",
            "cloak",
            "captain",
            "ichi",
            "umbrella",
            "haru",
            "shadow",
            "mochi",
            "bandit0",
            "bandit1",
            "youth",
            "trader0",
            "hiel",
            "sisi",
            "alicia",
            "adventurer0",
            "adventurer1",
            "adventurer2",
            "stonefolk0",
            "stonefolk1",
            "oldtree",
            "oldman",
            "grum",
            "bat",
            "noble",
            "scholar",
            "gladiator",
            "king",
            "pope",
            "armor",
            "chef",
            "ox",
            "serpent",
            "owl",
            "tiger",
            "sentry",
            "dad",
            "mom",
            "granny",
            "knight",
            "soldier0",
            "soldier1",
            "guard",
            "fishman",
        ];
        all.extend((0..6).map(|c| young_dragon(c, c > 2).model));
        all.extend(Form::ALL.map(|f| grown(f).unwrap().model));
        for f in [
            Fight::Duel,
            Fight::Cloaks,
            Fight::Horns,
            Fight::Mochi,
            Fight::Eyes,
            Fight::Tree,
            Fight::Statues,
            Fight::Armor,
            Fight::Guards,
            Fight::Chills,
            Fight::Frost,
            Fight::Forgotten,
            Fight::Blank,
            Fight::Stamps,
            Fight::Scale,
        ] {
            all.extend((0..2).map(|i| story_enemy(f, i).unwrap().model));
        }
        all.extend(people.map(|id| person(id).model));
        for castle in [false, true] {
            all.extend((0..2).map(|i| contestant(castle, i).model));
        }
        all.extend(NEST_RESIDENTS);
        all.extend(HILL_RESIDENTS);
        all.extend(Form::ALL.map(|f| hero(Some(f)).model));
        all.extend(Form::AGENTS.map(|f| hero(Some(f)).model));
        for nest in [false, true] {
            all.extend(Kind::ALL.into_iter().filter_map(|k| worker(k, nest)));
        }
        for level in 1..=5 {
            all.extend(Kind::ALL.map(|k| building(k, level).0));
        }
        for i in 0..8 {
            for floor in 0..5 {
                all.extend([true, false].map(|boss| enemy(floor, boss, i, i == 4).model));
            }
            for area in Area::ALL {
                all.extend([true, false].map(|e| foe(area, i as u32, e).model));
            }
        }
        let mut weapons = vec![];
        for kind in WeaponKind::ALL {
            weapons.push(weapon(Make::plain(kind)));
            weapons.extend(OrbColor::ALL.map(|e| weapon(Make::forged(kind, e, Metal::Iron))));
        }
        weapons.extend(OrbColor::ALL.map(|e| format!("models/ores/{}.glb", e.ore())));
        weapons.extend(Metal::ALL.map(|m| format!("models/ores/{}.glb", m.ore())));
        for m in all.into_iter().map(String::from).chain(weapons) {
            let file = format!("{}/../../../{m}", env!("CARGO_MANIFEST_DIR"));
            assert!(std::path::Path::new(&file).exists(), "{m}");
        }
    }
    #[test]
    fn keepers_have_a_building() {
        let village = game_core::world::Village::miru();
        for (id, _) in KEEPERS {
            assert!(village.places.iter().any(|p| p.id == id), "{id}");
        }
    }
}
