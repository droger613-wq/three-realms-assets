//! What the third chapter adds to the rules, for all three stories: the
//! winter, the woods with the old tree, the door in the north, and what
//! choices change.
use super::{Form, Ground, Side, Sky, Step, Story, LETTERS, MAX_FAITH};
use crate::{
    state::GameState,
    world::{Npc, Village},
};

/// Level the fights of the chapter are made for; only told, never asked for.
pub const LEVEL3: u32 = 7;
/// In front of the old tree, of the door, and where something lies beside
/// the snowed-up road; the hero comes from the other end.
pub(super) const OLD_TREE: (f32, f32) = (-3.4, -3.4);
pub(super) const DOOR: (f32, f32) = (-2.6, -2.6);
pub(super) const BESIDE_ROAD: (f32, f32) = (2.4, 2.8);
/// Where the one in the grey cloak lies.
pub const FROZEN: (f32, f32) = (-5.4, -0.4);

pub(super) const fn near(at: (f32, f32)) -> Step {
    Step::Goal(super::Goal::Near(at.0, at.1))
}

/// What is put up for the feast in the middle of the winter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Feast {
    Lanterns,
    Pot,
    Snowmen,
}

impl Story {
    /// Snow lies everywhere: during the chapter, later only if the player
    /// likes it that way.
    pub fn winter(&self) -> bool {
        self.part >= 3 && (self.part == 3 && self.active() || self.keep_snow)
    }
    /// It is snowing right now.
    pub fn snowing(&self) -> bool {
        self.winter() && !["washed", "chapter3"].contains(&self.step.as_str())
    }
    /// The third chapter is over: the player decides about the snow.
    pub fn owns_weather(&self) -> bool {
        self.part == 3 && !self.active() || self.part > 3
    }
    /// Deep in the woods or in front of the door, away from home.
    pub(super) fn north(&self) -> Option<Ground> {
        // Some set out to the tree, others find something on the way first.
        let first = if self.has("snowroad") {
            "snowroad"
        } else {
            "tracks"
        };
        if self.part != 3 {
            None
        } else if self.during(first, "northward") {
            Some(Ground::Woods)
        } else if self.during("northward", "halfway")
            || self.has("bowl") && self.during("bowl", "washed")
        {
            Some(Ground::Ruins)
        } else {
            None
        }
    }
    pub(super) fn sky3(&self) -> Sky {
        let is = |from: &str, to: &str| self.has(from) && self.during(from, to);
        if is("knock", "asleep")
            || is("bowl", "washed")
            || is("struck", "chapter3")
            || self.human() && is("below", "chapter3")
        {
            Sky::Night
        } else if is("stranger", "silent")
            || is("glare", "white")
            || is("halfway", "bowl")
            || is("halfway", "struck")
            || self.human() && is("halfway", "below")
        {
            Sky::Dusk
        } else {
            Sky::Day
        }
    }
    pub(super) fn people_of_the_north(&self, ground: Ground) -> Vec<Npc> {
        let there: Vec<_> = match (ground, self.side()) {
            (Ground::Woods, Side::Human) => self.woods_people().to_vec(),
            (Ground::Woods, Side::Beast) => self.woods_pack().to_vec(),
            (Ground::Woods, Side::God) => self.woods_guard(),
            (_, Side::Human) => self.ruins_people().to_vec(),
            (_, Side::Beast) => self.ruins_pack().to_vec(),
            (_, Side::God) => self.ruins_guard(),
        };
        let mut out: Vec<_> = there
            .into_iter()
            .map(|(id, x, z)| Npc::new(id, x, z))
            .collect();
        let mut add = |id: &str, x, z| out.push(Npc::new(id, x, z));
        if ground == Ground::Woods {
            let (x, z) = Village::TREE;
            add("oldtree", x, z);
            if self.side() != Side::Beast && self.picked("approach", 0) {
                add("ryan", 0.8, -2.6);
            }
            if self.side() == Side::God && self.picked("approach", 1) {
                add("envoy", 0.8, -2.6);
            }
        } else if self.during("northward", "halfway") {
            add("cloak", FROZEN.0, FROZEN.1);
            if self.side() != Side::Human && self.picked("whither", 0) {
                add("ryan", 0.6, -1.8);
            }
        }
        out
    }
    /// He lies in the snow until he has been warmed up; others only sleep.
    pub fn lies_down(&self, who: &str) -> bool {
        match who {
            "cloak" => self.during("northward", "whither"),
            "wolf" => self.side() == Side::Beast && self.during("silent", "count"),
            "king" | "grum" => self.asleep(who) || self.dozes_off(who),
            _ => self.dozes_off(who),
        }
    }
    /// Helpers beside the hero in the fights of the third chapter.
    pub(super) fn comes_along3(&self, who: &str) -> bool {
        let tree = self.part == 3 && self.step == "tree_fight";
        let after = |option| tree && self.picked("approach", option);
        match (who, self.side()) {
            ("ryan", Side::Beast) => after(0) || self.part == 3 && self.step == "wolves",
            ("ryan", _) => after(0),
            ("sisi", Side::Beast) | ("envoy", Side::God) => after(1),
            _ => false,
        }
    }
    /// What stands around for the feast, once it has been chosen.
    pub fn feast(&self) -> Option<Feast> {
        let all = [Feast::Lanterns, Feast::Pot, Feast::Snowmen];
        // Come spring, what is left of it can be seen for one morning.
        let spring = self.part == 4 && self.during("melt", "supply4");
        let pick = self
            .picks
            .get("feast")
            .filter(|_| self.winter() || spring)?;
        all.get(*pick as usize).copied()
    }
    /// The idea for the winter that was put up first: 0, 1 or 2.
    pub fn winter_help(&self) -> Option<u8> {
        let ready = ["sixty", "trade", "hundred"].iter().find(|s| self.has(s))?;
        self.picks
            .get("winter")
            .copied()
            .filter(|_| self.since(ready))
    }
    /// Pans of black coal stand around until somebody has understood them.
    pub fn black_coal(&self) -> bool {
        match self.side() {
            Side::Human => self.during("asleep", "wolves"),
            Side::Beast => self.during("silent", "count"),
            Side::God => self.during("unswept", "glare"),
        }
    }
    /// Someone who had no name keeps the books, the bowls or the steps.
    pub(super) fn lives_here(&self) -> bool {
        self.part >= 3 && self.since("halfway") && self.picked("whither", 2)
    }
    /// What he is called: he has a name from the spring on.
    pub(super) fn lodger(&self) -> &'static str {
        if self.part > 3 && !["melt"].contains(&self.step.as_str()) {
            "ichi"
        } else {
            "cloak"
        }
    }
    /// The scenes of the current step; some lines depend on earlier choices.
    pub(super) fn scenes3(&self) -> Vec<String> {
        let step = self.step.as_str();
        let letter = |q: &str| LETTERS[self.picks.get(q).copied().unwrap_or(0) as usize];
        let form = self.form().map_or("", Form::id);
        let three = |middle: String| vec![step.into(), middle, format!("{step}.end")];
        match (step, self.side()) {
            ("snow", Side::Beast) => three(format!("snow.{form}")),
            ("knock", _) => three(format!("knock.{}", letter("robbers"))),
            ("silent", _) => three(format!("silent.{}", letter("hiel"))),
            ("white", _) => three(format!("white.{}", letter("reply"))),
            ("below", Side::Beast) => {
                vec![step.into(), format!("below.{}", self.leaning())]
            }
            ("below", _) => three(format!("below.{}", self.leaning())),
            _ => vec![step.into()],
        }
    }
    /// Everyone who comes and goes during the third chapter.
    pub(super) fn cast3(&self) -> &'static [&'static str] {
        match self.side() {
            Side::Human => &[
                "fio",
                "baru",
                "chief",
                "stonefolk",
                "slime",
                "hiel",
                "ryan",
                "envoy",
                "oldtree",
                "cloak",
            ],
            Side::Beast => &[
                "shaman", "buddy", "gob", "sisi", "bat", "slime", "wolf", "oldman", "envoy",
                "hiel", "ryan", "oldtree", "cloak", "chief",
            ],
            Side::God => &[
                "koyuki",
                "noah",
                "guru",
                "mira",
                "stonefolk",
                "slime",
                "hiel",
                "alicia",
                "ryan",
                "envoy",
                "oldtree",
                "cloak",
                "sephia",
            ],
        }
    }
}

