//! What the last chapter adds to the rules, for all three stories: rain that
//! hangs in the air, stamps that walk, a scale that is afraid, three endings
//! that are all good ones, and a cat that waits for its name.
use super::{Fight, Form, Ground, Side, Sky, Story, DONE, LETTERS};
use crate::{
    battle::{Battle, Tilt},
    state::GameState,
    world::{Npc, Place, Village},
};

/// Level the fights of the chapter are made for; only told, never asked for.
pub const LEVEL8: u32 = 18;
/// The shop that is always open, the street lamp, and the umbrella stand.
pub const LOOKS: [(f32, f32); 3] = [(-6.0, 1.6), (0.4, 3.8), (1.3, -5.1)];
/// Where the hero stands beside the one with the umbrella, and at dinner.
const BESIDE_HIM: (f32, f32) = (-0.8, -2.6);
const FIRESIDE: (f32, f32) = (1.3, 1.3);
/// And before the great scale, with a free view of the middle.
const IN_THE_HALL: (f32, f32) = (0.6, 2.3);
/// Everything the settlement makes takes a little less time.
const HOME_PACE: f32 = 1.15;
/// More seconds for a run to places far away.
const FAR_AWAY: f32 = 15.0;

type Spot = (&'static str, f32, f32);

/// What the great scale of the temple looks like.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scales {
    /// Broken in the middle, and leaning.
    Leaning,
    /// It has knelt down.
    Resting,
    /// The ending the player chose: a chair, no marks, or only hands.
    Ending(u8),
}

impl Fight {
    /// Not on any road of this world.
    pub fn behind_the_door(self) -> bool {
        matches!(self, Self::Stamps | Self::Scale)
    }
}

