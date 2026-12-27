//! What the sixth chapter adds to the rules, for all three stories: soup for
//! two cities that are afraid of their own echo, a room full of candles, a
//! bridge of shields and doors, and a chair with sixty years of frost on it.
use super::{Fight, Form, Ground, Side, Sky, Story, LETTERS};
use crate::{
    battle::{Battle, ICE},
    state::GameState,
    world::Npc,
};

/// Level the fights of the chapter are made for; only told, never asked for.
pub const LEVEL6: u32 = 14;

type Spot = (&'static str, f32, f32);

impl Story {
    /// Where the way leads in this chapter, from step to step.
    pub(super) fn between_cities(&self) -> Option<Ground> {
        if self.part != 6 || !self.active() || !self.reached("river6") {
            return None;
        }
        use Ground::*;
        // The last of these steps that has been reached tells the place.
        let way: &[(&str, Ground)] = match self.side() {
            Side::Human => &[
                ("river6", Bridge),
                ("streets6", City),
                ("candles6", Candles),
                ("open6", City),
                ("coin6", Bridge),
                ("throne6", City),
                ("gate6", Gate),
                ("wake6", City),
                ("meet6", Bridge),
            ],
            Side::Beast => &[
                ("river6", Bridge),
                ("streets6", Castle),
                ("stairs6", Gate),
                ("cold6", Castle),
                ("speak6", Bridge),
                ("throne6", Castle),
                ("gate6", Gate),
                ("wake6", Castle),
                ("meet6", Bridge),
            ],
            Side::God => &[
                ("river6", Bridge),
                ("streets6", City),
                ("echo6", Bridge),
                ("candles6", Candles),
                ("shout6", Bridge),
                ("throne6", City),
                ("gate6", Gate),
                ("meet6", Bridge),
            ],
        };
        way.iter()
            .rev()
            .find(|(step, _)| self.reached(step))
            .map(|(_, ground)| *ground)
    }
    pub(super) fn sky6(&self) -> Sky {
        let ground = self.ground();
        let since = |step| self.active() && self.since(step);
        if matches!(ground, Ground::Gate | Ground::Candles) || since("sleep6") {
            Sky::Night
        } else if since("tail6") {
            Sky::Dusk
        } else if ground != Ground::Bridge || since("meet6") {
            Sky::Day
        } else if self.side() == Side::Human && self.during("coin6", "throne6") {
            Sky::Night
        } else {
            Sky::Dusk
        }
    }
    /// The two halves are joined, with whatever people could spare.
    pub fn bridge_joined(&self) -> bool {
        self.part == 6 && self.since("meet6") || self.part == 7 && self.ground() == Ground::Bridge
    }
    /// The last night: something is wrong with the stars.
    pub fn sky_cracks(&self) -> bool {
        self.part == 6 && self.active() && self.since("sleep6")
    }
    /// The kings sleep until the gate is shut.
    pub(super) fn asleep(&self, who: &str) -> bool {
        let up = match (who, self.side()) {
            ("king", Side::Human) => "wake6",
            _ => "meet6",
        };
        self.part == 6 && self.active() && !self.reached(up)
    }
    /// After the feast everybody sleeps on the bridge, but for the goddess.
    pub(super) fn dozes_off(&self, who: &str) -> bool {
        self.sky_cracks() && who != "sephia"
    }
    /// Who is there, wherever the way leads.
    pub(super) fn people_between(&self, ground: Ground) -> Vec<Npc> {
        let joined = self.bridge_joined();
        let there: &[Spot] = match (ground, self.side()) {
            (Ground::Bridge, Side::Human) if joined => &[
                ("lika", -1.6, 2.4),
                ("ryan", 2.4, -1.6),
                ("fio", -4.2, 1.6),
                ("king", -3.4, -2.8),
                ("grum", -5.0, -1.0),
                ("baru", 4.4, -3.4),
                ("pope", 0.4, -5.6),
                ("noble", 5.4, 1.4),
                ("captain", -5.6, 4.6),
                ("granny", 0.6, 5.4),
            ],
            (Ground::Bridge, Side::Human) => &[
                ("lika", -1.6, 2.4),
                ("ryan", 2.4, -1.6),
                ("fio", -4.2, 1.6),
                ("baru", 4.4, -3.4),
                ("captain", -4.6, -3.4),
                ("soldier0", -6.4, 2.4),
                ("soldier1", -6.4, 4.4),
            ],
            (Ground::Bridge, Side::Beast) if joined => &[
                ("buddy", -1.6, 2.4),
                ("envoy", 2.4, -1.6),
                ("grum", -5.0, -1.0),
                ("king", -3.4, -2.8),
                ("fio", -4.2, 1.6),
                ("ox", 4.6, -3.8),
                ("serpent", 0.4, -5.6),
                ("owl", 5.6, 1.2),
                ("tiger", -5.6, 4.6),
                ("sisi", 0.6, 5.4),
                ("armor", 2.6, -5.0),
            ],
            (Ground::Bridge, Side::Beast) => &[
                ("buddy", -1.6, 2.4),
                ("envoy", 2.4, -1.6),
                ("shaman", -3.4, 4.6),
                ("ox", 4.4, -3.4),
                ("sentry0", -4.6, -3.4),
                ("sentry1", -6.4, 2.4),
            ],
            (Ground::Bridge, Side::God) if joined => &[
                ("koyuki", -1.6, 2.4),
                ("sephia", 2.4, -1.6),
                ("king", -3.4, -2.8),
                ("grum", -5.0, -1.0),
                ("dad", 4.6, -3.8),
                ("mom", 5.6, -2.4),
                ("pope", 0.4, -5.6),
                ("tiger", -5.6, 4.6),
                ("kid0", 0.8, 4.8),
                ("alicia", -4.2, 1.8),
            ],
            (Ground::Bridge, Side::God) => &[
                ("koyuki", -1.6, 2.4),
                ("sephia", 2.4, -1.6),
                ("alicia", -4.2, 1.8),
                ("captain", -4.6, -3.4),
                ("soldier0", -6.4, 3.8),
                ("dad", 4.6, -3.8),
                ("kid0", 0.8, 4.8),
            ],
            (Ground::City, Side::Human) => &[
                ("lika", -1.2, 2.6),
                ("ryan", 2.6, -1.2),
                ("baru", -4.6, 2.2),
                ("fio", 2.2, -4.6),
                ("king", -6.4, -2.6),
                ("scholar", -0.4, -6.4),
                ("granny", 5.4, 3.0),
                ("youth", -4.4, 3.8),
                ("noble", -2.4, -4.0),
            ],
            (Ground::City, _) => &[
                ("koyuki", -1.2, 2.6),
                ("sephia", 2.6, -1.2),
                ("king", -6.4, -2.6),
                ("alicia", 2.2, -4.6),
                ("granny", 5.4, 3.0),
                ("knight", -4.6, 2.2),
                ("kid0", -0.4, -6.4),
            ],
            (Ground::Castle, _) => &[
                ("buddy", -1.2, 2.6),
                ("envoy", 2.6, -1.2),
                ("grum", -6.4, -2.6),
                ("chef", -6.0, 1.0),
                ("ox", 5.4, 3.0),
                ("serpent", -4.6, 3.4),
                ("owl", 2.4, -5.4),
            ],
            (Ground::Candles, Side::Human) => &[
                ("pope", -1.6, -1.6),
                ("ryan", 1.4, -1.0),
                ("lika", -1.0, 1.8),
                ("fio", 3.2, -2.4),
            ],
            (Ground::Candles, _) => &[
                ("pope", -1.6, -1.6),
                ("sephia", 1.2, -1.4),
                ("koyuki", -1.2, 1.6),
                ("dad", 3.4, -2.6),
                ("mom", -2.8, 3.2),
            ],
            (_, Side::Human) => &[
                ("lika", -0.6, 2.8),
                ("ryan", 2.8, -0.6),
                ("baru", -3.0, 3.8),
                ("fio", 3.8, -3.0),
                ("pope", 5.2, -1.4),
            ],
            (_, Side::Beast) => &[
                ("buddy", -0.6, 2.8),
                ("envoy", 2.8, -0.6),
                ("ox", 3.8, -3.0),
                ("serpent", -3.0, 3.8),
                ("owl", 5.2, -1.4),
            ],
            (_, Side::God) => &[
                ("koyuki", -0.6, 2.8),
                ("sephia", 2.8, -0.6),
                ("alicia", -3.0, 3.8),
                ("dad", 3.8, -3.0),
                ("mom", 5.2, -1.4),
            ],
        };
        let mut out: Vec<_> = there
            .iter()
            .map(|(id, x, z)| Npc::new(id, *x, *z))
            .collect();
        let mut add = |id: &str, x, z| out.push(Npc::new(id, x, z));
        match (ground, self.side()) {
            (Ground::City, Side::Human) if self.during("guards6", "candles6") => {
                add("guard0", -3.0, 1.0);
                add("guard1", 1.0, -3.0);
            }
            (Ground::Gate, Side::Beast) if self.since("back6") => add("tiger", -2.6, 1.4),
            (Ground::Castle, Side::Beast) if self.since("cold6") => add("tiger", 0.4, -3.4),
            _ => {}
        }
        // The one with the umbrella: by the bed, at the gate, and at the very
        // end of the bridge.
        let shut = match self.side() {
            Side::God => "dark6",
            _ => "wake6",
        };
        match ground {
            Ground::Castle if self.during("room6", "shout6") => add("umbrella", -4.6, -0.6),
            Ground::Gate if self.during("gate6", shut) => add("umbrella", -0.8, -0.8),
            Ground::Bridge if self.step == "tail6" => add("umbrella", 2.6, 5.6),
            _ => {}
        }
        out
    }
    /// Those who turn up at home before the journey.
    pub(super) fn people_with_a_pot(&self) -> Vec<Npc> {
        let mut out = vec![];
        if self.part != 6 || !self.active() || self.reached("river6") {
            return out;
        }
        let mut add = |id: &str, x, z| out.push(Npc::new(id, x, z));
        match self.side() {
            Side::Human => {
                add("ichi", 4.4, 0.6);
                add("ryan", 2.6, -2.8);
                add("taxman", 0.8, 5.0);
            }
            Side::Beast => {
                add("envoy", 2.6, -2.8);
                add("sisi", -5.0, 0.4);
                add("bat", 4.6, 1.0);
            }
            Side::God => add("ichi", 4.4, 0.6),
        }
        out
    }
    /// Helpers beside the hero against the frost.
    pub(super) fn comes_along6(&self, who: &str) -> bool {
        let frost = self.part == 6 && self.step == "frost_fight6";
        let after = |option| frost && self.picked("frost6", option);
        match (who, self.side()) {
            ("ryan", Side::Human) | ("tiger", Side::Beast) => after(0),
            ("fio", Side::Human) | ("sephia", Side::God) => after(1),
            _ => false,
        }
    }
    /// The scenes of the current step; some lines depend on earlier choices.
    pub(super) fn scenes6(&self) -> Vec<String> {
        let step = self.step.as_str();
        let letter = |q: &str| LETTERS[self.picks.get(q).copied().unwrap_or(0) as usize];
        let who = self.form().or(self.agent()).map_or("", Form::id);
        let variant = match step {
            "badge6" => letter("word5"),
            "after6" => letter("soup6"),
            "packed6" | "back6" => who,
            "gate6" => self.leaning(),
            _ => "",
        };
        let chapter = self.chapter();
        [
            step.into(),
            format!("{step}.{variant}"),
            format!("{step}.end"),
        ]
        .into_iter()
        .filter(|scene| !chapter.lines(scene).is_empty())
        .collect()
    }
    /// Everyone who comes and goes during the sixth chapter.
    pub(super) fn cast6(&self) -> &'static [&'static str] {
        match self.side() {
            Side::Human => &[
                "lika", "fio", "baru", "ryan", "ichi", "taxman", "captain", "soldier", "guard",
                "granny", "youth", "scholar", "noble", "king", "pope", "grum", "umbrella",
            ],
            Side::Beast => &[
                "buddy", "shaman", "gob", "sisi", "bat", "envoy", "sentry", "grum", "chef", "ox",
                "serpent", "owl", "tiger", "king", "fio", "armor", "umbrella",
            ],
            Side::God => &[
                "koyuki", "ichi", "dad", "mom", "kid", "alicia", "captain", "soldier", "knight",
                "granny", "sephia", "pope", "king", "grum", "tiger", "umbrella",
            ],
        }
    }
    /// The big pot, in every fight of this chapter.
    pub(super) fn ladle(&self, b: &mut Battle) {
        if self.part != 6 {
            return;
        }
        match self.picks.get("soup6") {
            Some(0) => b.attack_mult *= 1.2,
            Some(1) => {
                b.base_max_hp *= 1.25;
                b.base_hp *= 1.25;
            }
            Some(2) => b.enemies.iter_mut().for_each(|e| e.speed *= 0.85),
            _ => {}
        }
    }
    /// The chair wears its ice, and the agent may shine.
    pub(super) fn ready_frost(&self, fight: Fight, b: &mut Battle) {
        if fight != Fight::Frost {
            return;
        }
        b.ice = Some(ICE);
        if self.side() == Side::God && self.picked("frost6", 0) {
            b.attack_mult *= 1.2;
        }
    }
    /// The scarf in two colours, in every fight from then on.
    pub(crate) fn wrap_up_warm(&self, b: &mut Battle) {
        if self.picked("gift6", 0) {
            b.base_max_hp *= 1.12;
            b.base_hp *= 1.12;
        }
        self.carry_names(b);
    }
    /// The jar of malt sugar: a little more is learned from every fight.
    pub(crate) fn sweeten(&self, exp: u32) -> u32 {
        if self.picked("gift6", 2) {
            exp + exp / 8
        } else {
            exp
        }
    }
}

