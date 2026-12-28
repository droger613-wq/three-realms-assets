//! What the second chapter adds to the rules, for all three stories: when it
//! begins, who comes along, the young dragon, faith, and what choices change.
use super::{Chapter, Form, Ground, Side, Sky, Step, Story, DONE, LETTERS};
use crate::{
    battle::{Battle, Wonder},
    harvest::Harvest,
    level::Stats,
    state::GameState,
    world::{Village, FAIR_STAGE},
};

/// Level the fights of the chapter are made for; only told, never asked for.
pub const LEVEL2: u32 = 5;
/// The most a god can save up, and what a night's sleep brings back.
pub const MAX_FAITH: u8 = 6;
const SLEEP_FAITH: u8 = 3;
/// What is left when the auction goes wrong.
const LAST_FAITH: u8 = 3;
/// Pay for the first goods, and for paper lanterns.
const FIRST_SALE: u32 = 120;
const LANTERN_SALE: u32 = 200;
/// What the den puts together for a building: gold, wood, ore.
const COLLECTED: (u32, u32, u32) = (90, 16, 6);
/// How often big ones turn up when somebody quick is on the lookout.
const SCOUTED: f32 = 22.0;
/// More seconds for a run with the map of both banks.
const MAPPED: f32 = 15.0;

/// The egg that is for sale: where it is, in the ground's own coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Egg {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}
/// Middle of the stage on the hill.
pub const HILL_STAGE: (f32, f32) = (1.2, 0.0);

