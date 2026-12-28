//! What the seventh chapter adds to the rules, for all three stories: a
//! mountain top full of people, things that nobody remembers, a white shape
//! that forgets on purpose, and a dragon that has grown.
use super::{Fight, Form, Ground, Side, Sky, Story, LETTERS};
use crate::{
    battle::{Battle, FORGET_FIRST},
    rng::Rng,
    state::GameState,
    world::Npc,
};

/// Level the fights of the chapter are made for; only told, never asked for.
pub const LEVEL7: u32 = 16;
/// Where three things have come down from the sky.
pub const FALLEN: [(f32, f32); 3] = [(-6.4, -1.4), (-1.4, -6.4), (1.6, 0.4)];
/// Where the hero stands once everybody has sat down.
const FIRESIDE: (f32, f32) = (1.3, 1.3);

type Spot = (&'static str, f32, f32);

impl Story {
    /// Breakfast on the bridge, and later the mountain in the north.
    pub(super) fn on_top(&self) -> Option<Ground> {
        if self.part != 7 || !self.active() {
            None
        } else if self.reached("top7") {
            Some(Ground::Summit)
        } else if !self.reached("supply7") {
            Some(Ground::Bridge)
        } else {
            None
        }
    }
    pub(super) fn sky7(&self) -> Sky {
        if self.during("camp7", "fly7") {
            Sky::Night
        } else if self.during("dusk7", "camp7") || self.step == "fly7" {
            Sky::Dusk
        } else {
            Sky::Day
        }
    }
    /// How far the crack has opened: a line, a wide gap, a door.
    pub fn crack(&self) -> Option<u8> {
        if self.part != 7 || self.ground() != Ground::Summit {
            None
        } else if self.reached("door7") {
            Some(2)
        } else {
            Some(self.reached("dusk7") as u8)
        }
    }
    /// The small dragon wanted to shelter more people than it could.
    pub fn dragon_grown(&self) -> bool {
        self.part > 7 || self.part == 7 && self.reached("grown7")
    }
    /// On its back, on the way to the door.
    pub fn takes_off(&self) -> bool {
        self.part == 7 && self.step == "fly7"
    }
    /// Which of the fallen things (0 to 2) still have no name.
    pub fn unnamed(&self, which: usize) -> bool {
        let named = ["name71", "name72", "name73"];
        self.during("fall7", named[which % 3])
    }
    /// Who has come to breakfast, or up the mountain.
    pub(super) fn people_on_top(&self, ground: Ground) -> Vec<Npc> {
        let there: &[Spot] = match (ground, self.side()) {
            (Ground::Bridge, Side::Human) => &[
                ("lika", -1.6, 2.4),
                ("ryan", 2.4, -1.6),
                ("fio", -4.2, 1.6),
                ("king", -3.4, -2.8),
                ("grum", -5.0, -1.0),
                ("baru", 4.4, -3.4),
                ("villager", 0.4, -5.6),
                ("scholar", 5.4, 1.4),
                ("captain", -5.6, 4.6),
                ("granny", 0.6, 5.4),
            ],
            (Ground::Bridge, Side::Beast) => &[
                ("buddy", -1.6, 2.4),
                ("envoy", 2.4, -1.6),
                ("grum", -5.0, -1.0),
                ("king", -3.4, -2.8),
                ("gob0", -3.0, 3.8),
                ("ox", 4.6, -3.8),
                ("serpent", 0.4, -5.6),
                ("owl", 5.6, 1.2),
                ("tiger", -5.6, 4.6),
                ("sisi", 0.6, 5.4),
                ("bat", 2.6, -5.0),
            ],
            (Ground::Bridge, Side::God) => &[
                ("koyuki", -1.6, 2.4),
                ("sephia", 2.4, -1.6),
                ("king", -3.4, -2.8),
                ("grum", -5.0, -1.0),
                ("dad", 4.6, -3.8),
                ("mom", 5.6, -2.4),
                ("knight", 0.4, -5.6),
                ("gob0", -5.6, 4.6),
                ("kid0", 0.8, 4.8),
                ("alicia", -4.2, 1.8),
            ],
            (_, Side::Human) => &[
                ("lika", -1.6, 2.6),
                ("ryan", 2.6, -1.6),
                ("fio", -3.4, 0.8),
                ("baru", 0.8, -3.4),
                ("scholar", -4.8, 2.4),
                ("captain", -3.4, 4.0),
                ("king", -6.6, 0.8),
                ("soldier0", -6.4, 3.8),
                ("granny", -0.4, 5.0),
                ("chief", 1.6, 5.6),
                ("ox", 2.4, -4.8),
                ("grum", 4.0, -3.4),
                ("sentry0", 0.8, -6.6),
                ("sentry1", 3.8, -6.4),
                ("villager", 5.0, -0.6),
            ],
            (_, Side::Beast) => &[
                ("buddy", -1.6, 2.6),
                ("grum", 2.6, -1.6),
                ("bat", -3.4, 0.8),
                ("envoy", 4.0, -3.4),
                ("owl", 0.8, -3.4),
                ("ox", 2.4, -4.8),
                ("tiger", 0.8, -6.6),
                ("serpent", 3.8, -6.4),
                ("chef", 5.0, -0.6),
                ("sisi", -0.4, 5.0),
                ("shaman", 1.6, 5.6),
                ("soldier0", -4.8, 2.4),
                ("captain", -3.4, 4.0),
                ("king", -6.6, 0.8),
                ("armor", -6.4, 3.8),
            ],
            (_, Side::God) => &[
                ("koyuki", -1.6, 2.6),
                ("sephia", 2.6, -1.6),
                ("dad", -3.4, 0.8),
                ("mom", -4.8, 2.4),
                ("alicia", -3.4, 4.0),
                ("pope", -6.6, 0.8),
                ("knight", -6.4, 3.8),
                ("kid0", -0.4, 5.0),
                ("granny", 1.6, 5.6),
                ("ichi", 0.8, -3.4),
                ("ox", 2.4, -4.8),
                ("grum", 4.0, -3.4),
                ("tiger", 0.8, -6.6),
                ("fishman", 5.0, -0.6),
            ],
        };
        let mut out: Vec<_> = there
            .iter()
            .map(|(id, x, z)| Npc::new(id, *x, *z))
            .collect();
        if ground == Ground::Summit {
            // Those from the woods take a little longer.
            if self.side() == Side::God && self.reached("dusk7") {
                out.push(Npc::new("oldtree", 5.8, -6.6));
            }
            if self.step == "door7" {
                out.push(Npc::new("umbrella", Self::PILLAR.0, Self::PILLAR.1));
            }
        }
        out
    }
    /// The broken pillar of the great scale; the door opens above it.
    pub const PILLAR: (f32, f32) = (-5.0, -5.0);
    /// Those who turn up at home while the rice is cooked.
    pub(super) fn people_with_rice(&self) -> Vec<Npc> {
        if self.part != 7 || !self.active() || self.on_top().is_some() {
            return vec![];
        }
        let there: &[Spot] = match self.side() {
            Side::Human => &[("ichi", 4.4, 0.6), ("ryan", 2.6, -2.8)],
            Side::Beast => &[("sisi", -5.0, 0.4), ("bat", 4.6, 1.0)],
            Side::God => &[("ichi", 4.4, 0.6)],
        };
        there
            .iter()
            .map(|(id, x, z)| Npc::new(id, *x, *z))
            .collect()
    }
    /// Helpers beside the hero against the white shape.
    pub(super) fn comes_along7(&self, who: &str) -> bool {
        let blank = self.part == 7 && self.step == "blank_fight7";
        let after = |option| blank && self.picked("face7", option);
        match (who, self.side()) {
            ("ryan", Side::Human) | ("owl", Side::Beast) => after(0),
            ("fio", Side::Human) | ("sephia", Side::God) => after(1),
            _ => false,
        }
    }
    /// The scenes of the current step; some lines depend on earlier choices.
    pub(super) fn scenes7(&self) -> Vec<String> {
        let step = self.step.as_str();
        let letter = |q: &str| LETTERS[self.picks.get(q).copied().unwrap_or(0) as usize];
        let variant = match step {
            "fall7" => letter("road6"),
            "packed7" | "grown7" => self.form().or(self.agent()).map_or("", Form::id),
            "door7" => self.leaning(),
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
    /// Everyone who comes and goes during the seventh chapter.
    pub(super) fn cast7(&self) -> &'static [&'static str] {
        match self.side() {
            Side::Human => &[
                "lika", "fio", "baru", "ryan", "ichi", "villager", "chief", "captain", "soldier",
                "sentry", "granny", "scholar", "king", "grum", "ox", "umbrella",
            ],
            Side::Beast => &[
                "buddy", "shaman", "gob", "sisi", "bat", "envoy", "grum", "chef", "ox", "serpent",
                "owl", "tiger", "king", "armor", "captain", "soldier", "umbrella",
            ],
            Side::God => &[
                "koyuki", "ichi", "dad", "mom", "kid", "alicia", "knight", "granny", "sephia",
                "pope", "king", "grum", "ox", "tiger", "gob", "fishman", "oldtree", "umbrella",
            ],
        }
    }
    /// The rice balls, in every fight of this chapter.
    pub(super) fn unwrap_rice(&self, b: &mut Battle) {
        if self.part != 7 {
            return;
        }
        match self.picks.get("rice7") {
            Some(0) => b.attack_mult *= 1.2,
            Some(1) => {
                b.base_max_hp *= 1.25;
                b.base_hp *= 1.25;
            }
            Some(2) => b.drag_seconds += 0.5,
            _ => {}
        }
    }
    /// It makes orbs forget what they are, and the agent may shine.
    pub(super) fn ready_blank(&self, fight: Fight, b: &mut Battle, rng: &mut Rng) {
        if fight != Fight::Blank {
            return;
        }
        b.forget = Some((FORGET_FIRST, Rng::new(rng.below(1 << 32))));
        if self.side() == Side::God && self.picked("face7", 0) {
            b.attack_mult *= 1.2;
        }
    }
    /// A handkerchief with a name on it, or a flag with a thousand of them.
    pub(super) fn carry_names(&self, b: &mut Battle) {
        if self.picked("gift7", 0) {
            b.basic_mult *= 1.2;
        }
        if self.picked("gift7", 2) {
            b.chain += 0.05;
        }
        self.on_the_road(b);
    }
}

impl GameState {
    pub(super) fn enter_step7(&mut self) {
        if self.story.part != 7 {
            return;
        }
        // Evening comes, and everybody finds a place around the fire.
        if ["dusk7", "camp7"].contains(&self.story.step.as_str()) {
            (self.village.player_x, self.village.player_z) = FIRESIDE;
        }
    }
    pub(super) fn choose7(&mut self, question: &str, option: u8) {
        let s = &mut self.story;
        if ["lamp7", "who7", "watch7"].contains(&question) {
            s.weigh(option);
        }
        let side = s.side();
        let town = &mut self.town;
        let bag = &mut self.inventory;
        match (question, option, side) {
            ("lamp7" | "who7" | "watch7", 2, _) => s.trust += 1,
            ("lamp7", 0, Side::Beast) => town.first_crop = true,
            ("lamp7", 0, _) => bag.add("ore", 16),
            ("lamp7", 1, Side::Beast) => town.busy = true,
            ("lamp7", 1, _) => bag.add("bread", 8),
            ("who7", 0, Side::Human) => town.first_crop = true,
            ("who7", 0, Side::Beast) => bag.gold += 150,
            ("who7", 0, Side::God) => bag.add("pumpkin", 10),
            ("who7", 1, Side::Human) => bag.add("stew", 4),
            ("who7", 1, Side::Beast) => bag.add("meat", 12),
            ("who7", 1, Side::God) => bag.add("wood", 20),
            ("watch7", 0, _) => bag.add("bread", 12),
            ("watch7", 1, _) => bag.add("herb", 16),
            _ => {}
        }
    }
}
