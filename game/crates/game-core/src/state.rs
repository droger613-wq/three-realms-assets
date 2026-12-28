//! Integrated Phase 1 game state: village, gather, shop, battle,
//! guild board (chapter 1), merge, dialogue flags. Pure logic, no IO.
use crate::{
    armory::Armory,
    battle::{best_skills, Battle, EncounterDef, Loadout},
    dialogue::Dialogue,
    dungeon::{Dungeon, DungeonEvent},
    evolution::{EvolutionTree, Recipe},
    gather::GatherField,
    harvest::{Area, Harvest, HarvestReport},
    inventory::Inventory,
    level::Progression,
    quest::{Quest, QuestKind},
    rng::Rng,
    shop::Shop,
    skill::Skill,
    skill_catalog::SKILL_RECIPES,
    story::{for_errand, Fight, Ground, Story, ERRAND_NEED, MAIN_QUEST},
    town::Town,
    weapon::WeaponKind,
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
    /// Chosen by the player; empty until then.
    #[serde(default)]
    pub player_name: String,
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
    #[serde(default)]
    pub armory: Armory,
    pub battle_from_dungeon: bool,
    pub departed: bool,
    pub rng: Rng,
    /// Rested at the tavern, hot spring, restaurant or a dungeon rest room.
    #[serde(default)]
    pub rested: bool,
    /// Deepest dungeon floor the player may enter.
    #[serde(default = "first_floor")]
    pub max_floor: u32,
    #[serde(default)]
    pub last_outcome: Option<Outcome>,
    #[serde(default)]
    pub harvest: Option<Harvest>,
    /// Result of the run that just ended, until the player has seen it.
    #[serde(default)]
    pub harvest_report: Option<HarvestReport>,
    /// Harvest areas beyond the first that are open.
    #[serde(default)]
    pub areas_opened: usize,
    #[serde(default)]
    pub town: Town,
    /// The player is looking after the settlement.
    #[serde(default)]
    pub in_town: bool,
    #[serde(default)]
    pub story: Story,
}
fn first_floor() -> u32 {
    1
}

/// Price of a meal at the restaurant.
pub const MEAL_PRICE: u32 = 10;

/// What visiting a village place opens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Visit {
    Guild,
    Shop,
    Smithy,
    Dungeon,
    Harvest,
    Town,
    /// The three ways the story can end.
    Endings,
    /// Now rested (the next battle starts with a shield).
    Rested,
    NotEnoughGold,
    /// Opens later in the story.
    Closed,
    /// The story went on.
    Story,
    /// Just a view to enjoy; the client shows `visit.<interact>`.
    Scenery,
}

/// How the last battle ended, so the client can tell the player.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Outcome {
    Won,
    /// Companions carried the player home; orb exp is kept.
    CarriedHome,
}

