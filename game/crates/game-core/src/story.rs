//! The opening and chapter 1 of the human story as data: the order of events,
//! who speaks in which scene, and where the people stand; `story_beast` and
//! `story_shrine` hold the same for the monsters and the god. The texts are in
//! the language files under `ch1.<scene>.<line>`, `m1...` and `g1...`; what a choice changes is in `choose`.
//!
//! No choice is wrong, fails or skips a part of the story. Losing a story
//! fight only means trying again against tired opponents.
use crate::{
    armory::{Refusal, FOR_SALE},
    dialogue::{Dialogue, Line},
    form::Form,
    skill::Skill,
    skill_catalog::INITIAL_SKILLS,
    state::GameState,
    town::Kind,
    weapon::WeaponKind,
    world::{Npc, Village, WELL},
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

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
    /// Build or improve something there.
    Raise,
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
    /// Three ways into the world.
    Door,
    /// What kind of monster to be, or who acts for the god.
    Form,
    /// The player names the first follower.
    NameBuddy,
    /// The player names the young dragon.
    NameDragon,
}
/// Whose story it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Human,
    Beast,
    God,
}
impl Side {
    /// Everyone who comes and goes during the chapter.
    pub fn cast(self) -> &'static [&'static str] {
        match self {
            Self::Human => &[
                "wolf", "chief", "slime", "fio", "baru", "beast", "taxman", "ryan",
            ],
            Self::Beast => &[
                "wolf", "gob", "shaman", "kid", "buddy", "hunter", "beast", "chief", "envoy",
            ],
            Self::God => &[
                "koyuki", "noah", "guru", "mira", "wolf", "villager", "gob", "chief", "shaman",
                "beast", "sephia",
            ],
        }
    }
}
/// Who is being named.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Naming {
    Base,
    Buddy,
    Dragon,
}

struct Chapter {
    /// Of its texts.
    prefix: &'static str,
    steps: &'static [(&'static str, Step)],
    /// Number of options of each question.
    questions: &'static [(&'static str, u8)],
    scenes: &'static [(&'static str, &'static [&'static str])],
    /// Skills learned on the way, with the scene that ends with it.
    lessons: &'static [(&'static str, &'static str)],
    /// What has to be brought home.
    errand: &'static [&'static str],
    /// Those who have small talk.
    people: &'static [&'static str],
}
#[path = "story_kinds.rs"]
mod kinds;
pub use kinds::{Fight, Ground, Sky};
#[path = "story_beast.rs"]
mod beast;
use beast::BEAST;
#[path = "story_shrine.rs"]
mod shrine;
use shrine::SHRINE;
#[path = "story_two.rs"]
mod two;
pub use two::{Egg, HILL_STAGE, LEVEL2, MAX_FAITH};
#[path = "story_three.rs"]
mod three;
use three::{near, BESIDE_ROAD, DOOR, OLD_TREE};
pub use three::{Feast, FROZEN, LEVEL3};
#[path = "story2_human.rs"]
mod human2;
use human2::HUMAN2;
#[path = "story2_beast.rs"]
mod beast2;
use beast2::BEAST2;
#[path = "story2_god.rs"]
mod god2;
use god2::GOD2;
#[path = "story3_human.rs"]
mod human3;
use human3::HUMAN3;
#[path = "story3_beast.rs"]
mod beast3;
use beast3::BEAST3;
#[path = "story3_god.rs"]
mod god3;
use god3::GOD3;
#[path = "story_four.rs"]
mod four;
pub use four::{LEVEL4, NOTICES};
#[path = "story4_human.rs"]
mod human4;
use human4::HUMAN4;
#[path = "story4_beast.rs"]
mod beast4;
use beast4::BEAST4;
#[path = "story4_god.rs"]
mod god4;
use god4::GOD4;
#[path = "story_five.rs"]
mod five;
pub use five::LEVEL5;
#[path = "story5_human.rs"]
mod human5;
use human5::HUMAN5;
#[path = "story5_beast.rs"]
mod beast5;
use beast5::BEAST5;
#[path = "story5_god.rs"]
mod god5;
use god5::GOD5;
#[path = "story_six.rs"]
mod six;
pub use six::LEVEL6;
#[path = "story6_human.rs"]
mod human6;
use human6::HUMAN6;
#[path = "story6_beast.rs"]
mod beast6;
use beast6::BEAST6;
#[path = "story6_god.rs"]
mod god6;
use god6::GOD6;
#[path = "story_fight.rs"]
mod fight;
const CHAPTERS: [&Chapter; 18] = [
    &HUMAN, &BEAST, &SHRINE, &HUMAN2, &BEAST2, &GOD2, &HUMAN3, &BEAST3, &GOD3, &HUMAN4, &BEAST4,
    &GOD4, &HUMAN5, &BEAST5, &GOD5, &HUMAN6, &BEAST6, &GOD6,
];

