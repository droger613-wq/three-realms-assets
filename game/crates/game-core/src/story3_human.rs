//! Chapter 3 of the human story as data: two crowds in front of one door, a
//! sleep that is not a sleep, and somebody who sold his name.
use super::{near, Chapter, Fight, Goal::*, Step::*, DOOR, OLD_TREE};
use crate::world::Npc;

/// The chief collects what is needed for the winter.
pub(super) const SHED: (f32, f32) = (-0.7, -1.3);
/// Three houses where somebody does not wake up.
const HOUSES: [(f32, f32); 3] = [(-7.0, 0.0), (10.0, 6.0), (0.0, 8.0)];

#[rustfmt::skip]
pub(super) const HUMAN3: Chapter = Chapter {
    prefix: "ch3",
    steps: &[
        ("snow", Say), ("winter", Pick), ("stock", Goal(Errand)), ("shed", near(SHED)), ("sixty", Say),
        ("knock", Say), ("latch", Ask), ("inside", Say), ("beds", Pick),
        ("asleep", Say), ("house1", near(HOUSES[0])), ("bed1", Say), ("house2", near(HOUSES[1])), ("bed2", Say),
        ("house3", near(HOUSES[2])), ("bed3", Say), ("wolves", Fight(Fight::Eyes)), ("sled", Say), ("grain", Pick),
        ("firewood", Say), ("tracks", near(OLD_TREE)), ("oldtree", Say), ("approach", Pick), ("tree_fight", Fight(Fight::Tree)),
        ("thaw", Say), ("northward", near(DOOR)), ("ruins", Say), ("whither", Pick), ("carved", Say),
        ("halfway", Say), ("feast", Pick), ("bench", Say), ("below", Say), ("chapter3", Say),
    ],
    questions: &[
        ("winter", 3), ("latch", 4), ("beds", 3), ("grain", 3), ("approach", 3), ("whither", 3), ("feast", 3),
    ],
    scenes: &[
        ("snow", &["note", "note", "lika", "note", "villager", "chief", "note", "fio", "villager", "fio", "lika", "fio", "note", "hero", "hero"]),
        ("winter.a", &["villager", "note"]), ("winter.b", &["lika", "note"]), ("winter.c", &["baru", "hero", "note"]),
        ("sixty", &["note", "chief", "fio", "chief"]), ("knock", &["note", "note", "villager", "stonefolk", "stonefolk", "note", "slime", "note"]),
        ("knock.a", &["note"]), ("knock.b", &["note"]), ("knock.c", &["note"]),
        ("knock.end", &["villager", "note", "hero", "lika", "lika", "lika", "note", "stonefolk"]), ("latch.a", &["lika", "lika"]),
        ("latch.b", &["lika"]), ("latch.c", &["lika", "lika"]), ("inside", &["note", "lika", "stonefolk", "lika"]), ("beds.a", &["chief", "note"]),
        ("beds.b", &["villager", "note"]), ("beds.c", &["stonefolk", "slime", "hero", "note"]),
        ("asleep", &["note", "note", "stonefolk", "villager", "note", "hiel", "hiel", "hiel", "stonefolk", "slime", "lika", "hero", "hiel", "hero"]),
        ("bed1", &["hero"]), ("bed2", &["hero"]),
        ("bed3", &["hero", "hero", "stonefolk", "lika", "fio", "note", "hero", "hiel", "note", "note", "sick", "villager", "note"]),
        ("sled", &["note", "lika", "note", "ryan", "ryan", "hero", "ryan", "lika", "ryan"]), ("grain.a", &["ryan", "note"]),
        ("grain.b", &["envoy", "note"]), ("grain.c", &["ryan", "fio", "note"]), ("firewood", &["hiel", "baru"]),
        ("oldtree", &["note", "lika", "note", "baru", "note", "chief", "chief"]), ("approach.a", &["ryan", "note"]),
        ("approach.b", &["lika", "note"]), ("approach.c", &["note", "note"]),
        ("thaw", &["note", "oldtree", "chief", "oldtree", "chief", "oldtree", "note", "oldtree", "baru", "note"]),
        ("ruins", &["note", "lika", "fio", "note", "fio", "fio", "note", "lika", "note", "hero", "lika", "note", "note", "cloak", "cloak", "lika", "hero", "cloak", "note", "cloak", "fio", "cloak", "note", "fio", "cloak", "fio"]),
        ("whither.a", &["ryan", "note"]), ("whither.b", &["oldtree", "note"]), ("whither.c", &["cloak", "lika", "note"]),
        ("carved", &["note", "note", "lika", "fio", "note", "hero", "note", "note", "hero", "ryan"]),
        ("halfway", &["note", "chief", "chief", "villager"]), ("feast.a", &["hiel"]), ("feast.b", &["villager"]), ("feast.c", &["lika"]),
        ("bench", &["note", "stonefolk", "stonefolk", "lika", "lika", "note", "hero", "lika", "hero", "note"]),
        ("below", &["note", "unknown", "hero", "unknown", "unknown", "hero", "note", "unknown", "hero", "unknown", "hero", "unknown", "unknown"]),
        ("below.human", &["unknown"]), ("below.beast", &["unknown"]), ("below.middle", &["unknown"]),
        ("below.end", &["note", "lika", "hero", "note"]), ("chapter3", &["flag"]),
    ],
    lessons: &[],
    errand: &["straw", "clay", "salt"],
    people: &["stonefolk", "oldtree", "cloak", "hiel"],
};

impl super::Story {
    /// Who is in the village during the winter, on top of those who live there.
    pub(super) fn village_winter(&self) -> Vec<Npc> {
        let mut out = vec![];
        let mut add = |id: &str, x, z| out.push(Npc::new(id, x, z));
        if self.since("asleep") {
            add("hiel", -3.4, 4.0);
            if self.active() || self.picked("beds", 0) {
                add("stonefolk0", 4.8, -2.2);
                add("stonefolk1", 1.0, 5.0);
            }
            if self.during("asleep", "chapter3") {
                add("slime2", 2.9, 8.2);
                add("slime3", -2.6, 5.4);
            }
        }
        if self.during("sled", "tracks") || self.during("halfway", "chapter3") {
            add("ryan", 2.6, 0.9);
        }
        if self.during("grain", "tracks") {
            add("envoy", -3.6, -1.0);
        }
        out
    }
    /// Those in front of the gate, and those who came to stay.
    pub(super) fn town_winter(&self) -> Vec<Npc> {
        let mut out = vec![];
        let mut add = |id: &str, x, z| out.push(Npc::new(id, x, z));
        if self.during("knock", "asleep") {
            add("stonefolk0", 4.9, 0.5);
            add("stonefolk1", 5.7, 1.2);
            add("slime2", -3.8, 0.8);
            add("slime3", -4.5, 1.5);
        }
        if self.since("asleep") && self.picked("beds", 1) {
            add("slime2", 9.2, -5.4);
        }
        out
    }
    pub(super) fn woods_people(&self) -> &'static [(&'static str, f32, f32)] {
        &[
            ("lika", -0.8, -4.8),
            ("baru", -4.8, -0.8),
            ("chief", -1.2, -1.2),
        ]
    }
    pub(super) fn ruins_people(&self) -> &'static [(&'static str, f32, f32)] {
        &[
            ("lika", -4.0, 1.4),
            ("fio", -2.2, 1.6),
            ("ryan", -0.4, -4.4),
        ]
    }
}