impl GameState {
    /// Free play with everything open; `new_story` starts chapter 1.
    pub fn new_game(seed: u64) -> Self {
        // Fixed starters: seven elemental initials + gymnastics.
        let rng = Rng::new(seed);
        let progression = Progression::default();
        Self {
            player_name: String::new(),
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
            armory: Armory::default(),
            rng,
            quests: vec![
                Quest::new("daily_gather_herb", QuestKind::Daily, 1),
                Quest::new("daily_calm_slime", QuestKind::Daily, 1),
                Quest::new(MAIN_QUEST, QuestKind::Main, 3),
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
            dialogue: None,
            flags: vec![],
            rested: false,
            max_floor: 1,
            last_outcome: None,
            harvest: None,
            harvest_report: None,
            areas_opened: 0,
            town: Town::default(),
            in_town: false,
            story: Story::default(),
        }
    }
    pub fn tick_village(&mut self, dt: f32) {
        self.shop.tick(&mut self.inventory, dt);
        // Gathering needs the player in the village.
        if self.battle.is_some() || self.dungeon.is_some() || self.harvest.is_some() || self.in_town
        {
            return;
        }
        self.story_walk();
        if self.story.in_forest() {
            return;
        }
        // The nodes stand in the village; the den has only the woods.
        let (x, z) = match self.story.ground() {
            Ground::Village => (self.village.player_x, self.village.player_z),
            _ => (f32::MAX, f32::MAX),
        };
        for item in self.gather.tick(x, z, dt, 3.0, 20.0) {
            self.inventory.add(&item, 1);
            self.gain_exp(2, 1); // starter-village grinding always counts
        }
        // Daily gather quest auto-completes when objective met.
        if self.inventory.count("herb") >= 3 {
            if let Some(q) = self.quests.iter_mut().find(|q| q.id == "daily_gather_herb") {
                q.complete();
            }
        }
    }
    /// The settlement keeps working whatever the player is doing.
    pub fn tick_town(&mut self, dt: f32) {
        self.town.tick(dt * self.story.home_pace(), &mut self.rng);
        self.check_raised();
    }
    pub fn area_open(&self, area: Area) -> bool {
        area as usize <= self.areas_opened
    }
    pub fn start_harvest(&mut self, area: Area) -> bool {
        if !self.area_open(area) || self.battle.is_some() || self.dungeon.is_some() {
            return false;
        }
        self.in_town = false;
        let player = self.loadout();
        let mut run = Harvest::new(area, &player, &mut self.rng);
        if self.story.on_errand() {
            for _ in 0..ERRAND_NEED {
                run.errand
                    .extend(self.story.errand().iter().map(|i| i.to_string()));
            }
            for item in self.story.errand().iter().copied() {
                for _ in 0..self.inventory.count(item) {
                    if let Some(i) = run.errand.iter().position(|e| e == item) {
                        run.errand.remove(i);
                    }
                }
            }
        }
        self.ready_run(&mut run);
        self.harvest = Some(run);
        self.rested = false;
        true
    }
    pub fn tick_harvest(&mut self, dt: f32, dx: f32, dz: f32) {
        let Some(run) = &mut self.harvest else { return };
        run.tick(dt, dx, dz, &mut self.rng);
        if run.finished {
            self.end_harvest();
        }
    }
    /// Go home, on the bell or earlier: the bag and the practice are kept.
    pub fn end_harvest(&mut self) {
        let Some(mut run) = self.harvest.take() else {
            return;
        };
        run.finish();
        if self.story.beast_brings_gifts() && run.report.kills > 0 && self.rng.below(100) < 40 {
            run.report.gift = true;
            for (item, n) in [(run.area.specialty(), 4), ("ore_copper", 1)] {
                *run.report.items.entry(item.into()).or_default() += n;
            }
        }
        if let Some(form) = self.story.form() {
            for (item, n) in &mut run.report.items {
                if !for_errand(item) {
                    *n = form.gathered(*n);
                }
            }
        }
        self.friends_gather(&mut run);
        for (item, n) in &run.report.items {
            self.inventory.add(item, *n);
        }
        self.martial_exp += run.report.kills / 4;
        for s in &mut self.skills {
            // Only the skill that was really cast gets better.
            let cast = run
                .skills
                .iter()
                .position(|e| e.as_ref().is_some_and(|e| e.id == s.id));
            if let Some(i) = cast {
                s.gain(run.casts[i] / 6);
            }
        }
        let exp = run.report.kills / 3 + run.report.grass / 20;
        if exp > 0 {
            self.gain_exp(exp, run.area.level());
        }
        let next = run.area as usize + 1;
        if run.report.full_time && next < Area::ALL.len() && next > self.areas_opened {
            self.areas_opened = next;
            run.report.opened = true;
        }
        self.harvest_report = Some(run.report);
        self.check_errand();
    }
    /// What the last bag is worth in the shop.
    pub fn haul_value(&self) -> u32 {
        let items = self.harvest_report.iter().flat_map(|r| &r.items);
        items
            .filter(|(i, _)| !for_errand(i))
            .map(|(i, n)| self.shop.prices.get(i).copied().unwrap_or(1) * n)
            .sum()
    }
    /// Sell the whole last bag instead of keeping it.
    pub fn sell_haul(&mut self) -> u32 {
        let Some(report) = self.harvest_report.take() else {
            return 0;
        };
        report
            .items
            .iter()
            .filter(|(i, _)| !for_errand(i))
            .map(|(i, n)| self.shop.sell(&mut self.inventory, i, *n))
            .sum()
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
    /// Use a village place (`Place::interact`).
    pub fn visit(&mut self, interact: &str) -> Visit {
        match interact {
            "craft" if !self.story.smithy_open() => Visit::Closed,
            "farm" if !self.story.town_open() => Visit::Closed,
            "quest_board" => Visit::Guild,
            "endings" if self.story.endings_open() => Visit::Endings,
            "endings" => Visit::Closed,
            "shop" => Visit::Shop,
            "craft" => Visit::Smithy,
            "dungeon" => Visit::Dungeon,
            "walk" => Visit::Harvest,
            "farm" => Visit::Town,
            "eat" if self.inventory.gold < MEAL_PRICE => Visit::NotEnoughGold,
            "rest" | "hotspring" | "eat" => {
                if interact == "eat" {
                    self.inventory.gold -= MEAL_PRICE;
                }
                self.rested = true;
                if interact == "rest" {
                    self.sleep_well();
                }
                if self.story_visit(interact) {
                    Visit::Story
                } else {
                    Visit::Rested
                }
            }
            _ => Visit::Scenery,
        }
    }
    pub fn talk_to(&mut self, npc: &str) {
        self.dialogue = Some(Dialogue::chat(
            npc,
            self.flags.iter().any(|f| f == "ch1_cleared"),
        ));
    }
    pub fn enter_dungeon(&mut self, floor: u32) {
        let floor = floor.clamp(1, self.max_floor);
        self.leave_village();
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
            let def = EncounterDef::dungeon(d.floor, d.enemy_level(boss), boss);
            let player = self.loadout();
            let mut b = Battle::new(&mut self.rng, def, &player);
            self.story.guard_with_plate(&mut b);
            self.story.ring_and_glow(&mut b);
            self.story.wrap_up_warm(&mut b);
            self.rested = false;
            self.battle = Some(b);
            self.battle_from_dungeon = true;
        }
        if ev == DungeonEvent::Rest {
            self.rested = true;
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
    /// Retreat to the village from a battle or dungeon: always allowed,
    /// keeps loot and exp.
    pub fn retreat(&mut self) {
        if let Some(b) = self.battle.take() {
            self.bank_orb_exp(&b);
        }
        self.story.fighting = false;
        self.go_home();
    }
    fn go_home(&mut self) {
        self.dungeon = None;
        self.battle_from_dungeon = false;
        // The story waits: an unfinished main quest goes back on the board.
        for q in &mut self.quests {
            if q.kind == QuestKind::Main {
                q.abandon();
            }
        }
        self.return_village();
    }
    pub fn accept_quest(&mut self, id: &str) -> bool {
        // The story decides when the night battle comes.
        if id == MAIN_QUEST && self.story.active() {
            return false;
        }
        let ok = self
            .quests
            .iter_mut()
            .find(|q| q.id == id)
            .map(|q| q.accept())
            .unwrap_or(false);
        if ok && id == MAIN_QUEST {
            self.start_battle();
        }
        ok
    }
    pub fn start_battle(&mut self) {
        self.start_encounter(EncounterDef::CHAPTER1);
    }
    pub(crate) fn start_encounter(&mut self, def: EncounterDef) {
        let player = self.loadout();
        let mut b = Battle::new(&mut self.rng, def, &player);
        self.story.guard_with_plate(&mut b);
        self.story.ring_and_glow(&mut b);
        self.story.wrap_up_warm(&mut b);
        self.rested = false;
        self.battle = Some(b);
    }
    /// Weapon of the art specialized in.
    pub fn specialty(&self) -> Option<WeaponKind> {
        crate::skill_catalog::skill_def(self.chosen_weapon_art.as_deref()?)?.weapon
    }
    /// Skills, weapon and stats the player takes into battle.
    pub fn loadout(&self) -> Loadout {
        let make = self.armory.in_hand;
        let mastered = self.specialty() == Some(make.kind);
        let art = self.chosen_weapon_art.as_deref().filter(|_| mastered);
        let mut stats = self.progression.stats();
        stats.attack *= self.armory.attack_mult();
        self.armory.armor.protect(&mut stats);
        let form = self.story.form();
        let mut bonuses = crate::skill_tree::branch_bonus(&self.unlocked_nodes);
        if let Some(form) = form {
            form.shape(&mut stats);
            form.teach(&mut bonuses);
        }
        self.story.grow(&mut stats);
        Loadout {
            form,
            mending: self.story.mending(),
            skills: best_skills(&self.skills),
            weapon: make.kind,
            boost: make.boost(),
            weapon_level: self.skill_level("body_art") + art.map_or(0, |a| self.skill_level(a)),
            stats,
            rested: self.rested,
            bonuses,
        }
    }
    pub fn tick_battle(&mut self, dt: f32) {
        let Some(b) = &mut self.battle else {
            return;
        };
        b.tick(dt);
        if !b.finished {
            return;
        }
        let Some(b) = self.battle.take() else {
            return;
        };
        self.bank_orb_exp(&b);
        let from_dungeon = std::mem::take(&mut self.battle_from_dungeon);
        if b.won {
            self.last_outcome = Some(Outcome::Won);
            self.win_battle(&b, from_dungeon);
        } else {
            self.last_outcome = Some(Outcome::CarriedHome);
            if self.story.fighting {
                self.story_fight_lost();
            }
            self.go_home();
        }
    }
    /// Element skills gain their colour's exp; martial arts share one pool.
    /// Banked on every way out of a battle, so practice is never wasted.
    fn bank_orb_exp(&mut self, b: &Battle) {
        self.martial_exp += b.martial_exp;
        for s in &mut self.skills {
            if let Some(c) = crate::skill_catalog::skill_def(&s.id).and_then(|d| d.element) {
                s.gain(b.skill_exp[c as usize]);
            }
        }
    }
    fn win_battle(&mut self, b: &Battle, from_dungeon: bool) {
        self.gain_exp(self.story.sweeten(b.reward_exp), b.source_level);
        self.complete_quest("daily_calm_slime");
        if from_dungeon {
            if let Some(d) = &mut self.dungeon {
                d.mark_cleared();
                if b.boss {
                    self.max_floor = self.max_floor.max(d.floor + 1);
                }
            }
            if b.boss {
                self.inventory.gold += 200;
                self.set_flag("dungeon_boss_cleared");
            }
        } else if let Some(fight) = self.story.fight() {
            if fight == Fight::Night {
                self.complete_quest(MAIN_QUEST);
                self.set_flag("ch1_cleared");
            }
            self.story_fight_won();
        } else {
            self.complete_quest(MAIN_QUEST);
            if self.set_flag("ch1_cleared") {
                self.dialogue = Some(Dialogue::hotspring_event());
            }
        }
    }
    fn complete_quest(&mut self, id: &str) {
        if let Some(q) = self.quests.iter_mut().find(|q| q.id == id) {
            q.complete();
        }
    }
    /// Returns true the first time a flag is set.
    fn set_flag(&mut self, flag: &str) -> bool {
        if self.flags.iter().any(|f| f == flag) {
            return false;
        }
        self.flags.push(flag.into());
        true
    }
    /// Guild counter: hand in finished quests, pick up the daily ones.
    /// Returns gold received.
    pub fn visit_guild(&mut self) -> u32 {
        let mut gold = 0;
        for q in &mut self.quests {
            if q.turn_in() {
                gold += if q.kind == QuestKind::Main { 100 } else { 30 };
            } else if q.kind == QuestKind::Daily {
                q.accept();
            }
        }
        self.inventory.gold += gold;
        gold
    }
    /// Recipes whose two skills are both owned and whose result is new:
    /// (a, b, result, both trained enough).
    pub fn merge_offers(&self) -> Vec<(String, String, String, bool)> {
        self.evolution
            .recipes
            .iter()
            .filter(|r| {
                self.skill_level(&r.a) > 0
                    && self.skill_level(&r.b) > 0
                    && self.skill_level(&r.result) == 0
            })
            .map(|r| {
                let ready = self.merge_ready(&r.a) && self.merge_ready(&r.b);
                (r.a.clone(), r.b.clone(), r.result.clone(), ready)
            })
            .collect()
    }
    fn merge_ready(&self, id: &str) -> bool {
        let need = crate::skill_catalog::skill_def(id).map_or(4, |d| d.merge_threshold);
        self.skill_level(id) >= need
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
    pub(crate) fn grant(&mut self, id: &str) -> bool {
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
        self.receive_specialty();
        self.grant(skill_id);
        true
    }
    /// The art comes with its weapon, taken in hand.
    pub fn receive_specialty(&mut self) {
        if let Some(kind) = self.specialty() {
            self.armory.receive_kind(kind);
        }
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
        let ready = self.merge_ready(a) && self.merge_ready(b);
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
#[path = "state_tests.rs"]
pub(crate) mod tests;
