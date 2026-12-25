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
    /// Shared martial exp pool from any-color orb clears; spend via
    /// `upgrade_martial` on a chosen weapon art.
    #[serde(default)] pub martial_exp: u32,
    #[serde(default)] pub unlocked_nodes: Vec<String>,
    pub battle_from_dungeon: bool, pub departed: bool, pub rng: Rng,
}
impl GameState {
    pub fn new_game(seed: u64) -> Self {
        // Starter: three 1-of-3 offers, all weak tier-0 life skills.
        // No strong element skill is given at start.
        let mut rng = Rng::new(seed);
        let weak: Vec<&str> = crate::skill_catalog::weak_skills().map(|s| s.id).collect();
        let mut picked: Vec<&str> = vec![];
        let mut offers: Vec<[String; 3]> = vec![];
        for _ in 0..3 { let mut offer: Vec<String> = vec![];
            while offer.len() < 3 {
                let id = weak[rng.below(weak.len() as u64) as usize];
                if !picked.contains(&id) && !offer.iter().any(|o| o == id) {
                    offer.push(id.to_string()); } }
            picked.extend(offer.iter().map(|o| weak.iter().find(|w| **w == o).unwrap()).copied());
            offers.push([offer[0].clone(), offer[1].clone(), offer[2].clone()]); }
        let mut progression = Progression::default();
        progression.pending_choices = offers;
        Self {
        village: Village::miru(), gather: GatherField::starter(),
        inventory: Inventory { gold: 100, ..Default::default() },
        shop: Shop::default(), progression,
        dungeon: None, battle_from_dungeon: false, departed: false, martial_exp: 0, unlocked_nodes: vec![],
        rng,
        quests: vec![Quest::new("daily_gather_herb", QuestKind::Daily, 1),
            Quest::new("daily_calm_slime", QuestKind::Daily, 1),
            Quest::new("main_ch1_unregistered", QuestKind::Main, 3)],
        // No element skill at start: only the 8 basic martial arts,
        // plus three weak life skills chosen from pending offers.
        skills: vec![
            Skill::new("sword_art"), Skill::new("bow_art"),
            Skill::new("hammer_art"), Skill::new("whip_art"),
            Skill::new("spear_art"), Skill::new("axe_art"),
            Skill::new("staff_art"), Skill::new("body_art")],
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
                // Element skills gain their color's exp; martial arts
                // share one pool fed by clears of any color.
                let (exp_by_color, martial_exp) = (b.skill_exp, b.martial_exp);
                self.martial_exp += martial_exp;
                for s in &mut self.skills {
                    if let Some(c) = crate::skill_catalog::skill_def(&s.id)
                        .and_then(|d| d.element) {
                        s.gain(exp_by_color[c as usize]); } }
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
    /// Spend shared martial exp on a chosen weapon art. Cost is the
    /// exp needed for its next level; returns false if pool is short,
    /// skill is not martial, or already max level.
    pub fn upgrade_martial(&mut self, skill_id: &str) -> bool {
        let is_martial = crate::skill_catalog::skill_def(skill_id)
            .map_or(false, |d| d.weapon.is_some() && d.element.is_none());
        if !is_martial { return false; }
        let Some(s) = self.skills.iter_mut().find(|s| s.id == skill_id)
            else { return false };
        if s.level >= 9 { return false; }
        let cost = crate::skill::exp_for_next(s.level) - s.exp.min(crate::skill::exp_for_next(s.level));
        if self.martial_exp < cost { return false; }
        self.martial_exp -= cost; s.gain(cost); true }
    /// Unlock a skill-tree node. Martial nodes spend the shared exp
    /// pool; element nodes require owning the prerequisite skill at
    /// Lv2+ (roots free) and grant the node's skill.
    pub fn unlock_tree_node(&mut self, node_id: &str) -> bool {
        if self.unlocked_nodes.iter().any(|n| n == node_id) { return false; }
        let Some((tree, node)) = crate::skill_tree::find_node(node_id) else { return false };
        if let Some(pre) = node.prereq {
            let pre_ok = if tree.kind == crate::skill_tree::TreeKind::Martial {
                self.unlocked_nodes.iter().any(|n| n == pre)
                    || self.skills.iter().any(|s| s.id == pre)
            } else { // element: prerequisite skill itself at Lv2+
                self.skills.iter().any(|s| s.id == pre && s.level >= 2) };
            if !pre_ok { return false; } }
        if self.martial_exp < node.cost { return false; }
        self.martial_exp -= node.cost;
        self.unlocked_nodes.push(node_id.to_string());
        if let Some(skill) = node.skill_id {
            if !self.skills.iter().any(|s| s.id == skill) {
                self.skills.push(Skill::new(skill)); } }
        true }
    /// Merge two skills at their catalog merge threshold (weak Lv2+,
    /// element by tier) into the evolved skill.
    pub fn merge_skills(&mut self, a: &str, b: &str) -> Option<String> {
        let ready = [a, b].iter().all(|id| self.skills.iter()
            .find(|s| s.id == *id).map(|s| s.level >= crate::skill_catalog::skill_def(id)
                .map_or(4, |d| d.merge_threshold)).unwrap_or(false));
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
    #[test] fn starter_weak_three_choice() { let mut g = GameState::new_game(7);
        // No strong element skill owned; three weak offers queued.
        assert!(g.skills.iter().all(|s| crate::skill_catalog::skill_def(&s.id)
            .map_or(false, |d| d.weapon.is_some())));
        assert_eq!(g.progression.pending_choices.len(), 3);
        for offer in &g.progression.pending_choices {
            for id in offer { assert!(crate::skill_catalog::is_weak(id), "{id}"); } }
        for _ in 0..3 { assert!(g.choose_level_skill(0).is_some()); }
        assert_eq!(g.skills.iter().filter(|s| crate::skill_catalog::is_weak(&s.id)).count(), 3); }
    #[test] fn merge_needs_level() { let mut g = GameState::new_game(7);
        g.skills.push(Skill::new("lukewarm_touch"));
        g.skills.push(Skill::new("weight_feel"));
        assert!(g.merge_skills("lukewarm_touch", "weight_feel").is_none());
        for s in &mut g.skills { s.gain(50); } // weak threshold Lv2
        assert_eq!(g.merge_skills("lukewarm_touch", "weight_feel").as_deref(),
            Some("forge_heat")); }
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
    #[test] fn martial_pool_choose_upgrade() { let mut g = GameState::new_game(7);
        // All 8 martial arts owned at start, none elemental.
        for id in ["sword_art","bow_art","hammer_art","whip_art","spear_art","axe_art","staff_art","body_art"] {
            assert!(g.skills.iter().any(|s| s.id == id), "{id}"); }
        assert!(!g.upgrade_martial("sword_art")); // empty pool
        g.martial_exp = 100;
        assert!(g.upgrade_martial("bow_art")); // player chooses bow
        assert_eq!(g.skills.iter().find(|s| s.id=="bow_art").unwrap().level, 2);
        assert_eq!(g.skills.iter().find(|s| s.id=="sword_art").unwrap().level, 1);
        assert!(g.martial_exp < 100);
        assert!(!g.upgrade_martial("fireball")); } // element skill not martial
    #[test] fn skill_tree_unlocks() { let mut g = GameState::new_game(7);
        assert!(!g.unlock_tree_node("sword_combo")); // pool empty
        g.martial_exp = 200;
        assert!(g.unlock_tree_node("sword_combo")); // branch off sword root
        assert!(!g.unlock_tree_node("sword_combo")); // already unlocked
        assert!(g.unlock_tree_node("sword_mastery")); // prereq combo met
        assert!(!g.unlock_tree_node("bow_mastery")); // prereq rapid missing
        // Element tree: weak root first, then tier skills at prereq Lv2.
        assert!(!g.unlock_tree_node("fireball")); // weak root not owned
        g.skills.push(Skill::new("lukewarm_touch"));
        g.skills.iter_mut().find(|s| s.id=="lukewarm_touch").unwrap().gain(50);
        assert!(g.unlock_tree_node("fireball"));
        assert!(!g.unlock_tree_node("flame_arrow"));
        g.skills.iter_mut().find(|s| s.id=="fireball").unwrap().gain(50);
        assert!(g.unlock_tree_node("flame_arrow"));
        assert!(g.skills.iter().any(|s| s.id=="flame_arrow")); }
    #[test] fn save_roundtrip() { let g = GameState::new_game(7);
        let back = GameState::from_json(&g.to_json()).unwrap();
        assert_eq!(back.quests.len(), 3); assert_eq!(back.inventory.gold, 100); } }
