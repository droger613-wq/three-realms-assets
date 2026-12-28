//! Miru Village exploration: locked-isometric plane movement, buildings, NPCs.
use crate::story::Ground;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Place {
    pub id: String,
    pub name_key: String,
    pub model: String,
    pub x: f32,
    pub z: f32,
    pub interact: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Npc {
    pub id: String,
    pub name_key: String,
    pub portrait: String,
    pub x: f32,
    pub z: f32,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Village {
    pub places: Vec<Place>,
    pub npcs: Vec<Npc>,
    pub player_x: f32,
    pub player_z: f32,
    pub bounds: f32,
    /// Something solid that is not a place: (x, z, radius).
    #[serde(default = "well")]
    pub round: (f32, f32, f32),
}
fn well() -> (f32, f32, f32) {
    WELL
}
impl Npc {
    /// `id` may end in a number to tell several of a kind apart.
    pub fn new(id: &str, x: f32, z: f32) -> Self {
        let kind = id.trim_end_matches(char::is_numeric);
        Self {
            id: id.into(),
            name_key: format!("npc.{kind}"),
            portrait: kind.into(),
            x,
            z,
        }
    }
}
/// Buildings are solid within this distance of their centre.
const BUILDING_RADIUS: f32 = 2.4;
/// The village well, solid as well: (x, z, radius).
pub const WELL: (f32, f32, f32) = (-2.0, 1.0, 1.0);
/// The big pot in the middle of the den.
pub const DEN_POT: (f32, f32) = (2.6, 2.4);
/// The spring on the hill, with stones around it.
pub const SPRING: (f32, f32) = (-3.4, 3.6);
/// The stage of the auction.
pub const FAIR_STAGE: (f32, f32) = (-1.6, -5.0);
/// How close the player stands to use a place or talk.
pub const INTERACT_RANGE: f32 = 3.6;

impl Village {
    pub fn miru() -> Self {
        Self {
            round: WELL,
            player_x: 0.0,
            player_z: 0.0,
            bounds: 12.0,
            places: vec![
                place(
                    "guild",
                    "building.guild_hall",
                    "models/buildings_art/bld_01_guild_hall.glb",
                    -4.0,
                    -6.0,
                    "quest_board",
                ),
                place(
                    "shop",
                    "building.shop",
                    "models/buildings_art/bld_15_warehouse_market.glb",
                    4.0,
                    -6.0,
                    "shop",
                ),
                place(
                    "tavern",
                    "building.tavern",
                    "models/buildings_art/bld_02_tavern.glb",
                    -7.0,
                    0.0,
                    "rest",
                ),
                place(
                    "smithy",
                    "building.smithy",
                    "models/buildings_art/bld_06_smithy_workshop.glb",
                    7.0,
                    0.0,
                    "craft",
                ),
                place(
                    "hotspring",
                    "building.hotspring",
                    "models/buildings_art/bld_03_hotspring_ryokan.glb",
                    0.0,
                    8.0,
                    "hotspring",
                ),
                place(
                    "shrine",
                    "building.shrine",
                    "models/buildings_art/bld_04_shrine_torii.glb",
                    -10.0,
                    -8.0,
                    "pray",
                ),
                place(
                    "farm",
                    "building.farm",
                    "models/buildings_art/bld_07_farm_cottage.glb",
                    10.0,
                    -8.0,
                    "farm",
                ),
                place(
                    "apothecary",
                    "building.apothecary",
                    "models/buildings_art/bld_09_apothecary.glb",
                    -10.0,
                    6.0,
                    "shop",
                ),
                place(
                    "restaurant",
                    "building.restaurant",
                    "models/buildings_art/bld_14_restaurant.glb",
                    10.0,
                    6.0,
                    "eat",
                ),
                place(
                    "bamboo",
                    "building.bamboo",
                    "models/buildings_art/bld_16_bamboo_path.glb",
                    0.0,
                    -11.0,
                    "walk",
                ),
                place(
                    "dungeon",
                    "building.dungeon",
                    "models/buildings_art/bld_08_mine_entrance.glb",
                    -11.0,
                    -11.0,
                    "dungeon",
                ),
            ],
            npcs: vec![
                Npc::new("lika", -2.0, -4.0),
                Npc::new("baru", 4.9, 2.3),
                Npc::new("villager", 2.0, 3.0),
            ],
        }
    }
    /// Camp of the goblins in the woods, home in the monster story. The hero
    /// wakes up in front of the cave at its back.
    pub fn den() -> Self {
        let tent = "models/scenes/scene_orc_tent.glb";
        Self {
            round: (DEN_POT.0, DEN_POT.1, 0.9),
            player_x: -7.4,
            player_z: -6.6,
            bounds: 12.0,
            places: vec![
                place(
                    "dungeon",
                    "building.den.cave",
                    "models/buildings_art/bld_08_mine_entrance.glb",
                    -10.0,
                    -10.0,
                    "dungeon",
                ),
                place(
                    "guild",
                    "building.den.totem",
                    "models/scenes/scene_tribal_totem.glb",
                    1.5,
                    -7.4,
                    "quest_board",
                ),
                place("shop", "building.den.shop", tent, 7.2, -7.2, "shop"),
                place(
                    "tavern",
                    "building.den.tent",
                    "models/buildings_art/bld_05_orc_tent.glb",
                    9.6,
                    -0.8,
                    "rest",
                ),
                place(
                    "smithy",
                    "building.den.forge",
                    "models/scenes/scene_forge_furnace.glb",
                    -9.6,
                    1.2,
                    "craft",
                ),
                place(
                    "bamboo",
                    "building.den.woods",
                    "models/props/prop_signpost.glb",
                    -2.0,
                    9.8,
                    "walk",
                ),
                place("farm", "building.den.nest", tent, 8.6, 8.2, "farm"),
            ],
            npcs: vec![],
        }
    }
    /// The hill between the village and the woods: a shrine that has seen
    /// better days, home in the god's story.
    pub fn hill() -> Self {
        Self {
            round: (SPRING.0, SPRING.1, 1.7),
            player_x: -3.2,
            player_z: -2.6,
            bounds: 12.0,
            places: vec![
                place(
                    "shrine",
                    "building.hill.shrine",
                    "models/buildings/old_shrine_torii.glb",
                    -7.4,
                    -7.4,
                    "pray",
                ),
                place(
                    "dungeon",
                    "building.hill.cave",
                    "models/buildings_art/bld_08_mine_entrance.glb",
                    -11.0,
                    -1.6,
                    "dungeon",
                ),
                place(
                    "guild",
                    "building.hill.board",
                    "models/scenes/scene_guild_hall_board.glb",
                    3.4,
                    -9.6,
                    "quest_board",
                ),
                place(
                    "shop",
                    "building.hill.stall",
                    "models/buildings/market_stall.glb",
                    8.8,
                    -6.0,
                    "shop",
                ),
                place(
                    "tavern",
                    "building.hill.lodge",
                    "models/buildings/cottage_house.glb",
                    10.4,
                    0.2,
                    "rest",
                ),
                place(
                    "smithy",
                    "building.hill.forge",
                    "models/scenes/scene_forge_furnace.glb",
                    -9.6,
                    4.8,
                    "craft",
                ),
                place(
                    "bamboo",
                    "building.hill.bamboo",
                    "models/scenes/scene_bamboo_grove.glb",
                    -2.0,
                    10.0,
                    "walk",
                ),
                place(
                    "farm",
                    "building.hill.yard",
                    "models/props/prop_signpost.glb",
                    8.2,
                    8.2,
                    "farm",
                ),
            ],
            npcs: vec![],
        }
    }
    /// The clearing where the story begins: nothing but woods around it.
    pub fn forest() -> Self {
        Self {
            round: WELL,
            places: vec![],
            npcs: vec![],
            player_x: 5.5,
            player_z: 6.0,
            bounds: 11.0,
        }
    }
    /// The old tree in the middle of the woods.
    pub const TREE: (f32, f32) = (-5.6, -5.6);
    /// Deep in the woods.
    pub fn woods() -> Self {
        Self {
            round: (Self::TREE.0, Self::TREE.1, 2.4),
            player_x: 7.4,
            player_z: 7.4,
            ..Self::forest()
        }
    }
    /// The middle of the door in the north.
    pub const DOOR: (f32, f32) = (-6.6, -6.6);
    pub fn ruins() -> Self {
        Self {
            round: (Self::DOOR.0, Self::DOOR.1, 3.0),
            player_x: 6.6,
            player_z: 6.6,
            ..Self::forest()
        }
    }
    /// The two rows of chairs, with a small one between them.
    pub const SEAT: (f32, f32) = (-3.4, -3.4);
    pub fn hall() -> Self {
        Self {
            round: (Self::SEAT.0, Self::SEAT.1, 1.0),
            player_x: 7.4,
            player_z: 7.4,
            ..Self::forest()
        }
    }
    /// A small room somebody lived in.
    pub fn room() -> Self {
        Self {
            round: (-2.6, -2.6, 2.0),
            player_x: 2.2,
            player_z: 2.2,
            bounds: 5.0,
            ..Self::forest()
        }
    }
    /// The round door at the very bottom.
    pub const WELL_DOOR: (f32, f32) = (-3.6, -3.6);
    pub fn deep() -> Self {
        Self {
            round: (Self::WELL_DOOR.0, Self::WELL_DOOR.1, 2.6),
            player_x: 3.4,
            player_z: 3.4,
            bounds: 9.0,
            ..Self::forest()
        }
    }
    /// The broken bridge: the river is beyond the far edge.
    pub fn bridge() -> Self {
        Self {
            round: (-7.0, -1.6, 1.6),
            player_x: 3.4,
            player_z: 3.4,
            bounds: 8.0,
            ..Self::forest()
        }
    }
    /// A square inside the walls of the capital, with the throne at its head.
    pub fn city() -> Self {
        Self {
            round: (-4.6, -4.6, 1.4),
            player_x: 5.4,
            player_z: 5.4,
            bounds: 9.0,
            ..Self::forest()
        }
    }
    /// The great hall of the demon castle, laid out like the square opposite.
    pub fn castle() -> Self {
        Self::city()
    }
    /// The gate under both cities.
    pub fn gate() -> Self {
        Self {
            round: (-4.0, -4.0, 2.8),
            player_x: 3.4,
            player_z: 3.4,
            bounds: 9.0,
            ..Self::forest()
        }
    }
    /// The candles stand around one who sits in the middle.
    pub fn candles() -> Self {
        Self {
            round: (-1.6, -1.6, 1.3),
            ..Self::room()
        }
    }
    /// Around the broken pillar on the mountain.
    pub fn summit() -> Self {
        Self {
            round: (-5.0, -5.0, 1.7),
            player_x: 5.4,
            player_z: 5.4,
            bounds: 7.0,
            ..Self::forest()
        }
    }
    /// The way home that ends at a level crossing.
    pub fn crossing() -> Self {
        Self {
            round: (-5.8, -5.8, 2.0),
            player_x: 5.4,
            player_z: 5.4,
            bounds: 8.0,
            ..Self::forest()
        }
    }
    /// The hall of the great scale, which has an edge.
    pub fn great_hall() -> Self {
        Self {
            round: (-2.6, -2.6, 1.6),
            player_x: 0.6,
            player_z: 2.3,
            bounds: 3.7,
            ..Self::forest()
        }
    }
    /// Where the little door stands at home, in each of the three stories.
    pub fn little_door(ground: Ground) -> Option<(f32, f32)> {
        match ground {
            Ground::Village => Some((5.8, 6.4)),
            Ground::Den => Some((3.6, 5.6)),
            Ground::Shrine => Some((3.8, 5.8)),
            _ => None,
        }
    }
    /// Where two roads cross: room for the caravan, its stage and a crowd.
    pub fn fair() -> Self {
        Self {
            round: (FAIR_STAGE.0, FAIR_STAGE.1, 2.3),
            player_x: 0.9,
            player_z: 2.6,
            ..Self::forest()
        }
    }
    pub fn move_player(&mut self, dx: f32, dz: f32, dt: f32) {
        let len = (dx * dx + dz * dz).sqrt();
        if len > 0.0 {
            let s = 5.0 * dt / len;
            let (fx, fz) = (self.player_x, self.player_z);
            self.player_x = (self.player_x + dx * s).clamp(-self.bounds, self.bounds);
            self.player_z = (self.player_z + dz * s).clamp(-self.bounds, self.bounds);
            let solid = self.places.iter().map(|p| (p.x, p.z, BUILDING_RADIUS));
            for (x, z, radius) in solid.chain([self.round]) {
                let d = dist(x, z, self.player_x, self.player_z);
                if d < radius && d > 0.0 {
                    let (nx, nz) = ((self.player_x - x) / d, (self.player_z - z) / d);
                    self.player_x = x + nx * radius;
                    self.player_z = z + nz * radius;
                    // Straight into a wall: feel along it instead of
                    // pushing against it for ever.
                    let behind = dist(x, z, fx + dx, fz + dz) > radius;
                    if behind && dist(fx, fz, self.player_x, self.player_z) < 1.0 * dt {
                        self.player_x -= nz * 2.5 * dt;
                        self.player_z += nx * 2.5 * dt;
                    }
                }
            }
        }
    }
    pub fn nearest_interact(&self, range: f32) -> Option<&Place> {
        self.places
            .iter()
            .filter(|p| dist(p.x, p.z, self.player_x, self.player_z) <= range)
            .min_by(|a, b| {
                dist(a.x, a.z, self.player_x, self.player_z)
                    .partial_cmp(&dist(b.x, b.z, self.player_x, self.player_z))
                    .unwrap()
            })
    }
}
fn place(id: &str, k: &str, m: &str, x: f32, z: f32, i: &str) -> Place {
    Place {
        id: id.into(),
        name_key: k.into(),
        model: m.into(),
        x,
        z,
        interact: i.into(),
    }
}
fn dist(x: f32, z: f32, px: f32, pz: f32) -> f32 {
    ((x - px).powi(2) + (z - pz).powi(2)).sqrt()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn movement_and_interact() {
        let mut v = Village::miru();
        v.move_player(0.0, -1.0, 1.0);
        assert!(v.player_z < 0.0);
        v.player_x = -4.0;
        v.player_z = -5.0;
        assert_eq!(v.nearest_interact(3.0).unwrap().interact, "quest_board");
    }
}
