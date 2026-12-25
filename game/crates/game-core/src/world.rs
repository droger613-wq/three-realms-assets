//! Miru Village exploration: locked-isometric plane movement, buildings, NPCs.
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Place { pub id: String, pub name_key: String, pub model: String,
    pub x: f32, pub z: f32, pub interact: String }
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Npc { pub id: String, pub name_key: String, pub portrait: String, pub x: f32, pub z: f32 }
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Village { pub places: Vec<Place>, pub npcs: Vec<Npc>,
    pub player_x: f32, pub player_z: f32, pub bounds: f32 }
impl Village {
    pub fn miru() -> Self { Self { player_x: 0.0, player_z: 0.0, bounds: 12.0,
        places: vec![
            place("guild", "building.guild_hall", "models/scenes/scene_guild_hall_board.glb", -4.0, -6.0, "quest_board"),
            place("shop", "building.shop", "models/buildings/general_shop_house.glb", 4.0, -6.0, "shop"),
            place("tavern", "building.tavern", "models/scenes/scene_tavern_inn.glb", -7.0, 0.0, "rest"),
            place("smithy", "building.smithy", "models/buildings/smithy_workshop.glb", 7.0, 0.0, "craft"),
            place("hotspring", "building.hotspring", "models/scenes/scene_hotspring_ryokan.glb", 0.0, 8.0, "hotspring")],
        npcs: vec![
            Npc { id: "lika".into(), name_key: "npc.lika".into(), portrait: "lika".into(), x: -2.0, z: -4.0 },
            Npc { id: "baru".into(), name_key: "npc.baru".into(), portrait: "baru".into(), x: 6.0, z: -2.0 },
            Npc { id: "villager".into(), name_key: "npc.villager".into(), portrait: "villager".into(), x: 2.0, z: 3.0 }] } }
    pub fn move_player(&mut self, dx: f32, dz: f32, dt: f32) {
        let len = (dx * dx + dz * dz).sqrt();
        if len > 0.0 { let s = 5.0 * dt / len;
            self.player_x = (self.player_x + dx * s).clamp(-self.bounds, self.bounds);
            self.player_z = (self.player_z + dz * s).clamp(-self.bounds, self.bounds); } }
    pub fn nearest_interact(&self, range: f32) -> Option<&Place> {
        self.places.iter().filter(|p| dist(p.x, p.z, self.player_x, self.player_z) <= range)
            .min_by(|a, b| dist(a.x, a.z, self.player_x, self.player_z)
                .partial_cmp(&dist(b.x, b.z, self.player_x, self.player_z)).unwrap()) }
}
fn place(id: &str, k: &str, m: &str, x: f32, z: f32, i: &str) -> Place {
    Place { id: id.into(), name_key: k.into(), model: m.into(), x, z, interact: i.into() } }
fn dist(x: f32, z: f32, px: f32, pz: f32) -> f32 { ((x - px).powi(2) + (z - pz).powi(2)).sqrt() }
#[cfg(test)] mod tests { use super::*;
    #[test] fn movement_and_interact() { let mut v = Village::miru();
        v.move_player(0.0, -1.0, 1.0); assert!(v.player_z < 0.0);
        v.player_x = -4.0; v.player_z = -5.0;
        assert_eq!(v.nearest_interact(3.0).unwrap().interact, "quest_board"); } }
