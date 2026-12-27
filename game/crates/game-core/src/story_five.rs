//! What the fifth chapter adds to the rules, for all three stories: two cities
//! and a broken bridge, the suit of armour that was called instead of somebody,
//! and what is taken home from there.
use super::{Fight, Form, Ground, Side, Sky, Story, LETTERS};
use crate::{battle::Battle, state::GameState, world::Npc};

/// Level the fights of the chapter are made for; only told, never asked for.
pub const LEVEL5: u32 = 12;

type Spot = (&'static str, f32, f32);

impl Story {
    /// Away from home: the bridge, one of the two cities, or under both.
    pub(super) fn abroad(&self) -> Option<Ground> {
        if self.part != 5 {
            return None;
        }
        let side = self.side();
        let (bridge, city) = match side {
            Side::Human => ("queue5", "study5"),
            Side::Beast | Side::God => ("river5", "city5"),
        };
        let under = match side {
            Side::Human => ("night5", "morning5"),
            Side::Beast => ("gate5", "gift5"),
            Side::God => ("night5", "gift5"),
        };
        let inside = match side {
            Side::Beast => Ground::Castle,
            _ => Ground::City,
        };
        if self.during(bridge, city) {
            Some(Ground::Bridge)
        } else if self.during(under.0, under.1) {
            Some(Ground::Gate)
        } else if side == Side::God && self.since("gift5") && self.active() {
            // The stall is packed up where it stood.
            Some(Ground::Bridge)
        } else if self.during(city, "chapter5") || self.step == "chapter5" {
            Some(inside)
        } else {
            None
        }
    }
    pub(super) fn sky5(&self) -> Sky {
        let evening = self.side() != Side::Human && self.ground() == Ground::Bridge;
        if self.ground() == Ground::Gate || self.since("sleep5") && self.active() {
            Sky::Night
        } else if evening {
            Sky::Dusk
        } else {
            Sky::Day
        }
    }
    /// Who is there, wherever the way leads.
    pub(super) fn people_abroad(&self, ground: Ground) -> Vec<Npc> {
        let there: &[Spot] = match (ground, self.side()) {
            (Ground::Bridge, Side::Human) => &[
                ("lika", -1.6, 2.4),
                ("ryan", 2.4, -1.6),
                ("fio", -3.4, 4.4),
                ("baru", 4.4, -3.4),
                ("taxman", -0.6, -1.0),
                ("sentry", -5.6, -5.0),
                ("granny", 0.6, 5.4),
            ],
            (Ground::Bridge, Side::Beast) => &[
                ("buddy", -1.6, 2.4),
                ("envoy", 2.4, -1.6),
                ("shaman", -3.4, 4.4),
                ("sisi", 4.4, -3.4),
                ("sentry", -5.6, -4.6),
                ("kid0", -6.8, 1.0),
            ],
            (Ground::Bridge, Side::God) => &[
                ("koyuki", -1.6, 2.4),
                ("dad", -5.4, -3.4),
                ("mom", -3.6, -4.8),
                ("kid0", 4.8, -3.6),
                ("villager", -4.2, 4.6),
            ],
            (Ground::City, Side::Human) => &[
                ("lika", -1.2, 2.6),
                ("ryan", 2.6, -1.2),
                ("baru", -4.6, 2.2),
                ("fio", 2.2, -4.6),
                ("king", -3.0, -3.0),
                ("scholar", -6.0, -0.6),
                ("pope", -0.6, -6.0),
            ],
            (Ground::City, _) => &[
                ("koyuki", -1.2, 2.6),
                ("alicia", 2.6, -1.2),
                ("knight", -6.0, -0.6),
                ("granny", -4.6, 2.2),
                ("kid0", 2.2, -4.6),
                ("sephia", -3.0, -3.0),
            ],
            (Ground::Castle, _) => &[
                ("buddy", -1.2, 2.6),
                ("envoy", 2.6, -1.2),
                ("grum", -3.0, -3.0),
                ("chef", -6.0, 1.0),
                ("ox", -4.6, 3.4),
                ("serpent", 1.0, -6.0),
                ("owl", 3.4, -4.6),
                ("tiger", 6.4, -5.6),
            ],
            (_, Side::Human) => &[
                ("lika", -0.6, 2.8),
                ("ryan", 2.8, -0.6),
                ("baru", -3.0, 3.8),
                ("fio", 3.8, -3.0),
            ],
            (_, Side::Beast) => &[
                ("buddy", -0.6, 2.8),
                ("envoy", 2.8, -0.6),
                ("grum", -3.0, 3.8),
                ("ox", 3.8, -3.0),
            ],
            (_, Side::God) => &[
                ("koyuki", -0.6, 2.8),
                ("sephia", 2.8, -0.6),
                ("alicia", -3.0, 3.8),
            ],
        };
        let mut out: Vec<_> = there
            .iter()
            .map(|(id, x, z)| Npc::new(id, *x, *z))
            .collect();
        // The armour from the night on, and the one with the umbrella at the gate.
        if ground == Ground::Gate && self.during("night5", "gate5") {
            out.push(Npc::new("armor", -1.4, -1.4));
        }
        if ground == Ground::Castle && self.during("night5", "gift5") {
            out.push(Npc::new("armor", -1.4, -1.4));
        }
        if ground == Ground::Gate && self.during("gate5", "bridge5") {
            out.push(Npc::new("umbrella", -0.8, -0.8));
        }
        out
    }
    /// Those who turn up at home before the journey.
    pub(super) fn people_before_the_road(&self) -> Vec<Npc> {
        let mut out = vec![];
        if self.part != 5 || !self.active() || self.since("set5") {
            return out;
        }
        let mut add = |id: &str, x, z| out.push(Npc::new(id, x, z));
        add("ichi", 4.4, 0.6);
        match self.side() {
            Side::Human => add("ryan", 2.6, -2.8),
            Side::Beast => {
                add("envoy", 2.6, -2.8);
                add("sisi", -5.0, 0.4);
            }
            Side::God => {}
        }
        out
    }
    /// Helpers beside the hero against the armour.
    pub(super) fn comes_along5(&self, who: &str) -> bool {
        let armor = self.part == 5 && self.step == "armor_fight5";
        let after = |option| armor && self.picked("armor5", option);
        match (who, self.side()) {
            ("ryan", Side::Human) | ("envoy", Side::Beast) => after(0),
            ("alicia", Side::God) => after(1),
            _ => false,
        }
    }
    /// The scenes of the current step; some lines depend on earlier choices.
    pub(super) fn scenes5(&self) -> Vec<String> {
        let step = self.step.as_str();
        let letter = |q: &str| LETTERS[self.picks.get(q).copied().unwrap_or(0) as usize];
        let agent = self.agent().map_or("", Form::id);
        let form = self.form().map_or("", Form::id);
        let around = |middle: String| vec![step.into(), middle, format!("{step}.end")];
        let after = |question: &str| {
            vec![
                format!("{step}.{}", letter(question)),
                format!("{step}.end"),
            ]
        };
        match (step, self.side()) {
            ("leave5" | "test52", Side::God) if step == "leave5" => {
                vec![step.into(), format!("{step}.{agent}")]
            }
            ("test52", Side::God) => vec![step.into(), format!("{step}.{agent}")],
            ("badge5", _) => vec![format!("badge5.{}", letter("plate"))],
            ("study5", Side::Human) => after("mural"),
            ("open5", _) => after("chair"),
            ("city5", Side::Beast) => vec![step.into(), format!("city5.{form}")],
            ("gate5", _) => around(format!("gate5.{}", self.leaning())),
            _ => vec![step.into()],
        }
    }
    /// Everyone who comes and goes during the fifth chapter.
    pub(super) fn cast5(&self) -> &'static [&'static str] {
        match self.side() {
            Side::Human => &[
                "lika", "fio", "baru", "ryan", "ichi", "taxman", "sentry", "granny", "king",
                "scholar", "pope", "armor", "umbrella",
            ],
            Side::Beast => &[
                "buddy", "shaman", "gob", "sisi", "envoy", "ichi", "sentry", "kid", "grum", "chef",
                "ox", "serpent", "owl", "tiger", "armor", "umbrella",
            ],
            Side::God => &[
                "koyuki", "ichi", "dad", "mom", "kid", "alicia", "knight", "granny", "sephia",
                "armor", "umbrella",
            ],
        }
    }
    /// How the lunch, or the last thing packed, helps in this chapter.
    pub(super) fn pack(&self, b: &mut Battle) {
        if self.part != 5 {
            return;
        }
        match self.picks.get("bag5") {
            Some(0) => b.attack_mult *= 1.2,
            Some(1) => b.mending += 0.008,
            Some(2) => b.drag_seconds += 1.0,
            _ => {}
        }
    }
    /// What was taken home from the city, in every fight from then on.
    pub(crate) fn ring_and_glow(&self, b: &mut Battle) {
        match self.picks.get("gift5") {
            Some(0) => b.opening = 1.5,
            Some(1) => b.channels.iter_mut().for_each(|c| c.energy = 2),
            _ => {}
        }
    }
    /// What the armour of the chapter is weak to and who makes it weaker.
    pub(super) fn ready_armor(&self, fight: Fight, b: &mut Battle) {
        if fight != Fight::Armor {
            return;
        }
        b.seeking = true;
        // Somebody else hits harder, too.
        if self.side() == Side::God && self.picked("armor5", 0) {
            b.attack_mult *= 1.2;
        }
    }
}

impl GameState {
    pub(super) fn enter_step5(&mut self) {
        if self.story.part == 5 && self.story.step == "set5" {
            self.town.snow = false;
        }
    }
    pub(super) fn choose5(&mut self, question: &str, option: u8) {
        let s = &mut self.story;
        if ["gates5", "word5", "bridge5"].contains(&question) {
            s.weigh(option);
        }
        let side = s.side();
        let town = &mut self.town;
        let bag = &mut self.inventory;
        match (question, option) {
            ("gates5" | "word5" | "bridge5", 2) => s.trust += 1,
            ("gates5", 0) => town.busy = true,
            ("gates5", 1) if side == Side::Human => bag.add("wood", 10),
            ("gates5", 1) if side == Side::Beast => town.newcomers += 2,
            ("gates5", 1) => bag.add("pumpkin", 10),
            ("word5", 0) if side == Side::God => town.newcomers += 2,
            ("word5", 0) => bag.add("potion", 4),
            ("word5", 1) => bag.add("herb", 12),
            ("bridge5", 0) => bag.add("ore", 12),
            ("bridge5", 1) => bag.add("wood", 16),
            _ => {}
        }
    }
}
