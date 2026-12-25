//! Integrated Phase 1 game state: village, gather, shop, battle,
//! guild board (chapter 1), merge, dialogue flags. Pure logic, no IO.
use crate::{battle::Battle, dialogue::Dialogue, dungeon::{Dungeon, DungeonEvent},
    evolution::{EvolutionTree, Recipe}, gather::GatherField, inventory::Inventory,
    level::Progression, quest::{Quest, QuestKind}, rng::Rng, shop::Shop,
    skill::Skill, skill_catalog::SKILL_RECIPES, world::Village};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GameState {
    pub village: Village, pub gather: GatherField, pub inventory: Inventory,
    pub shop: Shop, pub quests: Vec<Quest>, pub skills: Vec<Skill>,
    pub evolution: EvolutionTree, pub battle: Option<Battle>,
    pub dialogue: Option<Dialogue>, pub flags: Vec<String>,
    pub progression: Progression, pub dungeon: Option<Dungeon>,
    pub battle_from_dungeon: bool, pub departed: bool, pub rng: Rng,
}
impl GameState {
    pub fn new_game(seed: u64) -> Self { Self {
        village: Village::miru(), gather: GatherField::starter(),
        inventory: Inventory { gold: 100, ..Default::default() },
        shop: Shop::default(), progression: Progression::default(),
        dungeon: None, battle_from_dungeon: false, departed: false,
        rng: Rng::new(seed),
        quests: vec![Quest::new("daily_gather_herb", QuestKind::Daily, 1),
            Quest::new("daily_calm_slime", QuestKind::Daily, 1),
            Quest::new("main_ch1_unregistered", QuestKind::Main, 3)],
        // One starter skill per element, in OrbColor::ALL order:
        // fire, wood, water, earth, light, dark, wind.
        skills: vec![Skill::new("fireball"), Skill::new("cooking"),
            Skill::new("water_jet"), Skill::new("stone_wall"),
            Skill::new("heal"), Skill::new("appraisal"),
            Skill::new("wind_step"),
            Skill::new("body_art")], // basic skill: any-color exp
        evolution: EvolutionTree { discovered: vec![], recipes: SKILL_RECIPES.iter()
            .map(|(a, b, r)| Recipe { a: a.to_string(), b: b.to_string(),
                result: r.to_string() }).collect() },
        battle: None, dialogue: Some(Dialogue::lika_baru_intro()), flags: vec![] } }
    pub fn tick_village(&mut self, dt: f32) {
        let (x, z) = (self.village.player_x, self.village.player_z);
        for item in self.gather.tick(x, z, dt, 3.0, 20.0) {
            self.inventory.add(&item, 1);
            self.gain_exp(2, 1); // starter-village grinding always counts
        }
        self.shop.tick(&mut self.inventory, dt);
        // Daily gather quest auto-completes when objective met.
        if self.inventory.count("herb") >= 3 {
            if let Some(q) = self.quests.iter_mut().find(|q| q.id == "daily_gather_herb") { q.complete(); } } }
    pub fn level(&self) -> u32 { self.progression.level }
    pub fn gain_exp(&mut self, base: u32, source_level: u32) -> u32 {
        let owned: Vec<String> = self.skills.iter().map(|s| s.id.clone()).collect();
        let mut rng = self.rng.clone();
        let gained = self.progression.gain_exp(base, source_level, &owned, &mut rng);
        self.rng = rng; gained }
    /// Take a pending level-up 1-of-3 skill choice.
    pub fn choose_level_skill(&mut self, idx: usize) -> Option<String> {
        let id = self.progression.choose(idx)?;
        if !self.skills.iter().any(|s| s.id == id) { self.skills.push(Skill::new(&id)); }
        Some(id) }
    /// Leaving the starter village is always the player's choice, any time,
    /// at any level; returning is equally free. Nothing locks either way.
    pub fn leave_village(&mut self) { self.departed = true; }
    pub fn return_village(&mut self) { self.departed = false; }
    pub fn enter_dungeon(&mut self, floor: u32) {
        self.dungeon = Some(Dungeon::generate(floor, &mut self.rng)); }
    /// Advance to the next dungeon room; encounters start orb battles.
    pub fn dungeon_advance(&mut self) -> Option<DungeonEvent> {
        let next = self.dungeon.as_ref()?.next_room()?;
        self.dungeon_move(next) }
    pub fn dungeon_move(&mut self, room: usize) -> Option<DungeonEvent> {
        let ev = self.dungeon.as_mut()?.move_to(room);
        if let DungeonEvent::Encounter { boss } = ev {
            let d = self.dungeon.as_ref().unwrap();
            let (count, hp) = if boss { (3, 160.0) } else { (4, 50.0) };
            let lvl = d.enemy_level(boss);
            self.battle = Some(Battle::encounter(&mut self.rng, count,
                hp + lvl as f32 * 8.0, lvl, if boss { 150 } else { 45 }, boss));
            self.battle_from_dungeon = true;
        }
        Some(ev) }
    pub fn open_treasure(&mut self) -> Option<(u32, &'static str)> {
        let mut rng = self.rng.clone();
        let loot = self.dungeon.as_mut()?.open_treasure(&mut rng);
        self.rng = rng;
        if let Some((gold, item)) = loot {
            self.inventory.gold += gold; self.inventory.add(item, 2); }
        loot }
    /// Retreat to the village: always allowed, keeps loot and exp.
    pub fn retreat_dungeon(&mut self) {
        self.dungeon = None; self.battle = None; self.battle_from_dungeon = false;
        self.return_village(); }
    pub fn accept_quest(&mut self, id: &str) -> bool {
        let ok = self.quests.iter_mut().find(|q| q.id == id).map(|q| q.accept()).unwrap_or(false);
        if ok && id == "main_ch1_unregistered" { self.start_battle(); } ok }
    pub fn start_battle(&mut self) { self.battle = Some(Battle::chapter1(&mut self.rng)); }
    pub fn tick_battle(&mut self, dt: f32) {
        if let Some(b) = &mut self.battle { b.tick(dt);
            if b.finished && b.won {
                // Element skills gain their color's exp; body art gains
                // from every clear of any of the seven colors.
                let (exp_by_color, body_exp) = (b.skill_exp, b.body_exp);
                for s in &mut self.skills {
                    match s.id.as_str() {
                        "body_art" => s.gain(body_exp),
                        id => if let Some(c) = crate::skill_catalog::skill_def(id)
                            .and_then(|d| d.element) {
                            s.gain(exp_by_color[c as usize]); } } }
                let (reward, src, boss) = (b.reward_exp, b.source_level, b.boss);
                self.gain_exp(reward, src);
                if self.battle_from_dungeon {
                    if let Some(d) = &mut self.dungeon { d.mark_cleared(); }
                    if boss { self.inventory.gold += 200;
                        if !self.flags.contains(&"dungeon_boss_cleared".into()) {
                            self.flags.push("dungeon_boss_cleared".into()); } }
                } else {
                    if let Some(q) = self.quests.iter_mut()
                        .find(|q| q.id == "main_ch1_unregistered") { q.complete(); }
                    if !self.flags.contains(&"ch1_cleared".into()) {
                        self.flags.push("ch1_cleared".into());
                        self.dialogue = Some(Dialogue::hotspring_event()); }
                }
                self.battle = None; self.battle_from_dungeon = false; } } }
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
    #[test] fn dungeon_flow_and_retreat() { let mut g = GameState::new_game(7);
        g.enter_dungeon(1); assert!(g.dungeon.is_some());
        let ev = g.dungeon_advance().unwrap();
        assert!(matches!(ev, DungeonEvent::Encounter { boss: false }));
        assert!(g.battle.is_some() && g.battle_from_dungeon);
        for _ in 0..6000 { g.tick_battle(0.1); if g.battle.is_none() { break; } }
        assert!(g.level() >= 2, "dungeon exp levels the player");
        assert!(!g.progression.pending_choices.is_empty());
        let before = g.skills.len();
        assert!(g.choose_level_skill(0).is_some());
        assert_eq!(g.skills.len(), before + 1);
        g.retreat_dungeon();
        assert!(g.dungeon.is_none() && !g.departed); }
    #[test] fn leave_village_anytime() { let mut g = GameState::new_game(7);
        g.leave_village(); assert!(g.departed);
        g.return_village(); assert!(!g.departed); }
    #[test] fn save_roundtrip() { let g = GameState::new_game(7);
        let back = GameState::from_json(&g.to_json()).unwrap();
        assert_eq!(back.quests.len(), 3); assert_eq!(back.inventory.gold, 100); } }