/// The chapter in order. Saves remember the name of the step: when one is
/// renamed or removed, `Story::repair` finds the way back into the chapter.
const HUMAN_STEPS: &[(&str, Step)] = &[
    ("past", Step::Say),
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
const FILTER: &[&str] = &["sand", "stone", "charcoal"];
/// Things for the story only: they cannot be sold.
pub fn for_errand(item: &str) -> bool {
    CHAPTERS.iter().any(|c| c.errand.contains(&item))
}
pub const ERRAND_NEED: u32 = 3;
/// Percent off the next weapon after the taxman stayed for soup.
const FIO_DISCOUNT: u32 = 20;

/// The three "useless" skills the hero wakes up with.
pub const FIRST_SKILLS: [&str; 3] = ["water_storage", "pottery", "packing_knot"];

const LETTERS: [&str; 4] = ["a", "b", "c", "d"];

/// Who speaks each line of a scene. "note" tells what happens; "scale" and
/// "flag" do the same with a picture.
#[rustfmt::skip]
const HUMAN_SCENES: &[(&str, &[&str])] = &[
    ("past", &["note", "note", "note", "note", "note", "note", "note"]),
    ("temple", &["note", "sephia", "hero", "sephia", "system", "sephia", "scale", "sephia", "note", "sephia"]),
    ("door.a", &["sephia", "note"]),
    ("door.b", &["note", "sephia"]),
    ("door.c", &["hero", "sephia", "hero", "sephia", "note", "system", "sephia", "system"]),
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
const HUMAN: Chapter = Chapter {
    prefix: "ch1",
    steps: HUMAN_STEPS,
    questions: &[
        ("door", 3),
        ("wolf", 3),
        ("water", 3),
        ("beast", 3),
        ("chat", 4),
        ("build", 2),
        ("kingdom", 3),
        ("flag", 3),
    ],
    scenes: HUMAN_SCENES,
    lessons: &[
        ("wolf_after", "keen_senses"),
        ("dawn", "swift_walk"),
        ("steam", "temperature_control"),
        ("quiet", "puppet_play"),
    ],
    errand: FILTER,
    people: &["chief", "fio", "beast", "slime"],
};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Story {
    /// Empty in games from before the story: everything is open there.
    pub step: String,
    /// Option taken for each question.
    pub picks: BTreeMap<String, u8>,
    asked: Vec<u8>,
    /// 0 in the first chapter, then the number of the chapter.
    #[serde(default)]
    pub part: u8,
    /// Balance between humans (-9) and monsters (+9).
    pub scale: i8,
    pub trust: u8,
    pub lika: u8,
    /// Name of the settlement, once it has one.
    pub base: String,
    /// Name of the first follower in the monster story.
    #[serde(default)]
    pub buddy: String,
    /// Name of the young dragon.
    #[serde(default)]
    pub dragon: String,
    /// What the god has to spend on small miracles.
    #[serde(default)]
    pub faith: u8,
    /// What stood in the settlement when the story asked for more.
    #[serde(default)]
    built: u32,
    /// The current battle belongs to the story.
    pub fighting: bool,
    /// Lost tries at the current fight; the opponents stay tired.
    tries: u8,
    pub discount: bool,
    /// The player likes the snow and keeps it after the winter.
    #[serde(default)]
    pub keep_snow: bool,
}
/// What the player is being asked.
pub struct Question {
    pub title: String,
    /// Text key and whether it has been asked already.
    pub options: Vec<(String, bool)>,
    /// Icon names for the options, if they have pictures.
    pub flags: bool,
}

impl Chapter {
    fn position(&self, step: &str) -> Option<usize> {
        self.steps.iter().position(|s| s.0 == step)
    }
    fn lines(&self, scene: &str) -> Vec<Line> {
        // The opening is the same for everyone.
        let find = |c: &Self| Some((c.prefix, c.scenes.iter().find(|s| s.0 == scene)?.1));
        let Some((prefix, speakers)) = find(self).or_else(|| find(&HUMAN)) else {
            return vec![];
        };
        let line = |(i, who): (usize, &&str)| {
            let text = format!("{prefix}.{scene}.{}", i + 1);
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
    /// Text key and number of options.
    fn question(&self, id: &str) -> Option<(String, u8)> {
        let find = |c: &Self| {
            let q = c.questions.iter().find(|q| q.0 == id)?;
            Some((format!("{}.{id}", c.prefix), q.1))
        };
        find(self).or_else(|| find(&HUMAN))
    }
    fn text_keys(&self) -> Vec<String> {
        let mut keys = vec![];
        let p = self.prefix;
        for (scene, _) in self.scenes {
            for l in self.lines(scene) {
                keys.push(l.text_key);
                keys.push(l.speaker_key);
            }
        }
        for (q, n) in self.questions {
            keys.push(format!("{p}.{q}"));
            keys.extend((0..*n as usize).map(|i| format!("{p}.{q}.{}", LETTERS[i])));
        }
        for (id, step) in self.steps {
            if matches!(step, Step::Goal(_) | Step::Fight(_)) {
                keys.push(format!("{p}.goal.{id}"));
            }
        }
        keys.extend(self.lessons.iter().map(|l| format!("{p}.learn.{}", l.1)));
        keys.extend(self.errand.iter().map(|i| format!("item.{i}")));
        let first = CHAPTERS[..3].iter().any(|c| c.prefix == p);
        for who in self.people {
            keys.push(format!("npc.{who}"));
            let when: &[_] = if first {
                &["before", "after"]
            } else {
                &["after"]
            };
            keys.extend(when.iter().map(|w| format!("dialogue.chat.{who}.{w}")));
        }
        keys.retain(|k| !k.is_empty());
        keys
    }
}
/// Every text the story can show, for the check that none is missing.
pub fn text_keys() -> Vec<String> {
    let mut keys: Vec<_> = CHAPTERS.iter().flat_map(|c| c.text_keys()).collect();
    let more = ["learn.own", "buddy", "buddy.ask", "buddies", "names"];
    keys.extend(more.map(|k| format!("m1.{k}")));
    keys.extend(["learn.own", "names"].map(|k| format!("g1.{k}")));
    keys.extend(["npc.agent", "npc.dragon"].map(String::from));
    keys
}

impl Story {
    fn begin() -> Self {
        Self {
            step: HUMAN.steps[0].0.into(),
            ..Default::default()
        }
    }
    /// Told by the door the player took.
    pub fn side(&self) -> Side {
        match self.picks.get("door") {
            Some(1) => Side::Beast,
            Some(2) => Side::God,
            _ => Side::Human,
        }
    }
    fn chapter(&self) -> &'static Chapter {
        let of_side = match self.side() {
            Side::Human => [&HUMAN, &HUMAN2, &HUMAN3, &HUMAN4, &HUMAN5, &HUMAN6],
            Side::Beast => [&BEAST, &BEAST2, &BEAST3, &BEAST4, &BEAST5, &BEAST6],
            Side::God => [&SHRINE, &GOD2, &GOD3, &GOD4, &GOD5, &GOD6],
        };
        of_side[self.part.saturating_sub(1).min(5) as usize]
    }
    fn human(&self) -> bool {
        self.side() == Side::Human
    }
    /// Whose body the hero has; None is the hero's own.
    pub fn form(&self) -> Option<Form> {
        match self.side() {
            Side::Human => None,
            Side::Beast => Form::ALL.get(*self.picks.get("pool")? as usize).copied(),
            Side::God if self.in_temple() => None,
            // Nobody is borrowed before they have agreed.
            Side::God if self.picks.contains_key("sure") => self.agent(),
            Side::God => Some(Form::Lamp),
        }
    }
    /// Who acts for the god, or is being asked to.
    pub fn agent(&self) -> Option<Form> {
        let i = *self.picks.get("agent")? as usize;
        Form::AGENTS.get(i).copied()
    }
    /// What has to be brought home.
    pub fn errand(&self) -> &'static [&'static str] {
        self.chapter().errand
    }
    pub fn now(&self) -> Option<Step> {
        let c = self.chapter();
        c.position(&self.step).map(|i| c.steps[i].1)
    }
    /// The save stands at a step this version does not have: go on after the
    /// last question that was answered.
    fn repair(&mut self) {
        if self.step.is_empty() || self.step == DONE || self.active() {
            return;
        }
        let steps = self.chapter().steps;
        let answered = steps.iter().rposition(|s| self.picks.contains_key(s.0));
        self.step = steps[answered.map_or(0, |i| i + 1)].0.into();
    }
    /// The chapter is under way.
    pub fn active(&self) -> bool {
        self.now().is_some()
    }
    /// The story has got to this step, or the game has no story at all.
    fn reached(&self, step: &str) -> bool {
        let c = self.chapter();
        match (c.position(&self.step), c.position(step)) {
            (Some(now), Some(then)) => now >= then,
            _ => true,
        }
    }
    /// The story is between these two steps, the second not included.
    fn at(&self, from: &str, to: &str) -> bool {
        self.active() && self.reached(from) && !self.reached(to)
    }
    fn picked(&self, question: &str, option: u8) -> bool {
        self.picks.get(question) == Some(&option)
    }
    /// The end of the life before this one, told in the dark.
    pub fn past_life(&self) -> bool {
        self.step == "past"
    }
    /// Before the first life here has begun.
    pub fn in_temple(&self) -> bool {
        !self.reached("wake")
    }
    pub fn ground(&self) -> Ground {
        if let Some(away) = self
            .north()
            .or_else(|| self.below())
            .or_else(|| self.abroad())
            .or_else(|| self.between_cities())
        {
            return away;
        }
        match self.side() {
            _ if !self.reached("door") || self.step == "door" => Ground::Temple,
            _ if self.at_the_fair() => Ground::Fair,
            Side::Human if self.in_forest() => Ground::Forest,
            Side::Human => Ground::Village,
            Side::Beast if self.in_temple() => Ground::Pool,
            Side::Beast => Ground::Den,
            Side::God => Ground::Shrine,
        }
    }
    /// Nobody has taken the hero in yet: there is only the way ahead.
    pub fn in_forest(&self) -> bool {
        match self.side() {
            Side::Human => !self.reached("gate"),
            Side::Beast => !self.reached("camp"),
            Side::God => !self.reached("spring"),
        }
    }
    /// The places and paths of the current ground.
    pub fn home(&self) -> Village {
        match self.ground() {
            Ground::Village => Village::miru(),
            Ground::Den => Village::den(),
            Ground::Shrine => Village::hill(),
            Ground::Fair => Village::fair(),
            Ground::Woods => Village::woods(),
            Ground::Ruins => Village::ruins(),
            Ground::Hall => Village::hall(),
            Ground::Room => Village::room(),
            Ground::Deep => Village::deep(),
            Ground::Bridge => Village::bridge(),
            Ground::City => Village::city(),
            Ground::Castle => Village::castle(),
            Ground::Gate => Village::gate(),
            Ground::Candles => Village::candles(),
            _ => Village::forest(),
        }
    }
    pub fn smithy_open(&self) -> bool {
        self.reached("base")
    }
    pub fn town_open(&self) -> bool {
        self.reached("base")
    }
    /// Fights beside the hero.
    pub fn beside(&self, who: &str) -> bool {
        match (self.side(), who) {
            (Side::Human, "lika") => true,
            (Side::Human, "baru") => self.baru_here(),
            // He was told to look after the bowls.
            (Side::Beast, "buddy") => self.reached("grown") && !self.during("leave", "taller"),
            (Side::Beast | Side::God, "lika") => {
                self.step == "night_fight" && self.picked("night", 0)
            }
            _ => {
                self.comes_along(who)
                    || self.comes_along3(who)
                    || self.comes_along4(who)
                    || self.comes_along5(who)
                    || self.comes_along6(who)
            }
        }
    }
    pub fn dueling(&self) -> bool {
        self.fighting && self.step == "duel"
    }
    /// Baru has found the empty smithy.
    pub fn baru_here(&self) -> bool {
        self.human() && self.reached("caravan")
    }
    /// Emblem on the flag; None until it has been chosen.
    pub fn flag(&self) -> Option<u8> {
        self.picks.get("flag").copied()
    }
    pub fn pole_stands(&self) -> bool {
        let pole = if self.human() { "pole" } else { "name" };
        !self.step.is_empty() && self.reached(pole)
    }
    /// The road beast, or a small goblin, left something beside the path.
    pub fn beast_brings_gifts(&self) -> bool {
        match self.side() {
            Side::Human => self.picked("beast", 1) || self.shown_the_way(),
            Side::Beast => false,
            Side::God => self.picked("wish", 1) || self.shown_the_way(),
        }
    }
    /// Text key of what to do next, while the player is free to move.
    pub fn goal_key(&self) -> Option<String> {
        matches!(self.now()?, Step::Goal(_) | Step::Fight(_))
            .then(|| format!("{}.goal.{}", self.chapter().prefix, self.step))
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
        match self.ground() {
            Ground::Temple => return vec![Npc::new("sephia", -3.0, -0.6)],
            Ground::Pool => return vec![],
            Ground::Den => return self.den_people(),
            Ground::Shrine => return self.hill_people(),
            Ground::Fair if self.human() => return self.road_people(),
            Ground::Fair => return self.market_people(),
            north @ (Ground::Woods | Ground::Ruins) if self.part == 3 => {
                return self.people_of_the_north(north)
            }
            away @ (Ground::Ruins | Ground::Hall | Ground::Room | Ground::Deep) => {
                return self.people_below(away)
            }
            away if self.part == 6 && self.away() => return self.people_between(away),
            away @ (Ground::Bridge | Ground::City | Ground::Castle | Ground::Gate) => {
                return self.people_abroad(away)
            }
            _ => {}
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
        out.extend(self.village_winter());
        out
    }
    fn leaning(&self) -> &'static str {
        match self.scale {
            ..0 => "human",
            0 => "middle",
            _ => "beast",
        }
    }
    /// The scenes of the current step, some of them different for some heroes.
    fn scenes(&self) -> Vec<String> {
        if self.part == 2 {
            return self.scenes2();
        }
        if self.part == 3 {
            return self.scenes3();
        }
        if self.part == 4 {
            return self.scenes4();
        }
        if self.part == 5 {
            return self.scenes5();
        }
        if self.part == 6 {
            return self.scenes6();
        }
        if self.side() == Side::God {
            return self.hill_scenes();
        }
        let step = self.step.as_str();
        let letter = |q: &str| LETTERS[self.picks.get(q).copied().unwrap_or(0) as usize];
        let side = self.leaning();
        let form = self.form().map_or("", Form::id);
        let all = match (step, form) {
            ("warning", _) if self.picked("water", 1) => vec!["warning.b".into()],
            ("warning", _) => vec!["warning.ac".into()],
            ("whisper", _) => vec![step.into(), format!("whisper.{side}")],
            ("taste" | "leader", "skeleton") => vec![format!("{step}.skeleton")],
            ("stray_after", _) => vec![step.into(), format!("met.{form}")],
            ("field", _) => vec![step.into(), format!("field.{}", letter("night"))],
            _ => vec![step.into()],
        };
        all
    }
    /// Those who stand in the settlement, in its own coordinates.
    pub fn town_guests(&self) -> Vec<Npc> {
        match self.side() {
            Side::Human => {}
            Side::Beast => return self.nest_guests(),
            Side::God => return self.yard_guests(),
        }
        let mut out = vec![];
        let mut add = |id, x, z| out.push(Npc::new(id, x, z));
        if self.gathered_at_home() {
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
        if self.lives_here() {
            add(self.lodger(), 9.4, 6.2);
        }
        out.extend(self.town_winter());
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
        if self.dialogue.is_some()
            || !matches!(step, Step::Pick | Step::Ask | Step::Door | Step::Form)
        {
            return None;
        }
        let id = &self.story.step;
        let (title, count) = self.story.chapter().question(id)?;
        Some(Question {
            options: (0..count)
                .map(|i| {
                    let key = format!("{title}.{}", LETTERS[i as usize]);
                    (key, step != Step::Pick && self.story.asked.contains(&i))
                })
                .collect(),
            title,
            flags: id == "flag",
        })
    }
    /// The player has to give a name now.
    pub fn naming(&self) -> Option<Naming> {
        match self.story.now() {
            _ if self.dialogue.is_some() => None,
            Some(Step::Name) => Some(Naming::Base),
            Some(Step::NameBuddy) => Some(Naming::Buddy),
            Some(Step::NameDragon) => Some(Naming::Dragon),
            _ => None,
        }
    }
    /// Someone is talking to the player or waiting for an answer.
    pub fn talking(&self) -> bool {
        self.dialogue.is_some() || self.question().is_some() || self.naming().is_some()
    }
    /// The player tapped on to the next line.
    pub fn next_line(&mut self) {
        if !self.dialogue.as_mut().is_some_and(|d| d.advance()) {
            return;
        }
        self.dialogue = None;
        let over = match self.story.now() {
            Some(Step::Say) => true,
            Some(Step::Pick | Step::Door | Step::Form) => {
                self.story.picks.contains_key(&self.story.step)
            }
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
        // Another look at the others.
        if id == "sure" && option == 1 {
            let who = match self.story.side() {
                Side::God => "agent",
                _ => "pool",
            };
            self.story.picks.remove(who);
            self.story.step = who.into();
            return self.enter_step();
        }
        if self.story.now() == Some(Step::Ask) {
            if option as usize + 1 == q.options.len() {
                return self.next_step();
            }
            self.story.asked.push(option);
        } else {
            self.story.picks.insert(id.clone(), option);
            self.choose(&id, option);
        }
        let form = self.story.form().filter(|_| id == "sure");
        let reply = form.map_or(LETTERS[option as usize], Form::id);
        let mut scenes = vec![format!("{id}.{reply}")];
        if self.story.own_idea(&id, option) {
            scenes.insert(0, "sign.own".into());
        }
        self.show(&scenes);
        if form.is_some() {
            if let Some(d) = &mut self.dialogue {
                let own = format!("{}.learn.own", self.story.chapter().prefix);
                d.lines.push(Line::tell("note", own));
            }
        }
        self.place_people();
    }
    /// What a choice changes. The player is only told in words.
    fn choose(&mut self, question: &str, option: u8) {
        if self.story.part == 2 {
            return self.choose2(question, option);
        }
        if self.story.part == 3 {
            return self.choose3(question, option);
        }
        if self.story.part == 4 {
            return self.choose4(question, option);
        }
        if self.story.part == 5 {
            return self.choose5(question, option);
        }
        if self.story.part == 6 {
            return self.choose6(question, option);
        }
        let s = &mut self.story;
        // Three questions weigh on the scale: to the humans, to the
        // monsters, or back towards the middle.
        let weighty = match s.side() {
            Side::Human => ["water", "beast", "kingdom"],
            Side::Beast => ["soup", "night", "chief"],
            Side::God => ["stream", "night", "lamps"],
        };
        if weighty.contains(&question) {
            s.weigh(option);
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
            ("build", 0) if s.side() == Side::Beast => self.town.gift(Kind::Restaurant),
            ("build", 1) if s.side() == Side::Beast => self.town.wall = true,
            ("build", 1) if s.side() == Side::God => self.town.gift(Kind::House),
            ("build", 0) => self.town.wall = true,
            ("build", 1) => self.town.gift(Kind::Farm),
            ("kingdom", 1) => self.town.newcomers += 2,
            ("kingdom", 2) | ("chief" | "lamps", 2) => s.discount = true,
            ("chief" | "lamps", 0) => self.town.cart = true,
            ("chief" | "lamps", 1) => self.town.newcomers += 2,
            ("stream", 0) => self.town.first_crop = true,
            ("stream" | "wish", 2) => s.trust += 1,
            ("wish", 0) => self.inventory.add("pumpkin", 5),
            ("sure", _) => {
                let own = s.form().map(Form::element);
                let first = INITIAL_SKILLS.iter().find(|i| Some(i.0) == own);
                self.skills.retain(|k| k.id == "gymnastics");
                self.skills.extend(first.map(|i| Skill::new(i.1)));
            }
            _ => {}
        }
    }
    pub fn give_name(&mut self, name: &str) {
        if name.is_empty() {
            return;
        }
        match self.naming() {
            Some(Naming::Base) => self.story.base = name.into(),
            Some(Naming::Buddy) => self.story.buddy = name.into(),
            Some(Naming::Dragon) => self.story.dragon = name.into(),
            None => return,
        }
        self.next_step();
    }
    fn next_step(&mut self) {
        let c = self.story.chapter();
        let Some(i) = c.position(&self.story.step) else {
            return;
        };
        let ground = self.story.ground();
        self.leave_step2();
        let mut next = c.steps[i + 1..].iter().map(|s| s.0);
        let duel = self.story.picked("hunters", 0);
        self.story.step = next.find(|s| *s != "duel" || duel).unwrap_or(DONE).into();
        self.story.tries = 0;
        self.story.asked.clear();
        if self.story.ground() != ground && self.story.part >= 2 {
            self.village = self.story.arrive();
        }
        self.enter_step();
    }
    fn enter_step(&mut self) {
        let step = self.story.step.clone();
        if step == "wake" {
            self.village = self.story.home();
        }
        if step == "gate" {
            self.village = Village {
                player_x: 2.8,
                player_z: -0.4,
                ..Village::miru()
            };
        }
        if step == "alarm" && self.story.side() == Side::God {
            // Out of bed and to the others in front of the shrine.
            (self.village.player_x, self.village.player_z) = (-2.6, -0.8);
        }
        self.enter_step2();
        self.enter_step3();
        self.enter_step4();
        self.enter_step5();
        self.enter_step6();
        self.place_people();
        match self.story.now() {
            Some(Step::Say) => {
                let scenes = self.story.scenes();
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
        self.village = Village {
            player_x: self.village.player_x,
            player_z: self.village.player_z,
            ..self.story.home()
        };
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
                Some(Step::Pick | Step::Door | Step::Form)
                    if self.story.picks.contains_key(step) =>
                {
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
            self.village.npcs.extend(self.story.people_of_spring());
            self.village
                .npcs
                .extend(self.story.people_before_the_road());
            self.village.npcs.extend(self.story.people_with_a_pot());
        }
    }
    fn show(&mut self, scenes: &[String]) {
        let chapter = self.story.chapter();
        let lines = scenes.iter().flat_map(|s| chapter.lines(s)).collect();
        self.dialogue = Some(Dialogue::new(&scenes[0], lines));
    }
    /// The end of some scenes teaches a skill, unless it is known already.
    fn learn(&mut self, step: &str) {
        let c = self.story.chapter();
        for (_, skill) in c.lessons.iter().filter(|l| l.0 == step) {
            if self.grant(skill) {
                if let Some(d) = &mut self.dialogue {
                    let key = format!("{}.learn.{skill}", c.prefix);
                    d.lines.push(Line::tell("note", key));
                }
            }
        }
    }
    pub(crate) fn story_fight_won(&mut self) {
        self.story.fighting = false;
        self.next_step();
    }
    pub(crate) fn story_fight_lost(&mut self) {
        if self.story.has_faith() {
            // Somebody has lit another lantern.
            self.story.faith = (self.story.faith + 1).min(two::MAX_FAITH);
        }
        self.story.fighting = false;
        self.story.tries = self.story.tries.saturating_add(1);
    }
    /// The player moved: maybe close enough to what the story waits for.
    pub(crate) fn story_walk(&mut self) {
        if let Some(Step::Goal(Goal::Near(x, z))) = self.story.now() {
            let v = &self.village;
            if (v.player_x - x).hypot(v.player_z - z) <= NEAR {
                let hands_in = [
                    "well", "pot", "source", "cart", "lamp", "shed", "cellar", "sweep", "cook4",
                    "gear5", "gear6",
                ];
                if hands_in.contains(&self.story.step.as_str()) {
                    for item in self.story.errand() {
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
        if self.story.on_errand() && self.story.errand().iter().all(|i| ready(i)) {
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
            Step::Goal(Goal::Town | Goal::Raise) => place("farm"),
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
#[cfg(test)]
#[path = "story2_tests.rs"]
mod tests2;
#[cfg(test)]
#[path = "story3_tests.rs"]
mod tests3;
#[cfg(test)]
#[path = "story4_tests.rs"]
mod tests4;
#[cfg(test)]
#[path = "story5_tests.rs"]
mod tests5;
#[cfg(test)]
#[path = "story6_tests.rs"]
mod tests6;
#[cfg(test)]
#[path = "story_way_tests.rs"]
mod way_tests;
