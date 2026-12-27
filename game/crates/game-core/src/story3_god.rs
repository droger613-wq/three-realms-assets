//! Chapter 3 of the god's story as data: a hundred wishes that cannot be
//! granted, and someone who fell asleep with a broom in her arms.
use super::{near, Chapter, Fight, Goal::*, Step::*, BESIDE_ROAD, DOOR, OLD_TREE};
use crate::world::Npc;

/// Where the stone steps come up.
pub(super) const STEPS: (f32, f32) = (4.0, 5.8);
/// Where the lights burn low.
pub(super) const DIM: [(f32, f32); 3] = [(5.4, -2.8), (0.8, 5.6), (-5.6, -4.4)];

#[rustfmt::skip]
pub(super) const GOD3: Chapter = Chapter {
    prefix: "g3",
    steps: &[
        ("snow", Say), ("winter", Pick), ("stock", Goal(Errand)), ("sweep", near(STEPS)), ("hundred", Say), ("shine", Pick), ("porch", Say),
        ("unswept", Say), ("broom", Ask), ("dim", Say), ("lamp1", near(DIM[0])), ("glow1", Say), ("lamp2", near(DIM[1])), ("glow2", Say),
        ("lamp3", near(DIM[2])), ("glow3", Say), ("glare", Say), ("white", Say), ("shawl", Pick), ("nofire", Say),
        ("snowroad", near(BESIDE_ROAD)), ("embers", Say), ("wolves", Fight(Fight::Eyes)),
        ("tracks", near(OLD_TREE)), ("oldtree", Say), ("approach", Pick), ("tree_fight", Fight(Fight::Tree)),
        ("thaw", Say), ("northward", near(DOOR)), ("ruins", Say), ("whither", Pick), ("carved", Say),
        ("halfway", Say), ("feast", Pick), ("couple", Say), ("struck", Say), ("below", Say), ("chapter3", Say),
    ],
    questions: &[
        ("winter", 3), ("shine", 3), ("broom", 4), ("shawl", 3), ("approach", 3), ("whither", 3), ("feast", 3),
    ],
    scenes: &[
        ("snow", &["note", "note", "koyuki", "agent", "koyuki", "hero", "koyuki", "koyuki", "hero", "koyuki", "note", "koyuki", "hero"]),
        ("winter.a", &["guru", "note"]), ("winter.b", &["mira", "note"]), ("winter.c", &["noah", "note"]),
        ("hundred", &["note", "koyuki", "hero", "koyuki", "note", "stonefolk", "slime", "villager", "agent", "note", "hero", "note", "hero", "koyuki", "hero", "note", "stonefolk", "gob"]),
        ("shine.a", &["villager", "note"]), ("shine.b", &["guru", "note"]), ("shine.c", &["note", "note", "stonefolk", "note"]),
        ("porch", &["hiel", "note"]), ("unswept", &["note", "hero", "note", "hero", "hero", "note", "agent", "agent", "note"]),
        ("broom.a", &["agent"]), ("broom.b", &["agent", "agent"]), ("broom.c", &["agent", "hero"]), ("dim", &["note"]), ("glow1", &["agent"]),
        ("glow2", &["agent"]), ("glow3", &["agent", "villager", "villager", "hero", "agent", "hero", "note", "note", "note"]),
        ("glare", &["koyuki", "koyuki", "agent", "hero", "koyuki", "note", "koyuki", "koyuki", "note"]), ("white", &["note", "alicia"]),
        ("white.a", &["note"]), ("white.b", &["note"]), ("white.c", &["alicia", "note"]),
        ("white.end", &["alicia", "alicia", "koyuki", "alicia", "koyuki", "note", "alicia", "alicia", "alicia"]), ("shawl.a", &["alicia", "note"]),
        ("shawl.b", &["gob", "note"]), ("shawl.c", &["note", "alicia", "note"]), ("nofire", &["hiel"]), ("embers", &["note", "note"]),
        ("oldtree", &["note", "guru", "agent", "note"]), ("approach.a", &["ryan", "note"]), ("approach.b", &["envoy", "note"]),
        ("approach.c", &["note", "note"]), ("thaw", &["note", "oldtree", "agent", "oldtree", "oldtree", "note", "oldtree", "note"]),
        ("ruins", &["note", "koyuki", "koyuki", "note", "note", "agent", "note", "koyuki", "hero", "note", "note", "note", "cloak", "cloak", "cloak", "agent", "cloak", "koyuki", "cloak", "note", "koyuki", "koyuki", "cloak", "koyuki"]),
        ("whither.a", &["ryan", "note"]), ("whither.b", &["oldtree", "note"]), ("whither.c", &["koyuki", "note"]),
        ("carved", &["note", "note", "koyuki", "note", "hero", "hero"]), ("halfway", &["note", "koyuki", "koyuki"]), ("feast.a", &["villager"]),
        ("feast.b", &["mira"]), ("feast.c", &["agent"]),
        ("couple", &["note", "koyuki", "stonefolk", "stonefolk", "note", "koyuki", "koyuki", "note", "hero", "koyuki", "note"]),
        ("struck", &["note", "sephia", "hero", "note", "hero", "sephia", "sephia", "sephia", "sephia", "sephia", "sephia", "note", "hero", "sephia", "hero", "note", "sephia", "note"]),
        ("below", &["note", "unknown", "hero", "unknown", "hero", "unknown", "unknown", "hero", "unknown", "hero", "unknown", "unknown"]),
        ("below.human", &["unknown"]), ("below.beast", &["unknown"]), ("below.middle", &["unknown"]),
        ("below.end", &["hero", "hero", "unknown", "hero", "note", "note"]), ("chapter3", &["flag"]),
    ],
    lessons: &[],
    errand: &["straw", "red_bean", "beeswax"],
    people: &["stonefolk", "slime", "oldtree", "alicia", "hiel"],
};

impl super::Story {
    /// Who is on the hill during the winter, on top of those who live there.
    pub(super) fn hill_winter(&self) -> Vec<Npc> {
        let mut out = vec![];
        let mut add = |id: &str, x, z| out.push(Npc::new(id, x, z));
        if self.during("shine", "chapter3") {
            add("stonefolk0", 6.2, -3.4);
            add("slime2", 1.4, 6.4);
            add("slime3", 2.0, 5.6);
        }
        if self.since("porch") {
            add("hiel", 2.8, -1.4);
        }
        let away = self.picked("shawl", 0) && self.during("nofire", "halfway");
        if self.since("white") && !away {
            add("alicia", -5.8, -3.6);
        }
        if self.during("struck", "below") {
            add("sephia", 3.2, 3.0);
        }
        if self.since("halfway") && self.picked("whither", 2) {
            add("cloak", 4.4, 6.8);
        }
        out
    }
    pub(super) fn woods_guard(&self) -> Vec<(&'static str, f32, f32)> {
        let mut out = vec![("koyuki", -1.2, -1.2)];
        let places = [(-4.8, -0.8), (-0.8, -4.8)];
        out.extend(self.lodgers().zip(places).map(|(id, (x, z))| (id, x, z)));
        out
    }
    pub(super) fn ruins_guard(&self) -> Vec<(&'static str, f32, f32)> {
        let mut out = vec![("koyuki", -4.0, 1.4)];
        let places = [(-2.2, 1.8), (-0.4, -4.4)];
        out.extend(self.lodgers().zip(places).map(|(id, (x, z))| (id, x, z)));
        out
    }
}