impl GameState {
    pub(super) fn enter_step6(&mut self) {
        if self.story.part == 6 && self.story.step == "set6" {
            self.town.snow = false;
        }
    }
    pub(super) fn choose6(&mut self, question: &str, option: u8) {
        let s = &mut self.story;
        if ["pot6", "heart6", "road6"].contains(&question) {
            s.weigh(option);
        }
        let side = s.side();
        let town = &mut self.town;
        let bag = &mut self.inventory;
        match (question, option, side) {
            ("pot6" | "heart6" | "road6", 2, _) => s.trust += 1,
            ("pot6", 0, Side::Human) => town.busy = true,
            ("pot6", 0, Side::Beast) => bag.add("bread", 6),
            ("pot6", 1, Side::Human) => bag.add("herb", 12),
            ("pot6", ..) => town.newcomers += 2,
            ("heart6", 0, Side::Human) => bag.gold += 150,
            ("heart6", 0, Side::Beast) => bag.add("potion", 4),
            ("heart6", 0, Side::God) => bag.add("pumpkin", 10),
            ("heart6", 1, Side::Human) => bag.add("meat", 10),
            ("heart6", 1, Side::Beast) => bag.add("herb", 14),
            ("heart6", 1, Side::God) => bag.add("wood", 12),
            ("road6", 0, _) => bag.add("ore", 16),
            ("road6", 1, _) => bag.add("wood", 20),
            _ => {}
        }
    }
}
