//! Chapter 3 of the monster story as data: the same winter, seen from the
//! woods, with an old man who borrows a lid.
use super::{near, Chapter, Fight, Goal::*, Step::*, BESIDE_ROAD, DOOR, OLD_TREE};
use crate::world::{Npc, DEN_POT};

/// Three who are asleep, but not all for the same reason.
pub(super) const SLEEPERS: [(f32, f32); 3] = [(-5.4, -1.2), (6.8, 3.6), (-0.9, -3.0)];

#[rustfmt::skip]
pub(super) const BEAST3: Chapter = Chapter {
    prefix: "m3",
    steps: &[
        ("snow", Say), ("winter", Pick), ("stock", Goal(Errand)), ("cellar", near(DEN_POT)), ("trade", Say),
        ("stranger", Say), ("borrower", Ask), ("lid", Say),
        ("silent", Say), ("doze1", near(SLEEPERS[0])), ("nose1", Say), ("doze2", near(SLEEPERS[1])), ("nose2", Say),
        ("doze3", near(SLEEPERS[2])), ("nose3", Say), ("present", Say), ("count", Say), ("send", Pick), ("nofire", Say),
        ("snowroad", near(BESIDE_ROAD)), ("stuck", Say), ("wolves", Fight(Fight::Eyes)), ("thanks", Say), ("haul", Pick),
        ("tracks", near(OLD_TREE)), ("oldtree", Say), ("approach", Pick), ("tree_fight", Fight(Fight::Tree)),
        ("thaw", Say), ("northward", near(DOOR)), ("ruins", Say), ("whither", Pick), ("carved", Say),
        ("halfway", Say), ("feast", Pick), ("throne", Say), ("bowl", near(DOOR)), ("below", Say), ("washed", Say), ("chapter3", Say),
    ],
    questions: &[
        ("winter", 3), ("borrower", 4), ("send", 3), ("haul", 3), ("approach", 3), ("whither", 3), ("feast", 3),
    ],
    scenes: &[
        ("snow", &["note", "buddy", "note", "buddy", "hero", "note"]), ("snow.slime", &["hero"]), ("snow.goblin", &["hero"]),
        ("snow.skeleton", &["hero"]), ("snow.dragon", &["hero"]),
        ("snow.end", &["shaman", "shaman", "note", "hero", "shaman", "sisi", "buddy", "note", "hero"]), ("winter.a", &["gob", "note"]),
        ("winter.b", &["buddy", "note"]), ("winter.c", &["sisi", "note"]), ("trade", &["note", "buddy", "hero", "buddy"]),
        ("stranger", &["note", "hero", "buddy", "note", "oldman", "hero", "oldman", "note", "oldman", "note", "envoy", "oldman", "envoy"]),
        ("borrower.a", &["oldman"]), ("borrower.b", &["envoy", "oldman", "envoy"]), ("borrower.c", &["oldman", "oldman"]), ("lid", &["note"]),
        ("silent", &["note", "hero", "note", "gob", "note", "hero", "hero"]), ("silent.a", &["note"]), ("silent.b", &["note"]),
        ("silent.c", &["note"]), ("silent.end", &["hiel", "hiel", "sisi", "hero"]), ("nose1", &["hero"]), ("nose2", &["hero"]), ("nose3", &["hero"]),
        ("present", &["hero", "note", "note", "sisi", "sisi", "shaman", "note", "note"]),
        ("count", &["hero", "hero", "note", "buddy", "buddy", "hero", "buddy", "hero", "buddy", "hero", "hiel", "hiel"]),
        ("send.a", &["lika", "note"]), ("send.b", &["envoy", "note"]), ("send.c", &["chief", "buddy", "note"]), ("nofire", &["note", "buddy"]),
        ("stuck", &["note", "ryan", "note", "hero", "ryan", "note"]), ("thanks", &["ryan", "ryan"]), ("haul.a", &["buddy", "note"]),
        ("haul.b", &["ryan", "note"]), ("haul.c", &["ryan", "hero", "ryan", "note"]),
        ("oldtree", &["note", "shaman", "note", "hero", "note", "shaman"]), ("approach.a", &["ryan", "note"]), ("approach.b", &["sisi", "note"]),
        ("approach.c", &["buddy", "note"]), ("thaw", &["note", "oldtree", "hero", "oldtree", "note", "oldtree", "buddy", "note"]),
        ("ruins", &["note", "note", "hero", "oldman", "note", "note", "buddy", "hero", "buddy", "note", "hero", "buddy", "note", "cloak", "cloak", "hero", "cloak", "note", "buddy", "buddy", "cloak", "buddy", "oldman", "oldman"]),
        ("whither.a", &["ryan", "note"]), ("whither.b", &["oldtree", "note"]), ("whither.c", &["cloak", "buddy", "note"]),
        ("carved", &["oldman", "oldman", "note", "note", "buddy", "note", "hero", "note", "oldman", "oldman"]),
        ("halfway", &["note", "shaman", "buddy", "shaman"]), ("feast.a", &["sisi"]), ("feast.b", &["gob"]), ("feast.c", &["buddy"]),
        ("throne", &["note", "envoy", "buddy", "note", "grum", "buddy", "grum", "hero", "grum", "grum", "grum", "grum", "note", "grum", "note", "grum", "grum", "grum", "grum", "note"]),
        ("below", &["note", "hero", "note", "unknown", "hero", "unknown", "hero", "unknown", "unknown"]), ("below.human", &["unknown"]),
        ("below.beast", &["unknown"]), ("below.middle", &["unknown"]), ("washed", &["note", "buddy", "buddy", "note"]), ("chapter3", &["flag"]),
    ],
    lessons: &[],
    errand: &["straw", "clay", "salt"],
    people: &["oldman", "grum", "oldtree", "bat"],
};

