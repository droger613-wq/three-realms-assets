//! Chapter 2 of the god's story as data. The auction comes to the hill, to the first
//! festival in many years.
use super::{Chapter, Fight, Goal::*, Step, Step::*};
use crate::world::Npc;

const fn near(at: (f32, f32)) -> Step {
    Goal(Near(at.0, at.1))
}
/// The first lantern, and the one that stays dark.
const LANTERN: (f32, f32) = (-0.4, -5.4);
const DARK: (f32, f32) = (3.6, -0.9);

#[rustfmt::skip]
pub(super) const GOD2: Chapter = Chapter {
    prefix: "g2",
    steps: &[
        ("letters", Say), ("chores", Goal(Errand)), ("lamp", near(LANTERN)), ("read", Say),
        ("festival", Say), ("sign", Pick), ("guests", Say),
        ("wounds", Say), ("listen", Pick), ("footsteps", Say), ("cloak_fight", Fight(Fight::Cloaks)), ("coin", Say),
        ("rest2", Goal(Visit("rest"))), ("saint", Say), ("reply", Pick),
        ("stage", Say), ("dark", near(DARK)), ("unlit", Say), ("glow", Pick), ("mochi_fight", Fight(Fight::Mochi)),
        ("small", Say), ("warm", Pick), ("hatch", Say), ("dragon", NameDragon), ("offering", Say),
        ("page", Say), ("murmur", Say), ("chapter2", Say),
    ],
    questions: &[
        ("sign", 3), ("listen", 3), ("reply", 3), ("glow", 3), ("warm", 3),
    ],
    scenes: &[
        ("letters", &["note", "koyuki", "hero"]), ("letters.a", &["koyuki"]), ("letters.c", &["koyuki"]),
        ("letters.end", &["koyuki", "note", "note", "note", "hero", "agent", "koyuki"]),
        ("read", &["note", "note", "koyuki", "hero", "system", "koyuki", "note"]),
        ("festival", &["koyuki", "koyuki", "hero", "koyuki", "hero", "koyuki"]), ("sign.own", &["agent", "hero"]), ("sign.a", &["mira", "note"]),
        ("sign.b", &["guru", "note"]), ("sign.c", &["noah", "note"]), ("guests.a", &["note"]), ("guests.b", &["note"]), ("guests.c", &["note"]),
        ("guests", &["villager", "gob", "note", "turtle", "turtle", "koyuki", "note", "hero", "agent"]),
        ("wounds", &["note", "hunter", "gob", "note", "hero", "koyuki", "hero", "note", "agent"]), ("listen.a", &["hunter", "note"]),
        ("listen.b", &["gob", "note"]), ("listen.c", &["hunter", "gob", "hunter", "note"]), ("footsteps", &["note", "agent", "hero", "note"]),
        ("coin", &["note", "koyuki", "koyuki"]), ("saint", &["note", "alicia", "koyuki", "alicia", "note", "alicia", "alicia", "agent", "alicia"]),
        ("saint.noah", &["noah", "alicia"]), ("saint.guru", &["guru", "alicia"]), ("saint.mira", &["mira", "alicia"]),
        ("saint.end", &["koyuki", "note", "koyuki", "koyuki", "koyuki", "hero", "koyuki"]), ("reply.a", &["alicia", "note"]),
        ("reply.b", &["guru", "note"]), ("reply.c", &["note", "alicia"]),
        ("stage", &["note", "ryan", "envoy", "cloak", "ryan", "cloak", "note", "koyuki", "hero"]),
        ("unlit", &["note", "agent", "cloak", "koyuki", "note", "turtle", "cloak", "note", "turtle", "note", "note", "koyuki"]),
        ("glow.a", &["ryan", "note"]), ("glow.b", &["envoy", "note"]), ("glow.c", &["note", "note", "note"]),
        ("small", &["note", "turtle", "agent", "hero", "note", "note", "koyuki", "hero", "note"]), ("warm.a", &["koyuki"]), ("warm.b", &["alicia"]),
        ("warm.c", &["villager"]), ("hatch", &["note", "note", "note", "note", "alicia", "hero", "note"]),
        ("offering", &["koyuki", "ryan", "envoy", "turtle"]),
        ("page", &["note", "koyuki", "note", "alicia", "note", "note", "hero", "koyuki", "koyuki", "hero", "koyuki", "note", "koyuki", "koyuki", "agent", "alicia", "note", "hero", "note"]),
        ("murmur", &["note", "unknown", "hero", "unknown"]), ("murmur.human", &["unknown"]), ("murmur.beast", &["unknown"]),
        ("murmur.middle", &["unknown"]), ("murmur.end", &["note", "unknown", "hero"]), ("chapter2", &["flag"]),
    ],
    lessons: &[],
    errand: &["honey", "rush", "big_leaf"],
    people: &["cloak", "alicia", "turtle", "mochi", "ryan", "envoy", "hunter", "trader", "villager"],
};

impl super::Story {
    /// Lanterns hang on the hill and the caravan has put up its stage.
    pub fn festive(&self) -> bool {
        self.side() == super::Side::God && self.during("guests", "chapter2")
    }
    /// The lantern on the hill that will not burn.
    pub fn dark_lantern(&self) -> Option<usize> {
        (self.side() == super::Side::God && self.during("stage", "small")).then_some(2)
    }
    /// Guests of the festival.
    pub(super) fn festival_people(&self) -> Vec<Npc> {
        let mut out = vec![];
        let mut add = |id: &str, x, z| out.push(Npc::new(id, x, z));
        if self.during("guests", "chapter2") {
            add("turtle", -0.7, 1.5);
            if self.during("unlit", "warm") {
                add("mochi", -0.6, -1.6);
            } else {
                add("mochi", 6.4, 1.9);
            }
            add("trader0", 3.6, 5.0);
        }
        if self.during("wounds", "saint") {
            add("hunter", -2.8, 0.2);
            add("gob1", -1.9, 0.6);
        }
        if self.part == 2 && self.since("saint") {
            let (x, z) = if self.picked("reply", 1) {
                (-6.4, -4.4)
            } else {
                (-5.8, -3.6)
            };
            add("alicia", x, z);
        }
        if self.during("stage", "chapter2") {
            add("ryan", 2.6, 2.4);
            add("envoy", -2.6, -0.3);
        }
        if self.during("stage", "glow") {
            add("cloak", 4.7, -0.3);
        }
        out
    }
}
