//! The opening and chapter 1 of the human story as data: the order of events, who speaks in
//! which scene, and where the people stand. The texts are in the language
//! files under `ch1.<scene>.<line>`; what a choice changes is in `choose`.
//!
//! No choice is wrong, fails or skips a part of the story. Losing a story
//! fight only means trying again against tired opponents.
use crate::{
    armory::{Refusal, FOR_SALE},
    battle::EncounterDef,
    dialogue::{Dialogue, Line},
    skill::Skill,
    state::GameState,
    town::Kind,
    weapon::WeaponKind,
    world::{Npc, Village, WELL},
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fight {
    Wolf,
    Night,
}
/// Something the player does in the world before the story goes on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Goal {
    /// Come close to (x, z).
    Near(f32, f32),
    /// Bring home the filter materials.
    Errand,
    /// Use a village place (`Place::interact`).
    Visit(&'static str),
    /// Enter the settlement.
    Town,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Step {
    Say,
    Fight(Fight),
    Goal(Goal),
    /// One question; every answer has its own scene.
    Pick,
    /// Questions that can all be asked; the last option moves on.
    Ask,
    /// The player names the settlement.
    Name,
    /// Three ways into the world. Only the first can be taken so far; the
    /// others say something and leave the choice open.
    Door,
}

/// The chapter in order. Saves remember the name of the step: when one is
/// renamed or removed, `Story::repair` finds the way back into the chapter.
const STEPS: &[(&str, Step)] = &[
    ("temple", Step::Say),
    ("door", Step::Door),
    ("wake", Step::Say),
    ("voice", Step::Goal(Goal::Near(LIKA_HIDES.0, LIKA_HIDES.1))),
    ("lika", Step::Say),
    ("wolf", Step::Pick),
    ("wolf_fight", Step::Fight(Fight::Wolf)),
    ("wolf_after", Step::Say),
    ("gate", Step::Say),
    ("gather", Step::Goal(Goal::Errand)),
    ("well", Step::Goal(Goal::Near(WELL.0, WELL.1))),
    ("filter", Step::Say),
    ("slimes", Step::Say),
    ("water", Step::Pick),
    ("evening", Step::Say),
    ("sleep", Step::Goal(Goal::Visit("rest"))),
    ("warning", Step::Say),
    ("attack", Step::Say),
    ("beast_fight", Step::Fight(Fight::Night)),
    ("crystal", Step::Say),
    ("beast", Step::Pick),
    ("dawn", Step::Say),
    ("bath", Step::Goal(Goal::Visit("hotspring"))),
    ("steam", Step::Say),
    ("caravan", Step::Say),
    ("chat", Step::Ask),
    ("stay", Step::Say),
    ("base", Step::Goal(Goal::Town)),
    ("plan", Step::Say),
    ("build", Step::Pick),
    ("tax", Step::Say),
    ("kingdom", Step::Pick),
    ("ryan", Step::Say),
    ("pole", Step::Say),
    ("name", Step::Name),
    ("named", Step::Say),
    ("flag", Step::Pick),
    ("home", Step::Say),
    ("whisper", Step::Say),
    ("quiet", Step::Say),
    ("finish", Step::Say),
];
/// Step name once the chapter is over.
const DONE: &str = "done";
/// Where Lika waits in the forest.
const LIKA_HIDES: (f32, f32) = (-4.0, -5.0);
/// How close is close enough for `Goal::Near`.
const NEAR: f32 = 3.2;
/// Material for the water filter and how much of each it takes.
pub const ERRAND: [&str; 3] = ["sand", "stone", "charcoal"];
pub const ERRAND_NEED: u32 = 3;
/// Percent off the next weapon after the taxman stayed for soup.
const FIO_DISCOUNT: u32 = 20;

/// Skills learned on the way, with the scene that ends with it.
const LESSONS: [(&str, &str); 4] = [
    ("wolf_after", "keen_senses"),
    ("dawn", "swift_walk"),
    ("steam", "temperature_control"),
    ("quiet", "puppet_play"),
];
/// The three "useless" skills the hero wakes up with.
pub const FIRST_SKILLS: [&str; 3] = ["water_storage", "pottery", "packing_knot"];

/// Number of options of each question.
const QUESTIONS: [(&str, u8); 8] = [
    ("door", 3),
    ("wolf", 3),
    ("water", 3),
    ("beast", 3),
    ("chat", 4),
    ("build", 2),
    ("kingdom", 3),
    ("flag", 3),
];
const LETTERS: [&str; 4] = ["a", "b", "c", "d"];

/// Who speaks each line of a scene. "note" tells what happens; "scale" and
/// "flag" do the same with a picture.
#[rustfmt::skip]
const SCENES: &[(&str, &[&str])] = &[
    ("temple", &["note", "sephia", "hero", "sephia", "system", "sephia", "scale", "sephia", "note", "sephia"]),
    ("door.a", &["sephia", "note"]),
    ("door.b", &["note", "sephia"]),
    ("door.c", &["note", "sephia"]),
    ("wake", &["note", "system", "system", "system", "system", "hero", "sephia", "sephia", "hero", "system"]),
    ("lika", &["lika", "hero", "lika", "note", "lika"]),
    ("wolf.a", &["lika", "hero", "note"]),
    ("wolf.b", &["lika", "hero", "note"]),
    ("wolf.c", &["lika", "lika", "note"]),
    ("wolf_after", &["note", "lika", "lika", "hero", "lika", "lika"]),
    ("gate", &["note", "villager", "lika", "chief", "hero", "villager", "lika", "villager", "chief", "note", "chief", "hero", "lika", "hero"]),
    ("filter", &["hero", "hero", "hero", "note", "villager", "chief", "chief", "lika", "hero"]),
    ("slimes", &["note", "villager", "lika"]),
    ("water.a", &["chief", "lika", "note"]),
    ("water.b", &["villager", "hero", "lika", "note"]),
    ("water.c", &["chief", "lika", "note"]),
    ("evening", &["chief", "villager"]),
    ("warning.b", &["note", "slime", "lika"]),
    ("warning.ac", &["note", "lika"]),
    ("attack", &["villager", "chief", "lika", "hero", "lika", "chief", "hero", "chief", "hero"]),
    ("crystal", &["note", "lika", "hero", "villager", "chief", "note"]),
    ("beast.a", &["villager", "lika", "note"]),
    ("beast.b", &["lika", "chief", "hero", "note"]),
    ("beast.c", &["villager", "note", "lika", "note"]),
    ("dawn", &["chief", "villager", "lika"]),
    ("steam", &["note"]),
    ("caravan", &["note", "baru", "fio", "baru", "fio", "villager", "baru", "baru", "hero", "note", "baru", "baru", "fio", "fio", "lika", "fio"]),
    ("chat.a", &["baru", "baru"]),
    ("chat.b", &["fio", "fio"]),
    ("chat.c", &["lika", "lika"]),
    ("stay", &["baru", "note", "chief", "chief", "chief", "hero", "lika"]),
    ("plan", &["note", "baru"]),
    ("build.a", &["villager"]),
    ("build.b", &["villager"]),
    ("tax", &["note", "taxman", "hero", "taxman", "lika", "taxman", "taxman", "villager", "ryan", "hero", "ryan", "ryan", "hero", "ryan"]),
    ("kingdom.a", &["taxman", "ryan", "note"]),
    ("kingdom.b", &["taxman", "lika", "ryan", "note"]),
    ("kingdom.c", &["taxman", "villager", "taxman", "ryan", "note"]),
    ("ryan", &["ryan", "hero", "ryan"]),
    ("pole", &["note", "baru", "fio", "chief"]),
    ("named", &["villager"]),
    ("flag.a", &["chief"]),
    ("flag.b", &["lika"]),
    ("flag.c", &["fio", "hero"]),
    ("home", &["note", "lika", "lika", "lika"]),
    ("whisper", &["note", "unknown", "hero", "unknown", "scale"]),
    ("whisper.human", &["unknown"]),
    ("whisper.beast", &["unknown"]),
    ("whisper.middle", &["unknown"]),
    ("quiet", &["note", "hero"]),
    ("finish", &["flag"]),
];

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Story {
    /// Empty in games from before the story: everything is open there.
    pub step: String,
    /// Option taken for each question.
    pub picks: BTreeMap<String, u8>,
    asked: Vec<u8>,
    /// Balance between humans (-3) and monsters (+3).
    pub scale: i8,
    pub trust: u8,
    pub lika: u8,
    /// Name of the settlement, once it has one.
    pub base: String,
    /// The current battle belongs to the story.
    pub fighting: bool,
    /// Lost tries at the current fight; the opponents stay tired.
    tries: u8,
    pub discount: bool,
}
/// What the player is being asked.
pub struct Question {
    pub title: String,
    /// Text key and whether it has been asked already.
    pub options: Vec<(String, bool)>,
    /// Icon names for the options, if they have pictures.
    pub flags: bool,
}
/// Which light the world is in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Sky {
    #[default]
    Day,
    Dusk,
    Night,
    /// Between two lives.
    Temple,
}

fn position(step: &str) -> Option<usize> {
    STEPS.iter().position(|s| s.0 == step)
}
fn lines(scene: &str) -> Vec<Line> {
    let speakers = SCENES
        .iter()
        .find(|s| s.0 == scene)
        .map_or(&[][..], |s| s.1);
    let line = |(i, who): (usize, &&str)| {
        let text = format!("ch1.{scene}.{}", i + 1);
        match *who {
            "note" | "scale" | "flag" => Line::tell(who, text),
            _ => Line {
                speaker_key: format!("npc.{who}"),
                portrait: who.to_string(),
                text_key: text,
            },
        }
    };
    speakers.iter().enumerate().map(line).collect()
}
/// Every text the story can show, for the check that none is missing.
pub fn text_keys() -> Vec<String> {
    let mut keys = vec![];
    for (scene, _) in SCENES {
        for l in lines(scene) {
            keys.push(l.text_key);
            keys.push(l.speaker_key);
        }
    }
    for (q, n) in QUESTIONS {
        keys.push(format!("ch1.{q}"));
        keys.extend((0..n as usize).map(|i| format!("ch1.{q}.{}", LETTERS[i])));
    }
    for (id, step) in STEPS {
        if matches!(step, Step::Goal(_) | Step::Fight(_)) {
            keys.push(format!("ch1.goal.{id}"));
        }
    }
    keys.extend(LESSONS.iter().map(|l| format!("ch1.learn.{}", l.1)));
    keys.extend(ERRAND.map(|i| format!("item.{i}")));
    for who in ["chief", "fio", "beast", "slime"] {
        keys.push(format!("npc.{who}"));
        keys.extend(["before", "after"].map(|w| format!("dialogue.chat.{who}.{w}")));
    }
    keys.retain(|k| !k.is_empty());
    keys
}

impl Story {
    fn begin() -> Self {
        Self {
            step: STEPS[0].0.into(),
            ..Default::default()
        }
    }
    pub fn now(&self) -> Option<Step> {
        position(&self.step).map(|i| STEPS[i].1)
    }
    /// The save stands at a step this version does not have: go on after the
    /// last question that was answered.
    fn repair(&mut self) {
        if self.step.is_empty() || self.step == DONE || self.active() {
            return;
        }
        let answered = STEPS.iter().rposition(|s| self.picks.contains_key(s.0));
        self.step = STEPS[answered.map_or(0, |i| i + 1)].0.into();
    }
    /// The chapter is under way.
    pub fn active(&self) -> bool {
        self.now().is_some()
    }
    /// The story has got to this step, or the game has no story at all.
    fn reached(&self, step: &str) -> bool {
        match (position(&self.step), position(step)) {
            (Some(now), Some(then)) => now >= then,
            _ => true,
        }
    }
    fn picked(&self, question: &str, option: u8) -> bool {
        self.picks.get(question) == Some(&option)
    }
    /// Before the first life here has begun.
    pub fn in_temple(&self) -> bool {
        !self.reached("wake")
    }
    /// The village has not been seen yet.
    pub fn in_forest(&self) -> bool {
        !self.reached("gate")
    }
    /// Baru has found the empty smithy.
    pub fn smithy_open(&self) -> bool {
        self.reached("base")
    }
    pub fn town_open(&self) -> bool {
        self.reached("base")
    }
    pub fn baru_here(&self) -> bool {
        self.reached("caravan")
    }
    /// Emblem on the flag; None until it has been chosen.
    pub fn flag(&self) -> Option<u8> {
        self.picks.get("flag").copied()
    }
    pub fn pole_stands(&self) -> bool {
        !self.step.is_empty() && self.reached("pole")
    }
    /// The road beast left something beside the path.
    pub fn beast_brings_gifts(&self) -> bool {
        self.picked("beast", 1)
    }
    pub fn sky(&self) -> Sky {
        let within = |a, b| self.active() && self.reached(a) && !self.reached(b);
        if self.in_temple() {
            Sky::Temple
        } else if within("warning", "dawn") || within("whisper", "finish") {
            Sky::Night
        } else if within("evening", "warning") || within("pole", "whisper") {
            Sky::Dusk
        } else {
            Sky::Day
        }
    }
    /// Text key of what to do next, while the player is free to move.
    pub fn goal_key(&self) -> Option<String> {
        matches!(self.now()?, Step::Goal(_) | Step::Fight(_))
            .then(|| format!("ch1.goal.{}", self.step))
    }
    /// A lost story fight waits for another try.
    pub fn fight_waits(&self) -> bool {
        matches!(self.now(), Some(Step::Fight(_))) && !self.fighting
    }
    /// The filter materials are still being looked for.
    pub fn on_errand(&self) -> bool {
        self.now() == Some(Step::Goal(Goal::Errand))
    }
    pub fn fight(&self) -> Option<Fight> {
        match self.now() {
            Some(Step::Fight(f)) if self.fighting => Some(f),
            _ => None,
        }
    }
    /// People and creatures in the village (or forest) at this point.
    fn people(&self) -> Vec<Npc> {
        if self.in_temple() {
            return vec![Npc::new("sephia", -3.0, -0.6)];
        }
        if self.in_forest() {
            let mut out = vec![Npc::new("lika", LIKA_HIDES.0, LIKA_HIDES.1)];
            if self.reached("lika") && !self.reached("wolf_after") {
                out.push(Npc::new("wolf", -7.6, -8.4));
            }
            return out;
        }
        let mut out = vec![
            Npc::new("villager", 2.0, 3.0),
            Npc::new("chief", -0.7, -1.3),
        ];
        // She stays close until the hero has settled in.
        out.push(if self.reached("evening") {
            Npc::new("lika", -2.0, -4.0)
        } else {
            Npc::new("lika", 1.3, -1.9)
        });
        if self.baru_here() {
            out.push(Npc::new("baru", 4.9, 2.3));
        }
        if self.baru_here() && self.active() {
            out.push(Npc::new("fio", 3.4, 4.6));
        }
        if self.reached("slimes") && !self.reached("evening") {
            for (i, (x, z)) in [(-0.4, 0.3), (0.3, 1.2), (-0.5, 1.9)].iter().enumerate() {
                out.push(Npc::new(&format!("slime{i}"), *x, *z));
            }
        } else if self.reached("evening") && self.picked("water", 1) {
            out.push(Npc::new("slime0", -5.6, 9.6));
            out.push(Npc::new("slime1", -4.6, 10.4));
        }
        if self.reached("dawn") && self.picked("beast", 2) {
            out.push(Npc::new("beast", 5.0, 10.4));
        }
        out
    }
    /// Those who stand in the settlement, in its own coordinates.
    pub fn town_guests(&self) -> Vec<Npc> {
        let mut out = vec![];
        let mut add = |id, x, z| out.push(Npc::new(id, x, z));
        if self.active() && self.reached("plan") {
            add("baru", -1.3, 0.1);
            add("lika", -2.5, 0.2);
            add("villager", 1.3, 0.1);
            if !self.reached("build") || self.reached("pole") {
                add("chief", 2.5, 0.2);
                add("fio", 3.8, 0.1);
            } else if self.step != "build" {
                add("taxman", 2.6, 0.2);
                add("ryan", 3.9, 0.1);
            }
        }
        if self.town_open() && self.picks.contains_key("beast") {
            let (x, z) = if self.picked("beast", 0) {
                (-9.4, 6.0)
            } else {
                (9.6, 0.4)
            };
            // Set free, it only comes to watch the flag go up.
            if !self.picked("beast", 1) || self.step == "home" {
                add("beast", x, z);
            }
        }
        if self.town_open() && self.picked("water", 1) {
            add("slime0", -9.6, 0.2);
            add("slime1", -9.0, 1.2);
        }
        out
    }
}

/// The story as part of the game.
impl GameState {
    /// A new game that starts between two lives, in the temple.
    pub fn new_story(seed: u64) -> Self {
        let mut g = Self::new_game(seed);
        g.skills = FIRST_SKILLS
            .iter()
            .chain(&["gymnastics"])
            .map(|id| Skill::new(id))
            .collect();
        g.story = Story::begin();
        g.village = Village {
            player_x: 1.2,
            player_z: 1.2,
            ..Village::forest()
        };
        g.enter_step();
        g
    }
    /// The open question, if the player has to answer one now.
    pub fn question(&self) -> Option<Question> {
        let step = self.story.now()?;
        if self.dialogue.is_some() || !matches!(step, Step::Pick | Step::Ask | Step::Door) {
            return None;
        }
        let id = &self.story.step;
        let count = QUESTIONS.iter().find(|q| q.0 == id)?.1;
        Some(Question {
            title: format!("ch1.{id}"),
            options: (0..count)
                .map(|i| {
                    let key = format!("ch1.{id}.{}", LETTERS[i as usize]);
                    (key, step != Step::Pick && self.story.asked.contains(&i))
                })
                .collect(),
            flags: id == "flag",
        })
    }
    /// The player has to name the settlement now.
    pub fn naming_base(&self) -> bool {
        self.story.now() == Some(Step::Name) && self.dialogue.is_none()
    }
    /// Someone is talking to the player or waiting for an answer.
    pub fn talking(&self) -> bool {
        self.dialogue.is_some() || self.question().is_some() || self.naming_base()
    }
    /// The player tapped on to the next line.
    pub fn next_line(&mut self) {
        if !self.dialogue.as_mut().is_some_and(|d| d.advance()) {
            return;
        }
        self.dialogue = None;
        let over = match self.story.now() {
            Some(Step::Say) => true,
            Some(Step::Pick | Step::Door) => self.story.picks.contains_key(&self.story.step),
            _ => false,
        };
        if over {
            self.next_step();
        }
    }
    pub fn answer(&mut self, option: u8) {
        let Some(q) = self.question() else { return };
        if option as usize >= q.options.len() {
            return;
        }
        let id = self.story.step.clone();
        if self.story.now() == Some(Step::Ask) {
            if option as usize + 1 == q.options.len() {
                return self.next_step();
            }
            self.story.asked.push(option);
        } else if self.story.now() == Some(Step::Door) && option > 0 {
            self.story.asked.push(option);
        } else {
            self.story.picks.insert(id.clone(), option);
            self.choose(&id, option);
        }
        self.show(&[format!("{id}.{}", LETTERS[option as usize])]);
        self.place_people();
    }
    /// What a choice changes. The player is only told in words.
    fn choose(&mut self, question: &str, option: u8) {
        let s = &mut self.story;
        // Three questions weigh on the scale: to the humans, to the
        // monsters, or back towards the middle.
        if ["water", "beast", "kingdom"].contains(&question) {
            s.scale = match option {
                0 => s.scale - 1,
                1 => s.scale + 1,
                _ => s.scale - s.scale.signum(),
            };
        }
        match (question, option) {
            ("wolf", 2) => s.lika += 1,
            ("water", 0) => {
                s.trust += 1;
                self.town.first_crop = true;
            }
            ("water", 2) => {
                s.trust += 1;
                s.lika += 1;
            }
            ("beast", 0) => {
                s.trust += 1;
                self.town.cart = true;
            }
            ("build", 0) => self.town.wall = true,
            ("build", 1) => self.town.gift(Kind::Farm),
            ("kingdom", 1) => self.town.newcomers += 2,
            ("kingdom", 2) => s.discount = true,
            _ => {}
        }
    }
    pub fn name_base(&mut self, name: &str) {
        if self.naming_base() && !name.is_empty() {
            self.story.base = name.into();
            self.next_step();
        }
    }
    fn next_step(&mut self) {
        let Some(i) = position(&self.story.step) else {
            return;
        };
        self.story.step = STEPS.get(i + 1).map_or(DONE, |s| s.0).into();
        self.story.tries = 0;
        self.story.asked.clear();
        self.enter_step();
    }
    fn enter_step(&mut self) {
        let step = self.story.step.clone();
        if step == "wake" {
            self.village = Village::forest();
        }
        if step == "gate" {
            self.village = Village {
                player_x: 2.8,
                player_z: -0.4,
                ..Village::miru()
            };
        }
        self.place_people();
        match self.story.now() {
            Some(Step::Say) => {
                let scenes: Vec<String> = match step.as_str() {
                    "warning" if self.story.picked("water", 1) => vec!["warning.b".into()],
                    "warning" => vec!["warning.ac".into()],
                    "whisper" => {
                        let side = match self.story.scale {
                            ..0 => "human",
                            0 => "middle",
                            _ => "beast",
                        };
                        vec![step.clone(), format!("whisper.{side}")]
                    }
                    _ => vec![step.clone()],
                };
                self.show(&scenes);
                self.learn(&step);
            }
            Some(Step::Fight(_)) => self.start_story_fight(),
            Some(Step::Goal(Goal::Errand)) => self.check_errand(),
            _ => {}
        }
    }
    /// Fits the saved story into the chapter as it is now. Nothing the
    /// player answered is asked again.
    pub fn resume_story(&mut self) {
        self.story.repair();
        if self.story.in_forest() {
            self.village = Village {
                player_x: self.village.player_x,
                player_z: self.village.player_z,
                ..Village::forest()
            };
        }
        self.place_people();
        // A talk with lines that are gone, or small talk.
        let known = text_keys();
        let old = |d: &Dialogue| d.lines.iter().any(|l| !known.contains(&l.text_key));
        if self.dialogue.as_ref().is_some_and(old) {
            self.dialogue = None;
        }
        if self.dialogue.is_none() {
            let step = &self.story.step;
            match self.story.now() {
                Some(Step::Say) => self.enter_step(),
                Some(Step::Pick | Step::Door) if self.story.picks.contains_key(step) => {
                    self.next_step()
                }
                _ => {}
            }
        }
        self.story.fighting &= self.battle.is_some();
    }
    fn place_people(&mut self) {
        if !self.story.step.is_empty() {
            self.village.npcs = self.story.people();
        }
    }
    fn show(&mut self, scenes: &[String]) {
        let lines = scenes.iter().flat_map(|s| lines(s)).collect();
        self.dialogue = Some(Dialogue::new(&scenes[0], lines));
    }
    /// The end of some scenes teaches a skill, unless it is known already.
    fn learn(&mut self, step: &str) {
        let Some((_, skill)) = LESSONS.iter().find(|l| l.0 == step) else {
            return;
        };
        if self.grant(skill) {
            if let Some(d) = &mut self.dialogue {
                d.lines
                    .push(Line::tell("note", format!("ch1.learn.{skill}")));
            }
        }
    }
    /// Start (again) the fight the story is waiting for.
    pub fn start_story_fight(&mut self) {
        let Some(Step::Fight(fight)) = self.story.now() else {
            return;
        };
        if self.battle.is_some() || self.dungeon.is_some() || self.harvest.is_some() {
            return;
        }
        let mut def = match fight {
            Fight::Wolf => EncounterDef::WOLF,
            Fight::Night => EncounterDef::CHAPTER1,
        };
        let mut rest = 0.8f32.powi(self.story.tries as i32);
        match fight {
            Fight::Wolf if self.story.picked("wolf", 1) => rest *= 0.7,
            Fight::Night if self.story.picked("water", 1) => def.count -= 1,
            _ => {}
        }
        def.hp *= rest;
        def.leader_hp = def.leader_hp.map(|hp| hp * rest);
        if fight == Fight::Night {
            for q in self.quests.iter_mut().filter(|q| q.id == MAIN_QUEST) {
                q.accept();
            }
        }
        self.start_encounter(def);
        self.story.fighting = true;
    }
    pub(crate) fn story_fight_won(&mut self) {
        self.story.fighting = false;
        self.next_step();
    }
    pub(crate) fn story_fight_lost(&mut self) {
        self.story.fighting = false;
        self.story.tries = self.story.tries.saturating_add(1);
    }
    /// The player moved: maybe close enough to what the story waits for.
    pub(crate) fn story_walk(&mut self) {
        if let Some(Step::Goal(Goal::Near(x, z))) = self.story.now() {
            let v = &self.village;
            if (v.player_x - x).hypot(v.player_z - z) <= NEAR {
                if self.story.step == "well" {
                    for item in ERRAND {
                        self.inventory.take(item, ERRAND_NEED);
                    }
                }
                self.next_step();
            }
        }
    }
    pub(crate) fn story_visit(&mut self, interact: &str) -> bool {
        let goal = self.story.now();
        let here = matches!(goal, Some(Step::Goal(Goal::Visit(place))) if place == interact);
        if here {
            self.next_step();
        }
        here
    }
    pub(crate) fn check_errand(&mut self) {
        let ready = |i: &str| self.inventory.count(i) >= ERRAND_NEED;
        if self.story.on_errand() && ERRAND.iter().all(|i| ready(i)) {
            self.next_step();
        }
    }
    /// Go to the settlement, once there is one.
    pub fn enter_town(&mut self) -> bool {
        self.in_town = self.story.town_open();
        if self.in_town && self.story.now() == Some(Step::Goal(Goal::Town)) {
            self.next_step();
        }
        self.in_town
    }
    /// Where the player should go next in the village or forest.
    pub fn goal_spot(&self) -> Option<(f32, f32)> {
        let place = |f: &str| {
            let p = self.village.places.iter().find(|p| p.interact == f)?;
            Some((p.x, p.z))
        };
        match self.story.now()? {
            Step::Goal(Goal::Near(x, z)) => Some((x, z)),
            Step::Goal(Goal::Errand) => place("walk"),
            Step::Goal(Goal::Visit(what)) => place(what),
            Step::Goal(Goal::Town) => place("farm"),
            _ => None,
        }
    }
    pub fn buy_weapon(&mut self, kind: WeaponKind) -> Result<(), Refusal> {
        let list = FOR_SALE.iter().find(|o| o.0 == kind);
        let price = self.weapon_price(list.map_or(0, |o| o.1));
        self.armory.buy_at(&mut self.inventory, kind, price)?;
        self.story.discount = false;
        Ok(())
    }
    /// List price of a weapon with Fio's favour taken off.
    pub fn weapon_price(&self, list: u32) -> u32 {
        if self.story.discount {
            list * (100 - FIO_DISCOUNT) / 100
        } else {
            list
        }
    }
}
/// The quest on the guild board that stands for the night battle.
pub const MAIN_QUEST: &str = "main_ch1_unregistered";

#[cfg(test)]
#[path = "story_tests.rs"]
mod tests;
