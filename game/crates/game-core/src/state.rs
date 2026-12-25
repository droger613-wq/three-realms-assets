//! Integrated Phase 1 game state: village, gather, shop, battle,
//! guild board (chapter 1), merge, dialogue flags. Pure logic, no IO.
use crate::{battle::Battle, dialogue::Dialogue, evolution::{EvolutionTree, Recipe},
    gather::GatherField, inventory::Inventory, quest::{Quest, QuestKind},
    rng::Rng, shop::Shop, skill::Skill, world::Village};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GameState {
    pub village: Village, pub gather: GatherField, pub inventory: Inventory,
    pub shop: Shop, pub quests: Vec<Quest>, pub skills: Vec<Skill>,
    pub evolution: EvolutionTree, pub battle: Option<Battle>,
    pub dialogue: Option<Dialogue>, pub flags: Vec<String>,
    pub level: u8, pub rng: Rng,
}
impl GameState {
    pub fn new_game(seed: u64) -> Self { Self {
        village: Village::miru(), gather: GatherField::starter(),
        inventory: Inventory { gold: 100, ..Default::default() },
        shop: Shop::default(), level: 1, rng: Rng::new(seed),
        quests: vec![Quest::new("daily_gather_herb", QuestKind::Daily, 1),
            Quest::new("daily_calm_slime", QuestKind::Daily, 1),
            Quest::new("main_ch1_unregistered", QuestKind::Main, 3)],
        // One starter skill per element, in OrbColor::ALL order:
        // fire, wood, water, earth, light, dark.
        skills: vec![Skill::new("fireball"), Skill::new("cooking"),
            Skill::new("water_jet"), Skill::new("stone_wall"),
            Skill::new("heal"), Skill::new("appraisal")],
        evolution: EvolutionTree { discovered: vec![], recipes: vec![
            Recipe { a: "cooking".into(), b: "heal".into(), result: "medicinal_food".into() },
            Recipe { a: "fireball".into(), b: "appraisal".into(), result: "weakness_sight".into() }] },
        battle: None, dialogue: Some(Dialogue::lika_baru_intro()), flags: vec![] } }
    pub fn tick_village(&mut self, dt: f32) {
        let (x, z) = (self.village.player_x, self.village.player_z);
        for item in self.gather.tick(x, z, dt, 3.0, 20.0) { self.inventory.add(&item, 1); }
        self.shop.tick(&mut self.inventory, dt);
        // Daily gather quest auto-completes when objective met.
        if self.inventory.count("herb") >= 3 {
            if let Some(q) = self.quests.iter_mut().find(|q| q.id == "daily_gather_herb") { q.complete(); } } }
    pub fn accept_quest(&mut self, id: &str) -> bool {
        let ok = self.quests.iter_mut().find(|q| q.id == id).map(|q| q.accept()).unwrap_or(false);
        if ok && id == "main_ch1_unregistered" { self.start_battle(); } ok }
    pub fn start_battle(&mut self) { self.battle = Some(Battle::chapter1(&mut self.rng)); }
    pub fn tick_battle(&mut self, dt: f32) {
        if let Some(b) = &mut self.battle { b.tick(dt);
            if b.finished && b.won {
                for (i, exp) in b.skill_exp.iter().enumerate() {
                    if let Some(s) = self.skills.get_mut(i) { s.gain(*exp); } }
                if let Some(q) = self.quests.iter_mut()
                    .find(|q| q.id == "main_ch1_unregistered") { q.complete(); }
                if !self.flags.contains(&"ch1_cleared".into()) {
                    self.flags.push("ch1_cleared".into());
                    self.dialogue = Some(Dialogue::hotspring_event()); }
                self.battle = None; } } }
    /// Merge two Lv4+ skills into evolved skill (minimal evolution tree).
    pub fn merge_skills(&mut self, a: &str, b: &str) -> Option<String> {
        let ready = [a, b].iter().all(|id| self.skills.iter()
            .find(|s| s.id == *id).map(|s| s.can_merge()).unwrap_or(false));
        if !ready { return None; }
        let result = self.evolution.merge(a, b)?;
        if !self.skills.iter().any(|s| s.id == result) {
            self.skills.push(Skill::new(&result)); } Some(result) }
    pub fn to_json(&self) -> String { serde_json::to_string(self).expect("state serialize") }
    pub fn from_json(s: &str) -> Result<Self, String> {
        serde_json::from_str(s).map_err(|e| e.to_string()) }
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn chapter1_flow() { let mut g = GameState::new_game(7);
        assert!(g.accept_quest("main_ch1_unregistered")); assert!(g.battle.is_some());
        for _ in 0..3000 { g.tick_battle(0.1); if g.battle.is_none() { break; } }
        assert!(g.flags.contains(&"ch1_cleared".to_string()));
        assert_eq!(g.dialogue.as_ref().unwrap().id, "hotspring"); }
    #[test] fn merge_needs_level() { let mut g = GameState::new_game(7);
        assert!(g.merge_skills("cooking", "heal").is_none());
        for s in &mut g.skills { s.gain(500); }
        assert_eq!(g.merge_skills("cooking", "heal").as_deref(), Some("medicinal_food")); }
    #[test] fn save_roundtrip() { let g = GameState::new_game(7);
        let back = GameState::from_json(&g.to_json()).unwrap();
        assert_eq!(back.quests.len(), 3); assert_eq!(back.inventory.gold, 100); } }