impl Story {
    /// A chapter is over and the next one, which this returns, has not begun.
    pub fn next_chapter(&self) -> Option<u8> {
        match self.part {
            0 => Some(2),
            2 => Some(3),
            3 => Some(4),
            4 => Some(5),
            5 => Some(6),
            6 => Some(7),
            7 => Some(8),
            _ => None,
        }
        .filter(|_| self.step == DONE)
    }
    /// The goal is a place in the village, not in the settlement.
    pub fn goal_in_village(&self) -> bool {
        use super::Goal;
        matches!(self.goal(), Some(Goal::Near(..) | Goal::Visit(_)))
    }
    /// The last chapter there is so far is over.
    pub fn all_told(&self) -> bool {
        self.step == super::DONE && self.next_chapter().is_none()
    }
    pub fn goal(&self) -> Option<super::Goal> {
        match self.now() {
            Some(Step::Goal(goal)) => Some(goal),
            _ => None,
        }
    }
    /// The second or third chapter has got to this step.
    pub fn since(&self, step: &str) -> bool {
        // A step of a chapter still to come has not been got to.
        let later = &super::CHAPTERS[(self.part as usize * 3).min(super::CHAPTERS.len())..];
        let ahead = later.iter().any(|c| c.position(step).is_some());
        self.part >= 2 && !ahead && self.reached(step)
    }
    /// It is between these two steps, the second not included.
    pub fn during(&self, from: &str, to: &str) -> bool {
        self.part >= 2 && self.at(from, to)
    }
    pub(super) fn weigh(&mut self, option: u8) {
        self.scale = match option {
            0 => self.scale - 1,
            1 => self.scale + 1,
            _ => self.scale - self.scale.signum(),
        };
    }
    /// On the road or at the auction, away from home.
    pub fn at_the_fair(&self) -> bool {
        match self.side() {
            Side::Human => self.during("road", "north"),
            Side::Beast => self.during("hike", "north"),
            Side::God => false,
        }
    }
    /// The steps that are told in the settlement.
    pub(super) fn told_in_town(&self) -> bool {
        match self.side() {
            Side::Human => {
                self.during("coins", "wares")
                    || self.during("north", "chapter2")
                    || self.step == "chapter2"
                    || self.during("snow", "stock")
                    || self.during("knock", "asleep")
            }
            Side::Beast => self.during("asked", "bat"),
            Side::God => false,
        }
    }
    /// Everybody stands together in the settlement.
    pub(super) fn gathered_at_home(&self) -> bool {
        self.active() && self.reached("plan") && !self.away()
    }
    /// On the road, in the woods or at the door.
    pub fn away(&self) -> bool {
        !matches!(
            self.ground(),
            Ground::Village | Ground::Den | Ground::Shrine
        ) && self.part >= 2
    }
    /// A new ground, and where on it the hero turns up.
    pub(super) fn arrive(&self) -> Village {
        let mut v = self.home();
        (v.player_x, v.player_z) = match (self.ground(), self.side()) {
            (Ground::Fair, Side::Beast) => (8.6, 7.4),
            (Ground::Fair | Ground::Woods | Ground::Ruins, _) => (v.player_x, v.player_z),
            (Ground::Hall | Ground::Room | Ground::Deep, _) => (v.player_x, v.player_z),
            (
                Ground::Bridge
                | Ground::City
                | Ground::Castle
                | Ground::Gate
                | Ground::Candles
                | Ground::Summit
                | Ground::Crossing
                | Ground::Temple,
                _,
            ) => (v.player_x, v.player_z),
            _ => (2.8, -0.4),
        };
        v
    }
    /// The light of the day, for every chapter.
    pub fn sky(&self) -> Sky {
        if self.in_temple() {
            Sky::Temple
        } else if self.part == 2 {
            self.sky2()
        } else if self.part == 3 {
            self.sky3()
        } else if self.part == 4 {
            self.sky4()
        } else if self.part == 5 {
            self.sky5()
        } else if self.part == 6 {
            self.sky6()
        } else if self.part == 7 {
            self.sky7()
        } else if self.part == 8 {
            self.sky8()
        } else if self.at("whisper", "finish") {
            Sky::Night
        } else if self.side() == Side::God {
            if self.at("wake", "spring") || self.at("alarm", "field") {
                Sky::Night
            } else if self.at("later", "alarm") || self.at("name", "whisper") {
                Sky::Dusk
            } else {
                Sky::Day
            }
        } else if !self.human() {
            if self.at("alarm", "field") {
                Sky::Night
            } else if self.at("leader", "morning") || self.at("envoy", "whisper") {
                Sky::Dusk
            } else {
                Sky::Day
            }
        } else if self.at("warning", "dawn") {
            Sky::Night
        } else if self.at("evening", "warning") || self.at("pole", "whisper") {
            Sky::Dusk
        } else {
            Sky::Day
        }
    }
    pub(super) fn sky2(&self) -> Sky {
        let night = [
            ("workshop", "auction"),
            ("wounds", "saint"),
            ("stage", "offering"),
        ];
        if night.iter().any(|(a, b)| self.has(a) && self.during(a, b))
            || self.has("page") && self.during("page", "chapter2")
            || self.during("murmur", "chapter2")
        {
            Sky::Night
        } else if ["north", "guests"].contains(&self.step.as_str())
            || self.has("offering") && self.step == "offering"
        {
            Sky::Dusk
        } else {
            Sky::Day
        }
    }
    /// The current chapter has this step at all.
    pub(super) fn has(&self, step: &str) -> bool {
        self.chapter().position(step).is_some()
    }
    /// Helpers beside the hero in the fights of the second chapter.
    pub fn comes_along(&self, who: &str) -> bool {
        let boar = self.part == 2 && self.step == "mochi_fight";
        let after = |q: &str, option| boar && self.picked(q, option);
        match who {
            "ryan" => after("order", 0) || after("rescue", 0) || after("glow", 0),
            "envoy" => after("order", 1) || after("glow", 1),
            "sisi" => after("rescue", 1),
            "hiel" => {
                self.side() == Side::Beast && self.part == 2 && self.step == "horn_fight"
                    || after("hiel", 1)
            }
            _ => false,
        }
    }
    /// Friendly monsters leave something beside the path.
    pub(super) fn shown_the_way(&self) -> bool {
        self.part >= 2
            && (self.picked("robbers", 1) || self.picked("shield", 1) || self.picked("listen", 1))
    }
    /// The hero has grown for the first time.
    pub fn grown(&self) -> bool {
        self.part >= 2 && self.picks.contains_key("evolve")
    }
    pub(crate) fn grow(&self, stats: &mut Stats) {
        if self.grown() && self.picked("evolve", 0) {
            stats.max_hp *= 1.15;
        }
        if self.grown() && self.picked("evolve", 2) {
            stats.attack *= 1.12;
        }
    }
    /// Share of the health that comes back every second.
    pub(crate) fn mending(&self) -> f32 {
        if self.side() == Side::God && self.picked("shawl", 1) {
            return 0.005;
        }
        let here = self.since("horn_fight") && self.side() == Side::Beast;
        match self.step == "horn_fight" || self.picked("hiel", 1) {
            true if here => 0.006,
            _ => 0.0,
        }
    }
    /// Colour of the young dragon, once it has hatched: red, blue, violet.
    pub fn young_dragon(&self) -> Option<u8> {
        self.since("hatch")
            .then(|| self.picks.get("warm").copied())?
    }
    pub fn egg(&self) -> Option<Egg> {
        let (first, (x, z)) = match self.side() {
            Side::Human => ("auction", FAIR_STAGE),
            Side::Beast => ("market", FAIR_STAGE),
            Side::God => ("guests", HILL_STAGE),
        };
        let fallen = if self.side() == Side::God {
            "small"
        } else {
            "egg"
        };
        if self.during(first, fallen) {
            Some(Egg { x, y: 1.05, z })
        } else if self.during(fallen, "hatch") {
            let (dx, dz) = if self.side() == Side::God {
                (-0.4, 1.9)
            } else {
                (1.4, 3.4)
            };
            Some(Egg {
                x: x + dx,
                y: 0.1,
                z: z + dz,
            })
        } else {
            None
        }
    }
    /// The stage of the auction: standing (true) or broken down.
    pub fn stage(&self) -> Option<bool> {
        match self.side() {
            Side::God if self.festive() => Some(!self.since("small")),
            Side::God => None,
            Side::Human if self.since("workshop") => Some(!self.since("egg")),
            Side::Beast if self.since("market") => Some(!self.since("egg")),
            _ => None,
        }
    }
    /// The god can spend faith on small miracles.
    pub fn has_faith(&self) -> bool {
        self.side() == Side::God && self.since("read")
    }
    /// Whoever acts for the god had this idea and is asked about it first.
    pub(super) fn own_idea(&self, question: &str, option: u8) -> bool {
        question == "sign" && self.picks.get("agent") == Some(&(2 - option.min(2)))
    }
    /// The scenes of the current step; some lines depend on earlier choices.
    pub(super) fn scenes2(&self) -> Vec<String> {
        let step = self.step.as_str();
        let letter = |q: &str| LETTERS[self.picks.get(q).copied().unwrap_or(0) as usize];
        let form = self.form().map_or("", Form::id);
        let more: &[String] = match step {
            "horns" => &[step.into(), format!("echo.{}", letter("kingdom"))],
            "bat" if form == "dragon" => &[step.into(), "bat.dragon".into(), "bat.end".into()],
            "bat" => &[step.into(), "bat.end".into()],
            "care" => &[step.into(), format!("care.{form}")],
            "market" => &[
                step.into(),
                format!("market.{}", letter("bring")),
                "market.end".into(),
            ],
            "taller" => &[format!("taller.{form}"), step.into()],
            "hatch" if form == "dragon" => &[step.into(), "hatch.dragon".into()],
            "hatch" if self.side() == Side::Beast => &[step.into(), "hatch.taste".into()],
            "letters" => {
                let kept = if self.picked("wish", 2) { "c" } else { "a" };
                &[step.into(), format!("letters.{kept}"), "letters.end".into()]
            }
            "guests" => &[format!("guests.{}", letter("lamps")), step.into()],
            "saint" => &[step.into(), format!("saint.{form}"), "saint.end".into()],
            "murmur" => &[
                step.into(),
                format!("murmur.{}", self.leaning()),
                "murmur.end".into(),
            ],
            _ => &[step.into()],
        };
        more.to_vec()
    }
    /// Everyone who comes and goes during the current chapter.
    pub fn cast(&self) -> &'static [&'static str] {
        match self.side() {
            _ if self.part == 3 => self.cast3(),
            _ if self.part == 4 => self.cast4(),
            _ if self.part == 5 => self.cast5(),
            _ if self.part == 6 => self.cast6(),
            _ if self.part == 7 => self.cast7(),
            _ if self.part == 8 => self.cast8(),
            side if self.part != 2 => side.cast(),
            Side::Human => &[
                "fio", "baru", "chief", "turtle", "mochi", "bandit", "youth", "ryan", "envoy",
                "cloak", "trader",
            ],
            Side::Beast => &[
                "shaman",
                "buddy",
                "gob",
                "sisi",
                "envoy",
                "hiel",
                "adventurer",
                "turtle",
                "mochi",
                "cloak",
                "ryan",
                "fio",
                "trader",
            ],
            Side::God => &[
                "koyuki", "noah", "guru", "mira", "turtle", "mochi", "hunter", "gob", "trader",
                "alicia", "ryan", "envoy", "cloak",
            ],
        }
    }
}