impl Story {
    /// Behind the door, in the temple, and back on the mountain.
    pub(super) fn behind_the_door(&self) -> Option<Ground> {
        if self.part != 8 || !self.active() || self.reached("letter8") {
            None
        } else if self.reached("dinner8") {
            Some(Ground::Summit)
        } else if self.reached("scale8") {
            Some(Ground::Temple)
        } else {
            Some(Ground::Crossing)
        }
    }
    pub(super) fn sky8(&self) -> Sky {
        match self.behind_the_door() {
            Some(Ground::Crossing) => Sky::Night,
            Some(Ground::Temple) => Sky::Temple,
            Some(_) if !self.reached("bye8") => Sky::Dusk,
            _ => Sky::Day,
        }
    }
    /// Drops in the air: standing still (false) or falling at last.
    pub fn rain_behind_the_door(&self) -> Option<bool> {
        let here = self.ground() == Ground::Crossing && !self.reached("clear8");
        here.then(|| self.reached("falls8"))
    }
    /// The rain is over, and there is something to see in the sky.
    pub fn one_star(&self) -> bool {
        self.ground() == Ground::Crossing && self.reached("clear8")
    }
    /// The hero has forgotten their own name, until somebody says it.
    pub fn nameless(&self) -> bool {
        self.part == 8 && self.step == "lost8"
    }
    /// For one evening the god sits on a chair and eats.
    pub fn own_body(&self) -> bool {
        self.part == 8 && self.side() == Side::God && self.step == "sweet8"
    }
    /// The one with the umbrella does not turn round yet.
    pub fn looks_away(&self, who: &str) -> bool {
        self.part == 8 && who == "umbrella" && !self.reached("shop8")
    }
    pub fn great_scale(&self) -> Option<Scales> {
        let ending = self.picks.get("end8");
        match ending.filter(|_| self.part == 8) {
            _ if self.part != 8 || self.ground() != Ground::Temple => None,
            Some(end) => Some(Scales::Ending(*end)),
            None if self.reached("calm8") => Some(Scales::Resting),
            None => Some(Scales::Leaning),
        }
    }
    /// The long table on the mountain, with a place for everyone.
    pub fn dinner(&self) -> bool {
        self.part == 8 && self.ground() == Ground::Summit && !self.reached("bye8")
    }
    /// What is left of the crack: a door like any other, on the mountain and
    /// later at home.
    pub fn little_door(&self) -> bool {
        let there = match self.ground() {
            Ground::Temple => "door8",
            Ground::Summit => "bye8",
            Ground::Village | Ground::Den | Ground::Shrine => "letter8",
            _ => return false,
        };
        self.part == 8 && self.reached(there)
    }
    /// The little door at home, as a place that can be visited.
    pub(super) fn door_at_home(&self) -> Option<Place> {
        if !self.little_door() {
            return None;
        }
        let (x, z) = Village::little_door(self.ground())?;
        Some(Place {
            id: "little_door".into(),
            name_key: "building.little_door".into(),
            model: String::new(),
            x,
            z,
            interact: "endings".into(),
        })
    }
    /// The story is over: every ending can be looked at.
    pub fn endings_open(&self) -> bool {
        self.part == 8 && self.step == DONE
    }
    /// Who has come through the door with the hero, and who waits there.
    pub(super) fn people_behind_the_door(&self, ground: Ground) -> Vec<Npc> {
        let with: &[&str] = match self.side() {
            Side::Human => &["ryan"],
            Side::Beast => &["grum"],
            Side::God => &["koyuki", "sephia"],
        };
        let spots: [(f32, f32); 2] = match ground {
            Ground::Crossing if !self.reached("cross8") => [(3.4, 6.4), (6.6, 3.2)],
            Ground::Crossing => [(-3.7, 0.4), (-1.6, 0.8)],
            _ => [(-1.8, 2.6), (2.4, -1.8)],
        };
        let mut out: Vec<_> = with
            .iter()
            .zip(spots)
            .map(|(id, (x, z))| Npc::new(id, x, z))
            .collect();
        let him: Option<Spot> = match ground {
            Ground::Temple if with.len() == 1 => Some(("haru", 2.4, -1.8)),
            Ground::Temple => Some(("haru", -3.6, 0.4)),
            _ if !self.reached("cross8") => None,
            _ if self.reached("falls8") => Some(("haru", -3.4, -3.4)),
            _ => Some(("umbrella", -3.4, -3.4)),
        };
        out.extend(him.map(|(id, x, z)| Npc::new(id, x, z)));
        out
    }
    /// Dinner with everybody, and the morning after it.
    pub(super) fn people_at_dinner(&self) -> Vec<Npc> {
        let mut out = self.people_on_top(Ground::Summit);
        out.retain(|n| n.id != "grum");
        out.push(Npc::new("grum", -0.9, -2.8));
        if !self.reached("gone8") {
            out.push(Npc::new("haru", -2.8, -0.9));
        }
        if let Some(agent) = self.agent().filter(|_| self.own_body()) {
            out.push(Npc::new(agent.id(), 0.6, 3.6));
        }
        out
    }
    /// Helpers beside the hero behind the door; the others are not there.
    pub(super) fn comes_along8(&self, who: &str) -> bool {
        let after = |option| self.step == "scale_fight8" && self.picked("face8", option);
        match (who, self.side()) {
            ("ryan", Side::Human) | ("grum", Side::Beast) => {
                self.step == "stamp_fight8" || after(0)
            }
            ("haru", _) => after(1),
            _ => false,
        }
    }
    /// The scenes of the current step; some lines depend on earlier choices.
    pub(super) fn scenes8(&self) -> Vec<String> {
        let step = self.step.as_str();
        let variant = match step {
            "dinner8" | "sweet8" => self.leaning(),
            "ending8" => LETTERS[self.picks.get("end8").copied().unwrap_or(0) as usize],
            _ => "",
        };
        let chapter = self.chapter();
        [step.into(), format!("{step}.{variant}")]
            .into_iter()
            .filter(|scene| !chapter.lines(scene).is_empty())
            .collect()
    }
    /// Everyone who comes and goes during the last chapter.
    pub(super) fn cast8(&self) -> &'static [&'static str] {
        match self.side() {
            Side::Human => &[
                "ryan", "umbrella", "haru", "lika", "fio", "baru", "villager", "chief", "captain",
                "soldier", "sentry", "granny", "scholar", "king", "grum", "ox",
            ],
            Side::Beast => &[
                "grum", "umbrella", "haru", "buddy", "shaman", "sisi", "bat", "envoy", "chef",
                "ox", "serpent", "owl", "tiger", "king", "armor", "captain", "soldier",
            ],
            Side::God => &[
                "koyuki", "sephia", "umbrella", "haru", "ichi", "dad", "mom", "kid", "alicia",
                "knight", "granny", "pope", "grum", "ox", "tiger", "fishman", "oldtree", "noah",
                "guru", "mira",
            ],
        }
    }
    /// What the hero holds on to, in every fight of this chapter.
    pub(super) fn hold_on(&self, b: &mut Battle) {
        if self.part != 8 {
            return;
        }
        match self.picks.get("hold8") {
            Some(0) => b.attack_mult *= 1.2,
            Some(1) => {
                b.base_max_hp *= 1.25;
                b.base_hp *= 1.25;
            }
            Some(2) => b.drag_seconds += 0.5,
            _ => {}
        }
    }
    /// It leans when it is hit from one side only.
    pub(super) fn ready_scale(&self, fight: Fight, b: &mut Battle) {
        if fight != Fight::Scale {
            return;
        }
        b.tilt = Some(Tilt::default());
        if self.side() == Side::God && self.picked("face8", 0) {
            b.attack_mult *= 1.2;
        }
    }
    /// From one place to the next with friends: every blow is stronger.
    pub(super) fn on_the_road(&self, b: &mut Battle) {
        if self.picked("days8", 1) {
            b.attack_mult *= 1.1;
        }
    }
    /// Somebody stays at home and helps.
    pub(crate) fn home_pace(&self) -> f32 {
        if self.picked("days8", 0) {
            HOME_PACE
        } else {
            1.0
        }
    }
    pub(crate) fn far_away(&self) -> f32 {
        if self.picked("days8", 2) {
            FAR_AWAY
        } else {
            0.0
        }
    }
    /// The agent whose body the god has, or the god's own for one evening.
    pub(super) fn lent_body(&self) -> Option<Form> {
        self.agent().filter(|_| !self.own_body())
    }
}

