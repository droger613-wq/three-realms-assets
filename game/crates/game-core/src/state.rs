//! Integrated Phase 1 game state: village, gather, shop, battle,
//! guild board (chapter 1), merge, dialogue flags. Pure logic, no IO.
use crate::{
    battle::Battle,
    dialogue::Dialogue,
    dungeon::{Dungeon, DungeonEvent},
    evolution::{EvolutionTree, Recipe},
    gather::GatherField,
    inventory::Inventory,
    level::Progression,
    quest::{Quest, QuestKind},
    rng::Rng,
    shop::Shop,
    skill::Skill,
    skill_catalog::SKILL_RECIPES,
    world::Village,
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeStatus {
    Unlocked,
    Available,
    Locked,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GameState {
    pub village: Village,
    pub gather: GatherField,
    pub inventory: Inventory,
    pub shop: Shop,
    pub quests: Vec<Quest>,
    pub skills: Vec<Skill>,
    pub evolution: EvolutionTree,
    pub battle: Option<Battle>,
    pub dialogue: Option<Dialogue>,
    pub flags: Vec<String>,
    pub progression: Progression,
    pub dungeon: Option<Dungeon>,
    /// Shared martial exp pool from any-color orb clears; spend via
    /// `upgrade_martial` on a chosen weapon art.
    #[serde(default)]
    pub martial_exp: u32,
    #[serde(default)]
    pub unlocked_nodes: Vec<String>,
    /// The ONE weapon art specialized in (locked once chosen; body
    /// art is always kept alongside it). None until chosen.
    #[serde(default)]
    pub chosen_weapon_art: Option<String>,
    pub battle_from_dungeon: bool,
    pub departed: bool,
    pub rng: Rng,
}
impl GameState {
    pub fn new_game(seed: u64) -> Self {
        // Fixed starters: seven elemental initials + gymnastics.
        let rng = Rng::new(seed);
        let progression = Progression::default();
        Self {
            village: Village::miru(),
            gather: GatherField::starter(),
            inventory: Inventory {
                gold: 100,
                ..Default::default()
            },
            shop: Shop::default(),
            progression,
            dungeon: None,
            battle_from_dungeon: false,
            departed: false,
            martial_exp: 0,
            unlocked_nodes: vec![],
            chosen_weapon_art: None,
            rng,
            quests: vec![
                Quest::new("daily_gather_herb", QuestKind::Daily, 1),
                Quest::new("daily_calm_slime", QuestKind::Daily, 1),
                Quest::new("main_ch1_unregistered", QuestKind::Main, 3),
            ],
            // Seven fixed elemental initials + gymnastics (only martial).
            skills: crate::skill_catalog::INITIAL_SKILLS
                .iter()
                .map(|(_, id)| Skill::new(id))
                .chain([Skill::new("gymnastics")])
                .collect(),
            evolution: EvolutionTree {
                discovered: vec![],
                recipes: SKILL_RECIPES
                    .iter()
                    .map(|(a, b, r)| Recipe {
                        a: a.to_string(),
                        b: b.to_string(),
                        result: r.to_string(),
                    })
                    .collect(),
            },
            battle: None,
            dialogue: Some(Dialogue::lika_baru_intro()),
            flags: vec![],
        }
    }
    pub fn tick_village(&mut self, dt: f32) {
        let (x, z) = (self.village.player_x, self.village.player_z);
        for item in self.gather.tick(x, z, dt, 3.0, 20.0) {
            self.inventory.add(&item, 1);
            self.gain_exp(2, 1); // starter-village grinding always counts
        }
        self.shop.tick(&mut self.inventory, dt);
        // Daily gather quest auto-completes when objective met.
        if self.inventory.count("herb") >= 3 {
            if let Some(q) = self.quests.iter_mut().find(|q| q.id == "daily_gather_herb") {
                q.complete();
            }
        }
    }
    pub fn level(&self) -> u32 {
        self.progression.level
    }
    pub fn gain_exp(&mut self, base: u32, source_level: u32) -> u32 {
        let owned: Vec<String> = self.skills.iter().map(|s| s.id.clone()).collect();
        let mut rng = self.rng.clone();
        let gained = self
            .progression
            .gain_exp(base, source_level, &owned, &mut rng);
        self.rng = rng;
        gained
    }
    /// Take a pending level-up 1-of-3 skill choice.
    pub fn choose_level_skill(&mut self, idx: usize) -> Option<String> {
        let id = self.progression.choose(idx)?;
        if !self.skills.iter().any(|s| s.id == id) {
            self.skills.push(Skill::new(&id));
        }
        Some(id)
    }
    /// Leaving the starter village is always the player's choice, any time,
    /// at any level; returning is equally free. Nothing locks either way.
    pub fn leave_village(&mut self) {
        self.departed = true;
    }
    pub fn return_village(&mut self) {
        self.departed = false;
    }
    pub fn enter_dungeon(&mut self, floor: u32) {
        self.dungeon = Some(Dungeon::generate(floor, &mut self.rng));
    }
    /// Advance to the next dungeon room; encounters start orb battles.
    pub fn dungeon_advance(&mut self) -> Option<DungeonEvent> {
        let next = self.dungeon.as_ref()?.next_room()?;
        self.dungeon_move(next)
    }
    pub fn dungeon_move(&mut self, room: usize) -> Option<DungeonEvent> {
        let ev = self.dungeon.as_mut()?.move_to(room);
        if let DungeonEvent::Encounter { boss } = ev {
            let d = self.dungeon.as_ref().unwrap();
            let (count, hp) = if boss { (3, 160.0) } else { (4, 50.0) };
            let lvl = d.enemy_level(boss);
            let mut b = Battle::encounter(
                &mut self.rng,
                count,
                hp + lvl as f32 * 8.0,
                lvl,
                if boss { 150 } else { 45 },
                boss,
            );
            b.bonuses = crate::skill_tree::branch_bonus(&self.unlocked_nodes);
            self.battle = Some(b);
            self.battle_from_dungeon = true;
        }
        Some(ev)
    }
    pub fn open_treasure(&mut self) -> Option<(u32, &'static str)> {
        let mut rng = self.rng.clone();
        let loot = self.dungeon.as_mut()?.open_treasure(&mut rng);
        self.rng = rng;
        if let Some((gold, item)) = loot {
            self.inventory.gold += gold;
            self.inventory.add(item, 2);
        }
        loot
    }
    /// Retreat to the village: always allowed, keeps loot and exp.
    pub fn retreat_dungeon(&mut self) {
        self.dungeon = None;
        self.battle = None;
        self.battle_from_dungeon = false;
        self.return_village();
    }
    pub fn accept_quest(&mut self, id: &str) -> bool {
        let ok = self
            .quests
            .iter_mut()
            .find(|q| q.id == id)
            .map(|q| q.accept())
            .unwrap_or(false);
        if ok && id == "main_ch1_unregistered" {
            self.start_battle();
        }
        ok
    }
    pub fn start_battle(&mut self) {
        let mut b = Battle::chapter1(&mut self.rng);
        b.bonuses = crate::skill_tree::branch_bonus(&self.unlocked_nodes);
        self.battle = Some(b);
    }
    pub fn tick_battle(&mut self, dt: f32) {
        if let Some(b) = &mut self.battle {
            b.tick(dt);
            if b.finished && b.won {
                // Element skills gain their color's exp; martial arts
                // share one pool fed by clears of any color.
                let (exp_by_color, martial_exp) = (b.skill_exp, b.martial_exp);
                self.martial_exp += martial_exp;
                for s in &mut self.skills {
                    if let Some(c) = crate::skill_catalog::skill_def(&s.id).and_then(|d| d.element)
                    {
                        s.gain(exp_by_color[c as usize]);
                    }
                }
                let (reward, src, boss) = (b.reward_exp, b.source_level, b.boss);
                self.gain_exp(reward, src);
                if self.battle_from_dungeon {
                    if let Some(d) = &mut self.dungeon {
                        d.mark_cleared();
                    }
                    if boss {
                        self.inventory.gold += 200;
                        if !self.flags.contains(&"dungeon_boss_cleared".into()) {
                            self.flags.push("dungeon_boss_cleared".into());
                        }
                    }
                } else {
                    if let Some(q) = self
                        .quests
                        .iter_mut()
                        .find(|q| q.id == "main_ch1_unregistered")
                    {
                        q.complete();
                    }
                    if !self.flags.contains(&"ch1_cleared".into()) {
                        self.flags.push("ch1_cleared".into());
                        self.dialogue = Some(Dialogue::hotspring_event());
                    }
                }
                self.battle = None;
                self.battle_from_dungeon = false;
            }
        }
    }
    /// Spend shared martial exp on a chosen weapon art. Cost is the
    /// exp needed for its next level; returns false if pool is short,
    /// skill is not martial, or already max level.
    pub fn upgrade_martial(&mut self, skill_id: &str) -> bool {
        // Only gymnastics, body art, and the chosen weapon art train.
        let allowed = skill_id == "gymnastics"
            || skill_id == "body_art"
            || self.chosen_weapon_art.as_deref() == Some(skill_id);
        if !allowed {
            return false;
        }
        let Some(s) = self.skills.iter_mut().find(|s| s.id == skill_id) else {
            return false;
        };
        if s.level >= 9 {
            return false;
        }
        let cost =
            crate::skill::exp_for_next(s.level) - s.exp.min(crate::skill::exp_for_next(s.level));
        if self.martial_exp < cost {
            return false;
        }
        self.martial_exp -= cost;
        s.gain(cost);
        true
    }
    fn skill_level(&self, id: &str) -> u8 {
        self.skills
            .iter()
            .find(|s| s.id == id)
            .map_or(0, |s| s.level)
    }
    fn grant(&mut self, id: &str) -> bool {
        if self.skills.iter().any(|s| s.id == id) {
            return false;
        }
        self.skills.push(Skill::new(id));
        true
    }
    /// Evolve one step along an element chain: grants the next skill,
    /// KEEPS every earlier ability. Previous stage must reach Lv2/4/6/8.
    pub fn evolve_element(&mut self, element: crate::orb::OrbColor) -> Option<String> {
        let chain = crate::skill_catalog::evolution_chain(element);
        let stage = chain
            .iter()
            .position(|id| !self.skills.iter().any(|s| s.id == *id))?;
        if stage == 0 {
            return None;
        }
        if self.skill_level(chain[stage - 1]) < (stage as u8) * 2 {
            return None;
        }
        self.grant(chain[stage]);
        Some(chain[stage].to_string())
    }
    /// Gymnastics Lv3+ evolves into body art (gymnastics kept).
    pub fn evolve_martial(&mut self) -> bool {
        self.skill_level("gymnastics") >= 3 && self.grant("body_art")
    }
    /// Body art Lv3+ may specialize in exactly ONE weapon art.
    /// Locked once chosen: no reselect (keeps the choice meaningful);
    /// body art is retained alongside the weapon art.
    pub fn choose_weapon_art(&mut self, skill_id: &str) -> bool {
        if self.chosen_weapon_art.is_some()
            || self.skill_level("body_art") < 3
            || !crate::skill_catalog::WEAPON_ARTS.contains(&skill_id)
        {
            return false;
        }
        self.chosen_weapon_art = Some(skill_id.to_string());
        self.grant(skill_id);
        true
    }
    /// Unlock a skill-tree node. Martial nodes spend the shared exp
    /// pool; element nodes require owning the prerequisite skill at
    /// Lv2+ (roots free) and grant the node's skill.
    pub fn unlock_tree_node(&mut self, node_id: &str) -> bool {
        if self.unlocked_nodes.iter().any(|n| n == node_id) {
            return false;
        }
        let Some((tree, node)) = crate::skill_tree::find_node(node_id) else {
            return false;
        };
        if tree.kind == crate::skill_tree::TreeKind::Martial && tree.id != "tree_body" {
            let art = tree.id.trim_start_matches("tree_");
            if self.chosen_weapon_art.as_deref() != Some(&format!("{art}_art")) {
                return false;
            }
        }
        if let Some(pre) = node.prereq {
            let pre_ok = if tree.kind == crate::skill_tree::TreeKind::Martial {
                self.unlocked_nodes.iter().any(|n| n == pre)
                    || self.skills.iter().any(|s| s.id == pre)
            } else {
                // element: prerequisite skill itself at Lv2+
                self.skills.iter().any(|s| s.id == pre && s.level >= 2)
            };
            if !pre_ok {
                return false;
            }
        }
        if self.martial_exp < node.cost {
            return false;
        }
        self.martial_exp -= node.cost;
        self.unlocked_nodes.push(node_id.to_string());
        let bonus = crate::skill_tree::branch_bonus(&self.unlocked_nodes);
        if let Some(b) = &mut self.battle {
            b.bonuses = bonus;
        }
        if let Some(skill) = node.skill_id {
            if !self.skills.iter().any(|s| s.id == skill) {
                self.skills.push(Skill::new(skill));
            }
        }
        true
    }

    /// Next evolution step per element for UI: (element, from, to,
    /// required level of `from`, ready). Elements at chain end omitted.
    pub fn evolution_offers(
        &self,
    ) -> Vec<(crate::orb::OrbColor, &'static str, &'static str, u8, bool)> {
        crate::orb::OrbColor::ALL
            .iter()
            .filter_map(|e| {
                let chain = crate::skill_catalog::evolution_chain(*e);
                let stage = chain
                    .iter()
                    .position(|id| !self.skills.iter().any(|s| s.id == *id))?;
                if stage == 0 {
                    return None;
                }
                let need = (stage as u8) * 2;
                Some((
                    *e,
                    chain[stage - 1],
                    chain[stage],
                    need,
                    self.skill_level(chain[stage - 1]) >= need,
                ))
            })
            .collect()
    }
    pub fn can_evolve_martial(&self) -> bool {
        self.skill_level("gymnastics") >= 3 && !self.skills.iter().any(|s| s.id == "body_art")
    }
    pub fn can_choose_weapon(&self) -> bool {
        self.chosen_weapon_art.is_none() && self.skill_level("body_art") >= 3
    }
    pub fn skill_level_of(&self, id: &str) -> u8 {
        self.skill_level(id)
    }
    /// Node state for UI without mutating: unlocked / available /
    /// locked (prereq, specialization, or martial exp short).
    pub fn node_status(&self, node_id: &str) -> NodeStatus {
        if self.unlocked_nodes.iter().any(|n| n == node_id) {
            return NodeStatus::Unlocked;
        }
        let Some((tree, node)) = crate::skill_tree::find_node(node_id) else {
            return NodeStatus::Locked;
        };
        if tree.kind == crate::skill_tree::TreeKind::Martial && tree.id != "tree_body" {
            let art = tree.id.trim_start_matches("tree_");
            if self.chosen_weapon_art.as_deref() != Some(&format!("{art}_art")) {
                return NodeStatus::Locked;
            }
        }
        if let Some(pre) = node.prereq {
            let pre_ok = if tree.kind == crate::skill_tree::TreeKind::Martial {
                self.unlocked_nodes.iter().any(|n| n == pre)
                    || self.skills.iter().any(|s| s.id == pre)
            } else {
                self.skills.iter().any(|s| s.id == pre && s.level >= 2)
            };
            if !pre_ok {
                return NodeStatus::Locked;
            }
        }
        if self.martial_exp < node.cost {
            return NodeStatus::Locked;
        }
        NodeStatus::Available
    }
    /// Merge two skills at their catalog merge threshold (weak Lv2+,
    /// element by tier) into the evolved skill.
    pub fn merge_skills(&mut self, a: &str, b: &str) -> Option<String> {
        let ready = [a, b].iter().all(|id| {
            self.skills
                .iter()
                .find(|s| s.id == *id)
                .map(|s| {
                    s.level >= crate::skill_catalog::skill_def(id).map_or(4, |d| d.merge_threshold)
                })
                .unwrap_or(false)
        });
        if !ready {
            return None;
        }
        let result = self.evolution.merge(a, b)?;
        if !self.skills.iter().any(|s| s.id == result) {
            self.skills.push(Skill::new(&result));
        }
        Some(result)
    }
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).expect("state serialize")
    }
    pub fn from_json(s: &str) -> Result<Self, String> {
        serde_json::from_str(s).map_err(|e| e.to_string())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn chapter1_flow() {
        let mut g = GameState::new_game(7);
        assert!(g.accept_quest("main_ch1_unregistered"));
        assert!(g.battle.is_some());
        for _ in 0..3000 {
            g.tick_battle(0.1);
            if g.battle.is_none() {
                break;
            }
        }
        assert!(g.flags.contains(&"ch1_cleared".to_string()));
        assert_eq!(g.dialogue.as_ref().unwrap().id, "hotspring");
    }
    #[test]
    fn starter_fixed_initials() {
        let g = GameState::new_game(7);
        let ids: Vec<_> = g.skills.iter().map(|s| s.id.as_str()).collect();
        assert_eq!(
            ids,
            [
                "temperature_control",
                "water_storage",
                "packing_knot",
                "pottery",
                "swift_walk",
                "keen_senses",
                "puppet_play",
                "gymnastics"
            ]
        );
        assert!(g.progression.pending_choices.is_empty());
        assert!(g.chosen_weapon_art.is_none());
    }
    #[test]
    fn evolution_keeps_initial() {
        let mut g = GameState::new_game(7);
        use crate::orb::OrbColor;
        assert!(g.evolve_element(OrbColor::Fire).is_none()); // Lv1 too low
        g.skills
            .iter_mut()
            .find(|s| s.id == "temperature_control")
            .unwrap()
            .gain(50);
        assert_eq!(
            g.evolve_element(OrbColor::Fire).as_deref(),
            Some("fireball")
        );
        // Initial ability retained alongside the evolved skill.
        assert!(g.skills.iter().any(|s| s.id == "temperature_control"));
        assert!(g.skills.iter().any(|s| s.id == "fireball"));
    }
    #[test]
    fn merge_needs_level() {
        let mut g = GameState::new_game(7);
        g.skills.push(Skill::new("lukewarm_touch"));
        g.skills.push(Skill::new("weight_feel"));
        assert!(g.merge_skills("lukewarm_touch", "weight_feel").is_none());
        for s in &mut g.skills {
            s.gain(50);
        } // weak threshold Lv2
        assert_eq!(
            g.merge_skills("lukewarm_touch", "weight_feel").as_deref(),
            Some("forge_heat")
        );
    }
    #[test]
    fn dungeon_flow_and_retreat() {
        let mut g = GameState::new_game(7);
        g.enter_dungeon(1);
        assert!(g.dungeon.is_some());
        let ev = g.dungeon_advance().unwrap();
        assert!(matches!(ev, DungeonEvent::Encounter { boss: false }));
        assert!(g.battle.is_some() && g.battle_from_dungeon);
        for _ in 0..6000 {
            g.tick_battle(0.1);
            if g.battle.is_none() {
                break;
            }
        }
        assert!(g.level() >= 2, "dungeon exp levels the player");
        assert!(!g.progression.pending_choices.is_empty());
        let before = g.skills.len();
        assert!(g.choose_level_skill(0).is_some());
        assert_eq!(g.skills.len(), before + 1);
        g.retreat_dungeon();
        assert!(g.dungeon.is_none() && !g.departed);
    }
    #[test]
    fn leave_village_anytime() {
        let mut g = GameState::new_game(7);
        g.leave_village();
        assert!(g.departed);
        g.return_village();
        assert!(!g.departed);
    }
    #[test]
    fn martial_gymnastics_body_one_weapon() {
        let mut g = GameState::new_game(7);
        // Only gymnastics at start; no weapon art yet.
        assert!(!g.skills.iter().any(|s| s.id == "sword_art"));
        assert!(!g.evolve_martial()); // gymnastics Lv1
        assert!(!g.choose_weapon_art("sword_art")); // no body art
        g.martial_exp = 500;
        assert!(g.upgrade_martial("gymnastics"));
        assert!(g.upgrade_martial("gymnastics")); // Lv3
        assert!(!g.upgrade_martial("sword_art")); // not chosen/owned
        assert!(g.evolve_martial()); // -> body art, gymnastics kept
        assert!(g.skills.iter().any(|s| s.id == "gymnastics"));
        assert!(!g.choose_weapon_art("sword_art")); // body Lv1 < 3
        assert!(g.upgrade_martial("body_art"));
        assert!(g.upgrade_martial("body_art")); // body Lv3
        assert!(g.choose_weapon_art("sword_art")); // specialize sword
        assert!(!g.choose_weapon_art("bow_art")); // locked, one only
        assert!(g.upgrade_martial("sword_art"));
        assert!(!g.upgrade_martial("bow_art"));
        assert!(!g.upgrade_martial("fireball"));
    }
    #[test]
    fn skill_tree_unlocks() {
        let mut g = GameState::new_game(7);
        g.martial_exp = 500;
        assert!(!g.unlock_tree_node("sword_combo")); // not specialized
                                                     // Element tree root is the fixed initial, owned from start.
        assert!(g.unlock_tree_node("temperature_control"));
        assert!(!g.unlock_tree_node("fireball")); // root Lv1 < 2
        g.skills
            .iter_mut()
            .find(|s| s.id == "temperature_control")
            .unwrap()
            .gain(50);
        assert!(g.unlock_tree_node("fireball"));
        assert!(g.skills.iter().any(|s| s.id == "temperature_control")); // kept
                                                                         // Martial path: gymnastics -> body -> one weapon tree.
        for _ in 0..2 {
            assert!(g.upgrade_martial("gymnastics"));
        }
        assert!(g.evolve_martial());
        for _ in 0..2 {
            assert!(g.upgrade_martial("body_art"));
        }
        assert!(g.choose_weapon_art("sword_art"));
        assert!(g.unlock_tree_node("sword_combo"));
        assert!(!g.unlock_tree_node("sword_combo")); // already
        assert!(g.unlock_tree_node("sword_mastery"));
        assert!(!g.unlock_tree_node("bow_rapid"));
    } // other weapon locked
    #[test]
    fn ui_queries_evolution_and_nodes() {
        let mut g = GameState::new_game(7);
        let offers = g.evolution_offers();
        assert_eq!(offers.len(), 7);
        assert!(offers.iter().all(|o| !o.4 && o.3 == 2)); // Lv1 initials
        g.skills
            .iter_mut()
            .find(|s| s.id == "temperature_control")
            .unwrap()
            .gain(50);
        let fire = g
            .evolution_offers()
            .into_iter()
            .find(|o| o.0 == crate::orb::OrbColor::Fire)
            .unwrap();
        assert_eq!(
            (fire.1, fire.2, fire.4),
            ("temperature_control", "fireball", true)
        );
        assert_eq!(g.node_status("temperature_control"), NodeStatus::Available);
        assert_eq!(g.node_status("fireball"), NodeStatus::Available);
        assert_eq!(g.node_status("flame_arrow"), NodeStatus::Locked);
        assert_eq!(g.node_status("sword_combo"), NodeStatus::Locked);
        assert!(g.unlock_tree_node("temperature_control"));
        assert_eq!(g.node_status("temperature_control"), NodeStatus::Unlocked);
        assert!(!g.can_evolve_martial() && !g.can_choose_weapon());
        // Battle snapshot carries branch bonuses.
        g.martial_exp = 500;
        for _ in 0..2 {
            assert!(g.upgrade_martial("gymnastics"));
        }
        assert!(g.can_evolve_martial() && g.evolve_martial());
        for _ in 0..2 {
            assert!(g.upgrade_martial("body_art"));
        }
        assert!(g.can_choose_weapon() && g.choose_weapon_art("sword_art"));
        assert!(g.unlock_tree_node("sword_combo"));
        g.start_battle();
        assert!(g.battle.as_ref().unwrap().bonuses.skill_damage_mult > 1.0);
    }
    #[test]
    fn save_roundtrip() {
        let g = GameState::new_game(7);
        let back = GameState::from_json(&g.to_json()).unwrap();
        assert_eq!(back.quests.len(), 3);
        assert_eq!(back.inventory.gold, 100);
    }
}
