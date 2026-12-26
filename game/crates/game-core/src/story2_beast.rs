//! Chapter 2 of the monster story as data. The same auction as in the human story, seen
//! from the woods.
use super::{Chapter, Fight, Goal::*, Step, Step::*};
use crate::world::Npc;

const fn near(at: (f32, f32)) -> Step {
    Goal(Near(at.0, at.1))
}
/// The overturned cart beside the road.
const TROUBLE: (f32, f32) = (-0.4, 0.6);

#[rustfmt::skip]
pub(super) const BEAST2: Chapter = Chapter {
    prefix: "m2",
    steps: &[
        ("bowls", Say), ("helpers", Pick), ("yard", Say), ("shelter", Goal(Raise)), ("asked", Say),
        ("bat", Say), ("bring", Pick), ("leave", Say),
        ("hike", near(TROUBLE)), ("hurt", Say), ("horn_fight", Fight(Fight::Horns)), ("care", Say), ("hiel", Pick),
        ("market", Say), ("sniff", Ask), ("smell", Say),
        ("grow", Say), ("evolve", Pick), ("taller", Say), ("rescue", Pick), ("mochi_fight", Fight(Fight::Mochi)),
        ("egg", Say), ("warm", Pick), ("hatch", Say), ("dragon", NameDragon), ("newbowl", Say),
        ("north", Say), ("murmur", Say), ("chapter2", Say),
    ],
    questions: &[
        ("helpers", 3), ("bring", 3), ("hiel", 3), ("sniff", 3), ("evolve", 3), ("rescue", 3), ("warm", 3),
    ],
    scenes: &[
        ("bowls", &["note", "buddy", "hero", "buddy", "shaman", "note", "hero", "buddy", "shaman"]), ("helpers.a", &["gob", "note"]),
        ("helpers.b", &["note", "sisi", "hero", "sisi", "note"]), ("helpers.c", &["note", "note"]), ("yard", &["shaman", "note"]),
        ("asked", &["shaman", "hero", "shaman"]), ("bat", &["note", "buddy", "shaman", "note", "shaman", "note", "sisi"]), ("bat.dragon", &["buddy"]),
        ("bat.end", &["hero", "note", "envoy", "envoy"]), ("bring.a", &["shaman", "note"]), ("bring.b", &["buddy", "note"]),
        ("bring.c", &["envoy", "hero", "note"]), ("leave", &["hero", "buddy", "hero", "buddy"]),
        ("hurt", &["note", "note", "adventurer", "hiel", "hero", "adventurer", "note", "hiel", "hero", "hero", "hiel", "note"]),
        ("care", &["hiel", "hero", "hiel"]), ("care.slime", &["hiel"]), ("care.goblin", &["hiel"]), ("care.skeleton", &["hiel"]),
        ("care.dragon", &["hiel"]), ("hiel.a", &["adventurer", "note"]), ("hiel.b", &["hiel", "note"]), ("hiel.c", &["adventurer", "hero", "note"]),
        ("market", &["note", "turtle", "note", "turtle"]), ("market.a", &["turtle"]), ("market.b", &["note"]), ("market.c", &["hero", "turtle"]),
        ("market.end", &["ryan", "note", "envoy", "cloak", "ryan", "cloak", "note", "hero"]), ("sniff.a", &["hero"]), ("sniff.b", &["hero"]),
        ("smell", &["hero", "hero", "cloak", "hero", "note", "turtle", "cloak", "note"]),
        ("grow", &["turtle", "note", "envoy", "hero", "note", "system", "system"]), ("evolve.a", &["note"]), ("evolve.b", &["note"]),
        ("evolve.c", &["note"]), ("taller.slime", &["note", "hero"]), ("taller.goblin", &["note", "hero"]), ("taller.skeleton", &["note", "hero"]),
        ("taller.dragon", &["note", "hero"]), ("taller", &["note", "hero", "buddy"]), ("rescue.a", &["ryan", "note"]),
        ("rescue.b", &["sisi", "note"]), ("rescue.c", &["buddy", "note"]), ("egg", &["note", "turtle", "hero", "turtle", "note"]),
        ("warm.a", &["buddy"]), ("warm.b", &["hiel"]), ("warm.c", &["sisi"]), ("hatch", &["note", "note", "note", "note"]),
        ("hatch.taste", &["hero"]), ("hatch.dragon", &["buddy"]),
        ("newbowl", &["buddy", "ryan", "hero", "ryan", "envoy", "envoy", "envoy", "buddy", "hero"]),
        ("north", &["note", "shaman", "shaman", "hero", "shaman"]), ("murmur", &["note", "unknown", "hero", "unknown", "hero", "unknown"]),
        ("murmur.human", &["unknown"]), ("murmur.beast", &["unknown"]), ("murmur.middle", &["unknown"]), ("murmur.end", &["note", "unknown"]),
        ("chapter2", &["flag"]),
    ],
    lessons: &[],
    errand: &[],
    people: &["cloak", "sisi", "hiel", "adventurer", "turtle", "mochi", "ryan", "envoy", "fio", "trader"],
};

impl super::Story {
    /// Those on the road and at the auction, in the monster story.
    pub(super) fn market_people(&self) -> Vec<Npc> {
        let mut out = vec![];
        let mut add = |id: &str, x, z| out.push(Npc::new(id, x, z));
        if !self.since("market") {
            add("hiel", -1.9, -0.4);
            for (i, (x, z)) in [(-3.0, 0.6), (-2.4, 1.8), (-0.9, -1.4)].iter().enumerate() {
                add(&format!("adventurer{i}"), *x, *z);
            }
            return out;
        }
        add("turtle", 0.6, -2.6);
        add("fio", 4.4, 0.4);
        add("ryan", 1.9, -0.9);
        add("envoy", -3.6, -2.0);
        add("trader0", -0.7, 4.4);
        add("trader1", 0.6, 5.2);
        if self.during("grow", "warm") {
            add("mochi", -2.2, 0.4);
        } else {
            add("mochi", -5.4, 1.4);
        }
        if self.during("market", "grow") {
            add("cloak", -1.7, -1.7);
        }
        if self.since("taller") {
            add("buddy", 4.4, 2.8);
            add("gob0", 3.2, 4.2);
            add("gob1", 5.4, 3.8);
            add("sisi", 6.2, 1.6);
        }
        if self.since("egg") {
            add("hiel", 3.0, 1.6);
        }
        out
    }
    /// Those who found the way to the den in chapter 2.
    pub(super) fn den_friends(&self) -> Vec<Npc> {
        let mut out = vec![];
        let mut add = |id: &str, x, z| out.push(Npc::new(id, x, z));
        if self.since("bat") || self.since("helpers") && self.picked("helpers", 1) {
            add("sisi", -3.6, 4.6);
        }
        if self.during("bat", "leave") || self.during("north", "murmur") {
            add("envoy", 5.6, 0.2);
        }
        if self.since("north") && self.picked("hiel", 1) {
            add("hiel", 5.4, 5.4);
        }
        out
    }
}
