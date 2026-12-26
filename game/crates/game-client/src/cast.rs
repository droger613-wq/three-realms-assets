//! Who plays whom: every choice of character and monster model that depends on
//! the situation. `game/CHARACTERS.md` lists the models still waiting for a part.
use crate::actors::Clip;
use game_core::{harvest::Area, town::Kind};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    pub model: &'static str,
    pub size: f32,
    /// Height at size 1, for the health bar.
    pub tall: f32,
    /// Walk cycle; None for still models, which wobble instead.
    pub walk: Option<Clip>,
}
const fn look(model: &'static str, size: f32, tall: f32, walk: Option<Clip>) -> Look {
    Look {
        model,
        size,
        tall,
        walk,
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
const MUSHROOM: Look = look("models/monsters/mushroom.glb", 0.42, 3.5, WADDLE);
const MUSHROOM_KING: Look = look("models/monsters/mushroom_king.glb", 0.72, 3.8, WADDLE);
const GOBLIN: Look = look("models/catalog_d01/d01_07_goblin_war.glb", 0.78, 2.1, MARCH);
const GOBLIN_ARCHER: Look = look(
    "models/catalog_d01/d01_08_goblin_arch.glb",
    0.78,
    2.1,
    MARCH,
);
const GOBLIN_KING: Look = look("models/catalog_d01/d01_10_goblin_king.glb", 1.1, 2.5, MARCH);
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
/// its three themes: goblins, the undead, creatures of the dark.
pub fn enemy(floor: u32, boss: bool, index: usize) -> Look {
    if floor == 0 {
        return match index {
            4 => MUSHROOM_KING,
            i if i % 2 == 1 => MUSHROOM,
            _ => BLACK_SLIME,
        };
    }
    let (chief, crowd) = match (floor - 1) % 3 {
        0 => (GOBLIN_KING, [GOBLIN, WATER_SLIME, GOBLIN_ARCHER]),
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

/// Monster of a harvest run. Animated models cost more, so still slimes make up
/// most of the crowd.
pub fn foe(area: Area, id: u32, elite: bool) -> Look {
    let (common, special, chief) = match area {
        Area::Meadow => (WATER_SLIME, [GREEN_SLIME, MUSHROOM], KING_SLIME),
        Area::Woods => (BLACK_SLIME, [GOBLIN, WOLF], GOBLIN_KING),
        Area::Quarry => (BLACK_SLIME, [BONES, BAT], BONES_KNIGHT),
    };
    let look = if elite {
        chief
    } else if id % 4 == 0 {
        special[(id / 4 % 2) as usize]
    } else {
        common
    };
    Look {
        size: look.size * if elite { 1.0 } else { 0.86 },
        ..look
    }
}

/// Who works at a settlement building.
pub fn worker(kind: Kind) -> Option<&'static str> {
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

/// People the player talks to in the village.
pub fn npc(id: &str) -> &'static str {
    match id {
        "lika" => "models/characters/female_lika_slim.glb",
        "baru" => "models/characters_art/char_28_baru_and_dragon.glb",
        _ => "models/catalog_a03/a03_03_grandpa.glb",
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

    #[test]
    fn every_model_exists() {
        let mut all: Vec<&str> = RESIDENTS.to_vec();
        all.extend(KEEPERS.map(|k| k.1));
        all.extend(["lika", "baru", "villager"].map(npc));
        all.extend(Kind::ALL.into_iter().filter_map(worker));
        for i in 0..6 {
            for floor in 0..5 {
                all.extend([true, false].map(|boss| enemy(floor, boss, i).model));
            }
            for area in Area::ALL {
                all.extend([true, false].map(|e| foe(area, i as u32 * 4, e).model));
            }
        }
        for m in all {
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