impl super::Story {
    /// Who is in the den during the winter, on top of those who live there.
    pub(super) fn den_winter(&self) -> Vec<Npc> {
        let mut out = vec![];
        let mut add = |id: &str, x, z| out.push(Npc::new(id, x, z));
        if self.since("snow") && self.active() {
            let [bat, slimes, wolf] = SLEEPERS;
            add("bat", bat.0, bat.1);
            add("slime0", slimes.0, slimes.1);
            add("slime1", slimes.0 + 0.8, slimes.1 - 0.5);
            add("slime2", slimes.0 + 0.7, slimes.1 + 0.6);
            add("wolf", wolf.0, wolf.1);
        }
        if self.during("stranger", "silent") {
            add("oldman", 5.2, 1.6);
            add("envoy", 6.6, 0.2);
        }
        if self.during("halfway", "bowl") {
            add(
                if self.since("throne") {
                    "grum"
                } else {
                    "oldman"
                },
                4.8,
                0.8,
            );
            add("envoy", 6.4, -0.4);
        }
        if self.during("silent", "snowroad") && !self.picked("hiel", 1) {
            add("hiel", 5.0, -0.2);
        }
        if self.during("send", "snowroad") && self.picked("send", 2) {
            add("chief", 0.9, 0.2);
        }
        out
    }
    pub(super) fn woods_pack(&self) -> &'static [(&'static str, f32, f32)] {
        if self.since("tracks") {
            &[
                ("ryan", -0.8, -4.8),
                ("shaman", -4.8, -0.8),
                ("buddy", -1.2, -1.2),
                ("sisi", 0.6, -2.8),
            ]
        } else {
            &[("ryan", 1.2, 1.0), ("buddy", 5.0, 2.8)]
        }
    }
    pub(super) fn ruins_pack(&self) -> &'static [(&'static str, f32, f32)] {
        if self.since("halfway") {
            return &[]; // alone at night, with a bowl
        }
        &[
            ("oldman", -1.6, -4.8),
            ("buddy", -4.0, 1.4),
            ("shaman", -2.2, 1.8),
        ]
    }
}
