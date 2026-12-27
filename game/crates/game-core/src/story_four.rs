//! What the fourth chapter adds to the rules, for all three stories: what lies
//! behind the door in the north, the lunch that is taken along, and the plate
//! of the keepers.
use super::{Form, Ground, Side, Sky, Story, LETTERS};
use crate::{battle::Battle, state::GameState, world::Npc};

/// Level the fights of the chapter are made for; only told, never asked for.
pub const LEVEL4: u32 = 10;
/// Three places on the way down the stairs: notices, crossroads or lamps.
pub const NOTICES: [(f32, f32); 3] = [(3.6, 4.6), (-2.8, 1.8), (-0.6, -4.6)];

type Spot = (&'static str, f32, f32);

impl Story {
    /// The stairs, the room and the round door, or the way there.
    pub(super) fn below(&self) -> Option<Ground> {
        if self.part != 4 {
            return None;
        }
        // Each story ends its way back up in its own manner.
        let up = match self.side() {
            Side::Human => "supper4",
            Side::Beast => "umbrella4",
            Side::God => "home4",
        };
        if self.during("walk4", "read1") || self.human() && self.during("supper4", "umbrella4") {
            Some(Ground::Ruins)
        } else if self.during("read1", "room4") {
            Some(Ground::Hall)
        } else if self.during("room4", "deep4") {
            Some(Ground::Room)
        } else if self.during("deep4", up) {
            Some(Ground::Deep)
        } else {
            None
        }
    }
    pub(super) fn sky4(&self) -> Sky {
        if self.during("deep4", "close4") || self.since("umbrella4") {
            Sky::Night
        } else if matches!(self.ground(), Ground::Hall | Ground::Room | Ground::Deep)
            || self.step == "supper4"
        {
            Sky::Dusk
        } else {
            Sky::Day
        }
    }
    /// Who goes along, wherever the way leads.
    pub(super) fn people_below(&self, ground: Ground) -> Vec<Npc> {
        let there: &[Spot] = match (ground, self.side()) {
            (Ground::Ruins, Side::Human) => &[
                ("captain", -5.4, -1.6),
                ("envoy", -1.6, -5.4),
                ("ryan", 0.4, -3.4),
                ("lika", -3.0, 1.6),
                ("baru", -1.2, 1.4),
                ("ichi", 2.2, -1.0),
            ],
            (Ground::Ruins, Side::Beast) => &[
                ("captain", -5.4, -1.6),
                ("envoy", -1.6, -5.4),
                ("buddy", -3.0, 1.6),
                ("shaman", -1.2, 1.4),
                ("sisi", 0.4, -3.4),
                ("ichi", 2.2, -1.0),
            ],
            (Ground::Ruins, Side::God) => &[
                ("captain", -5.4, -1.6),
                ("envoy", -1.6, -5.4),
                ("koyuki", -3.0, 1.6),
                ("alicia", -1.2, 1.4),
                ("ichi", 2.2, -1.0),
            ],
            (Ground::Hall, Side::Human) => &[
                ("captain", -5.8, -0.6),
                ("envoy", -0.6, -5.8),
                ("baru", -6.0, -3.6),
                ("lika", 1.4, 2.8),
                ("ryan", 4.8, 1.4),
                ("ichi", 1.6, -1.0),
            ],
            (Ground::Hall, Side::Beast) => &[
                ("captain", -5.8, -0.6),
                ("envoy", -0.6, -5.8),
                ("shaman", -6.0, -3.6),
                ("buddy", 1.4, 2.8),
                ("sisi", 4.8, 1.4),
                ("ichi", 1.6, -1.0),
            ],
            (Ground::Hall, Side::God) => &[
                ("captain", -5.8, -0.6),
                ("envoy", -0.6, -5.8),
                ("alicia", -6.0, -3.6),
                ("koyuki", 1.4, 2.8),
                ("ichi", 1.6, -1.0),
            ],
            (Ground::Room, Side::Human) => &[("lika", -0.6, 2.0), ("ryan", 2.6, -0.4)],
            (Ground::Room, Side::Beast) => &[("buddy", -0.6, 2.0), ("envoy", 2.6, -0.4)],
            (Ground::Room, Side::God) => &[("koyuki", -0.6, 2.0), ("sephia", 2.6, -0.4)],
            (_, Side::Human) => &[
                ("captain", -4.8, 1.6),
                ("envoy", 1.6, -4.8),
                ("lika", -0.8, 2.4),
                ("ryan", 2.4, -0.8),
            ],
            (_, Side::Beast) => &[
                ("captain", -4.8, 1.6),
                ("envoy", 1.6, -4.8),
                ("buddy", -0.8, 2.4),
                ("gob", 2.4, -0.8),
            ],
            (_, Side::God) => &[
                ("captain", -4.8, 1.6),
                ("envoy", 1.6, -4.8),
                ("koyuki", -0.8, 2.4),
                ("sephia", 2.4, -0.8),
            ],
        };
        let mut out: Vec<_> = there
            .iter()
            .map(|(id, x, z)| Npc::new(id, *x, *z))
            .collect();
        // The one from the past life stands in front of the round door.
        if ground == Ground::Deep && self.during("deep4", "close4") {
            out.push(Npc::new("shadow", -0.2, -0.2));
        }
        out
    }
    /// Those who turn up at home in spring, and the one with the umbrella.
    pub(super) fn people_of_spring(&self) -> Vec<Npc> {
        let mut out = vec![];
        if self.part != 4 {
            return out;
        }
        let mut add = |id: &str, x, z| out.push(Npc::new(id, x, z));
        // He picked a name, and is called by it from then on.
        if self.step == "melt" {
            add("cloak", 4.4, 0.6);
        } else if self.during("lunch4", "walk4") {
            add("ichi", 4.4, 0.6);
        }
        if self.human() && self.during("melt", "lunch4") {
            add("stonefolk0", 4.6, -2.0);
            add("stonefolk1", 5.6, -1.2);
        }
        if self.step == "umbrella4" {
            add("umbrella", 0.8, -2.8);
        }
        out
    }
    /// Helpers beside the hero against the shadow.
    pub(super) fn comes_along4(&self, who: &str) -> bool {
        let shadow = self.part == 4 && self.step == "shadow_fight";
        let after = |option| shadow && self.picked("shadow", option);
        match (who, self.side()) {
            ("ryan", Side::Human) | ("captain", Side::Beast) => after(0),
            ("sephia", Side::God) => after(1),
            _ => false,
        }
    }
    /// The scenes of the current step; some lines depend on earlier choices.
    pub(super) fn scenes4(&self) -> Vec<String> {
        let step = self.step.as_str();
        let letter = |q: &str| LETTERS[self.picks.get(q).copied().unwrap_or(0) as usize];
        let around = |middle: String| vec![step.into(), middle, format!("{step}.end")];
        match (step, self.side()) {
            ("melt", _) => vec![
                step.into(),
                format!("melt.feast.{}", letter("feast")),
                "melt.mid".into(),
                format!("melt.whither.{}", letter("whither")),
                "melt.end".into(),
            ],
            ("packed4", _) => vec![format!("packed4.{}", letter("winter"))],
            ("gate4", Side::God) => around(format!("gate4.shawl.{}", letter("shawl"))),
            ("deep4", Side::Beast) => around(format!("deep4.{}", self.form().map_or("", Form::id))),
            ("umbrella4", _) => around(format!("umbrella4.{}", self.leaning())),
            _ => vec![step.into()],
        }
    }
    /// Everyone who comes and goes during the fourth chapter.
    pub(super) fn cast4(&self) -> &'static [&'static str] {
        match self.side() {
            Side::Human => &[
                "lika",
                "fio",
                "baru",
                "ryan",
                "envoy",
                "captain",
                "cloak",
                "ichi",
                "stonefolk",
                "shadow",
                "umbrella",
            ],
            Side::Beast => &[
                "buddy", "shaman", "gob", "sisi", "bat", "envoy", "captain", "cloak", "ichi",
                "shadow", "umbrella",
            ],
            Side::God => &[
                "koyuki", "envoy", "alicia", "sephia", "captain", "cloak", "ichi", "shadow",
                "umbrella",
            ],
        }
    }
    /// What the lunch does in the fights of this chapter.
    pub(super) fn feed(&self, b: &mut Battle) {
        if self.part != 4 {
            return;
        }
        match self.picks.get("lunch4") {
            Some(0) => {
                b.base_max_hp *= 1.2;
                b.base_hp = b.base_max_hp;
            }
            Some(1) => b.mending += 0.008,
            Some(2) => b.drag_seconds += 1.0,
            _ => {}
        }
    }
    /// What the plate of the keepers does, in every fight from then on.
    pub(crate) fn guard_with_plate(&self, b: &mut Battle) {
        match self.picks.get("plate") {
            Some(0) => b.base_damage_mult *= 0.9,
            Some(1) => b.slow_left = 6.0,
            Some(2) => b.drag_seconds += 0.5,
            _ => {}
        }
    }
}

impl GameState {
    pub(super) fn enter_step4(&mut self) {
        if self.story.part != 4 {
            return;
        }
        self.town.snow = false;
    }
    pub(super) fn choose4(&mut self, question: &str, option: u8) {
        let s = &mut self.story;
        let weighty = match s.side() {
            Side::Human => ["lead", "mural", "guard"],
            Side::Beast | Side::God => ["lead", "chair", "guard"],
        };
        if weighty.contains(&question) {
            s.weigh(option);
        }
        let side = s.side();
        let town = &mut self.town;
        let bag = &mut self.inventory;
        match (question, option) {
            ("lead" | "guard" | "chair", 2) | ("mural", 2) => s.trust += 1,
            ("lead", 0) => town.busy = true,
            ("lead", 1) => bag.add("herb", 10),
            ("mural", 0) => bag.add("potion", 4),
            ("mural", 1) => bag.add("potion", 3),
            ("chair", 0) if side == Side::Beast => town.stove = true,
            ("chair", 0) => town.newcomers += 2,
            ("chair", 1) if side == Side::Beast => bag.add("potion", 6),
            ("chair", 1) => bag.add("pumpkin", 10),
            ("guard", 1) => bag.add("ore", 12),
            _ => {}
        }
    }
}
