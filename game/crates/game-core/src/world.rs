//! Miru Village exploration: locked-isometric plane movement, buildings, NPCs.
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
/// How close the player stands to use a place or talk.
pub const INTERACT_RANGE: f32 = 3.6;

impl Village {
    pub fn miru() -> Self {
        Self {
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
    /// The clearing where the story begins: nothing but woods around it.
    pub fn forest() -> Self {
        Self {
            places: vec![],
            npcs: vec![],
            player_x: 5.5,
            player_z: 6.0,
            bounds: 11.0,
        }
    }
    pub fn move_player(&mut self, dx: f32, dz: f32, dt: f32) {
        let len = (dx * dx + dz * dz).sqrt();
        if len > 0.0 {
            let s = 5.0 * dt / len;
            self.player_x = (self.player_x + dx * s).clamp(-self.bounds, self.bounds);
            self.player_z = (self.player_z + dz * s).clamp(-self.bounds, self.bounds);
            let solid = self.places.iter().map(|p| (p.x, p.z, BUILDING_RADIUS));
            for (x, z, radius) in solid.chain([WELL]) {
                let d = dist(x, z, self.player_x, self.player_z);
                if d < radius && d > 0.0 {
                    self.player_x = x + (self.player_x - x) / d * radius;
                    self.player_z = z + (self.player_z - z) / d * radius;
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