impl GameState {
    pub(super) fn enter_step8(&mut self) {
        if self.story.part != 8 {
            return;
        }
        let spot = match self.story.step.as_str() {
            "cross8" | "shop8" | "faded8" => BESIDE_HIM,
            "scale8" | "calm8" => IN_THE_HALL,
            "dinner8" | "bye8" => FIRESIDE,
            // Whoever reads the letter stands in front of the door.
            "letter8" => match Village::little_door(self.story.ground()) {
                Some((x, z)) => (x + 1.9, z + 1.9),
                None => return,
            },
            _ => return,
        };
        (self.village.player_x, self.village.player_z) = spot;
    }
    pub(super) fn choose8(&mut self, question: &str, option: u8) {
        let s = &mut self.story;
        if ["give8", "back8"].contains(&question) {
            s.weigh(option);
        }
        let side = s.side();
        let town = &mut self.town;
        let bag = &mut self.inventory;
        match (question, option, side) {
            ("give8" | "back8", 2, _) => s.trust += 1,
            ("give8", 0, _) => bag.add("bread", 12),
            ("give8", 1, _) => bag.add("herb", 16),
            ("back8", 0, Side::God) => bag.add("pumpkin", 10),
            ("back8", 1, Side::God) => bag.add("wood", 20),
            ("back8", 0, _) => town.first_crop = true,
            ("back8", 1, _) => bag.add("stew", 4),
            _ => {}
        }
    }
    /// The ending on screen: just chosen, or being looked at again.
    pub fn ending_heard(&self) -> Option<u8> {
        let said = self.dialogue.as_ref().and_then(|d| {
            d.lines.iter().find_map(|l| {
                (0..3u8).find(|&i| {
                    let which = LETTERS[i as usize];
                    ["end8", "ending8"]
                        .iter()
                        .any(|s| l.text_key.contains(&format!(".{s}.{which}.")))
                })
            })
        });
        // Nothing is said on the walk out of the hall.
        let leaving = self.story.part == 8 && self.story.step == "door8";
        said.or_else(|| self.story.picks.get("end8").copied().filter(|_| leaving))
    }
    /// Another look at one of the three endings, at the little door.
    pub fn watch_ending(&mut self, option: u8) {
        if !self.story.endings_open() || self.dialogue.is_some() || option > 2 {
            return;
        }
        let which = LETTERS[option as usize];
        self.show(&[format!("end8.{which}"), format!("ending8.{which}")]);
    }
}