impl GameState {
    pub(super) fn enter_step3(&mut self) {
        if self.story.part != 3 {
            return;
        }
        let winter = self.story.active() && self.story.side() != Side::God;
        self.town.snow = winter;
        match self.story.step.as_str() {
            "hundred" | "snowroad" => self.story.faith = MAX_FAITH,
            // What was not chosen is taught as well.
            "bench" | "throne" => {
                self.town.greenhouse = true;
                self.town.pickles = true;
                self.town.stove = true;
            }
            _ => {}
        }
    }
    pub(super) fn choose3(&mut self, question: &str, option: u8) {
        let s = &mut self.story;
        let weighty = match s.side() {
            Side::Human => ["beds", "grain", "whither"],
            Side::Beast => ["send", "haul", "whither"],
            Side::God => ["shine", "shawl", "whither"],
        };
        if weighty.contains(&question) {
            s.weigh(option);
        }
        let god = s.side() == Side::God;
        let town = &mut self.town;
        let bag = &mut self.inventory;
        match (question, option) {
            // Lamps are goods, soup is food, and bells show the way.
            ("winter", 0) if god => town.ware = 2,
            ("winter", 1) if god => town.ware = 1,
            ("winter", _) if god => town.busy = true,
            ("winter", 0) => town.greenhouse = true,
            ("winter", 1) => town.pickles = true,
            ("winter", _) => town.stove = true,
            ("beds", 0 | 1) => town.newcomers += 2,
            ("beds" | "send" | "shine", 2) => s.trust += 1,
            ("grain" | "send", 0) => bag.add("pumpkin", 10),
            ("grain" | "send", 1) => bag.add("herb", 10),
            ("haul", 0) => bag.add("pumpkin", 6),
            ("haul", 1) => {
                bag.add("wood", 8);
                bag.add("ore", 8);
            }
            ("shine", 0) | ("whither", 0) => town.busy = true,
            ("shine", 1) => bag.add("wood", 15),
            ("shawl", 0) => bag.add("potion", 6),
            ("shawl", 2) | ("whither", 2) => town.tips = true,
            ("whither", 1) => town.first_crop = true,
            _ => {}
        }
    }
}