impl GameState {
    /// The player asks for the next chapter; it never starts by itself.
    pub fn begin_chapter(&mut self) -> bool {
        let busy = self.battle.is_some() || self.dungeon.is_some() || self.harvest.is_some();
        let Some(next) = self.story.next_chapter().filter(|_| !busy) else {
            return false;
        };
        self.story.part = next;
        let first: &Chapter = self.story.chapter();
        self.story.step = first.steps[0].0.into();
        if self.story.away() {
            self.village = self.story.arrive();
        }
        self.enter_step();
        true
    }
    pub(super) fn enter_step2(&mut self) {
        if self.story.part < 2 {
            return;
        }
        if self.story.now() != Some(Step::Goal(super::Goal::Raise)) {
            self.in_town = self.story.told_in_town();
        }
        match self.story.step.as_str() {
            "shelter" => self.story.built = self.town.standing(),
            "unlit" => self.story.faith = LAST_FAITH,
            // They have not come to ask for anything.
            "read" | "small" => self.story.faith = MAX_FAITH,
            "north" if !self.story.human() => {
                (self.village.player_x, self.village.player_z) = (3.4, 0.2);
            }
            _ => {}
        }
    }
    /// What a finished step leaves behind.
    pub(super) fn leave_step2(&mut self) {
        match self.story.step.as_str() {
            "cart" => self.inventory.gold += FIRST_SALE,
            "yard" => {
                let (gold, wood, ore) = COLLECTED;
                self.inventory.gold += gold;
                self.inventory.add("wood", wood);
                self.inventory.add("ore", ore);
            }
            "reforge" => self.armory.recast = true,
            _ => {}
        }
    }
    /// The settlement has grown since the story asked for it.
    pub(crate) fn check_raised(&mut self) {
        let asked = self.story.now() == Some(Step::Goal(super::Goal::Raise));
        if asked && (self.town.standing() > self.story.built || self.town.complete()) {
            self.next_step();
        }
    }
    pub(super) fn choose2(&mut self, question: &str, option: u8) {
        let s = &mut self.story;
        let weighty = match s.side() {
            Side::Human => ["robbers", "order", "shield"],
            Side::Beast => ["bring", "hiel", "rescue"],
            Side::God => ["listen", "reply", "glow"],
        };
        if weighty.contains(&question) {
            s.weigh(option);
        }
        let town = &mut self.town;
        match (question, option) {
            ("ware", kind) => town.ware = kind + 1,
            ("sign", 0) => town.ware = 1,
            ("sign", 1) => self.inventory.gold += LANTERN_SALE,
            ("sign", _) | ("shield", 0) => town.tips = true,
            ("robbers" | "hiel" | "listen", 0) => town.busy = true,
            ("reply", 1) | ("robbers", 2) => town.newcomers += 2,
            ("helpers", 1) => town.thrift = true,
            ("bring", 0) => s.discount = true,
            ("hiel", 2) => self.inventory.add("potion", 6),
            ("listen", 2) => s.trust += 1,
            ("reply", 0) => self.martial_exp += 60,
            ("glow", 2) => s.faith = 0,
            ("glow", _) => s.faith -= 1,
            _ => {}
        }
    }
    /// Spend faith on a small miracle in battle.
    pub fn work_wonder(&mut self, wonder: Wonder) -> bool {
        let able = self.story.has_faith() && self.story.faith > 0;
        let Some(b) = self.battle.as_mut().filter(|b| able && !b.finished) else {
            return false;
        };
        b.work(wonder);
        self.story.faith -= 1;
        true
    }
    pub(crate) fn sleep_well(&mut self) {
        if self.story.has_faith() {
            self.story.faith = (self.story.faith + SLEEP_FAITH).min(MAX_FAITH);
        }
    }
    /// What friends change about a harvest run before it starts.
    pub(crate) fn ready_run(&self, run: &mut Harvest) {
        if self.story.part >= 2 && self.story.picked("helpers", 2) {
            run.look_out(SCOUTED);
        }
        // With both halves of the map there is no walking in circles.
        if self.story.picked("gift6", 1) {
            run.time_left += MAPPED;
        }
        run.time_left += self.story.far_away();
    }
    /// What friends add to the bag.
    pub(crate) fn friends_gather(&self, run: &mut Harvest) {
        let s = &self.story;
        if run.report.kills + run.report.grass == 0 {
            return;
        }
        let mut more = |item: &str, n| *run.report.items.entry(item.into()).or_default() += n;
        if s.part == 3 && (s.picked("grain", 2) || s.picked("haul", 2)) {
            more("stew", 1);
        }
        if s.part >= 2 && s.picked("helpers", 0) {
            more("meat", 2);
            more("herb", 2);
        }
        if s.young_dragon().is_some() {
            more(run.area.specialty(), 3);
            run.report.dragon = true;
        }
        // A small piece of a star shines on what grows only there.
        if s.picked("gift7", 1) {
            more(run.area.specialty(), 2);
        }
        // The big cloth bag from the city holds a little more.
        if s.picked("gift5", 2) {
            for (item, n) in &mut run.report.items {
                if !super::for_errand(item) {
                    *n += *n / 8;
                }
            }
        }
        if s.grown() && s.picked("evolve", 1) {
            for (item, n) in &mut run.report.items {
                if !super::for_errand(item) {
                    *n += *n / 8;
                }
            }
        }
    }
    pub(super) fn boar_charges(battle: &mut Battle) {
        battle.charge = Some(5.0);
    }
}
