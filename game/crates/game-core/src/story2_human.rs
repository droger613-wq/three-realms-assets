//! Chapter 2 of the human story as data. The settlement sells its first goods on the road
//! and stands between two sides at an auction.
use super::{Chapter, Fight, Goal::*, Step, Step::*};
use crate::world::Npc;

const fn near(at: (f32, f32)) -> Step {
    Goal(Near(at.0, at.1))
}
/// Fio's cart in the village, and the furnace of the caravan.
const CART: (f32, f32) = (3.4, 4.6);
const FURNACE: (f32, f32) = (6.0, 0.6);

#[rustfmt::skip]
pub(super) const HUMAN2: Chapter = Chapter {
    prefix: "ch2",
    steps: &[
        ("coins", Say), ("ware", Pick), ("wares", Goal(Errand)), ("cart", near(CART)), ("delivery", Say),
        ("road", Say), ("cloak_fight", Fight(Fight::Cloaks)), ("horns", Say), ("horn_fight", Fight(Fight::Horns)),
        ("boots", Say), ("robbers", Pick),
        ("workshop", Say), ("stool", Ask), ("reforge", near(FURNACE)), ("steady", Say),
        ("auction", Say), ("bid1", Pick), ("bid2", Pick), ("bid3", Pick), ("fake", Say), ("order", Pick),
        ("bell", Say), ("shield", Pick), ("mochi_fight", Fight(Fight::Mochi)),
        ("egg", Say), ("warm", Pick), ("hatch", Say), ("dragon", NameDragon), ("price", Say),
        ("north", Say), ("murmur", Say), ("chapter2", Say),
    ],
    questions: &[
        ("ware", 3), ("robbers", 3), ("stool", 4), ("bid1", 2), ("bid2", 2), ("bid3", 2),
        ("order", 3), ("shield", 3), ("warm", 3),
    ],
    scenes: &[
        ("coins", &["note", "villager", "lika", "chief", "hero", "note", "fio", "fio", "fio", "hero", "fio", "baru", "lika"]),
        ("ware.a", &["villager", "note"]), ("ware.b", &["chief", "note"]), ("ware.c", &["lika", "note"]), ("delivery", &["fio", "fio", "villager"]),
        ("road", &["note", "turtle", "turtle", "note", "turtle", "note", "lika", "turtle", "lika", "turtle", "note", "bandit", "fio", "bandit"]),
        ("horns", &["note", "bandit", "lika"]), ("echo.a", &["note"]), ("echo.b", &["note"]), ("echo.c", &["note"]),
        ("boots", &["hero", "bandit", "note", "hero"]), ("robbers.a", &["fio", "note"]), ("robbers.b", &["lika", "note"]),
        ("robbers.c", &["bandit", "fio", "note"]), ("workshop", &["note", "lika", "baru", "baru", "note", "youth", "youth", "baru"]),
        ("stool.a", &["baru"]), ("stool.b", &["baru", "baru"]), ("stool.c", &["baru"]), ("steady", &["youth", "baru", "youth", "baru", "note"]),
        ("auction", &["note", "turtle", "ryan", "hero", "ryan", "lika", "ryan", "note", "envoy", "turtle", "note", "ryan", "envoy", "cloak", "ryan", "cloak", "note", "fio", "fio"]),
        ("bid1.a", &["turtle", "fio"]), ("bid1.b", &["turtle", "cloak"]), ("bid2.a", &["note", "cloak"]), ("bid2.b", &["cloak", "ryan"]),
        ("bid3.a", &["fio"]), ("bid3.b", &["fio"]), ("fake", &["cloak", "turtle", "note", "turtle", "note", "ryan"]), ("order.a", &["ryan", "note"]),
        ("order.b", &["envoy", "note"]), ("order.c", &["ryan", "hero", "note"]), ("bell", &["note", "turtle", "note", "fio", "lika"]),
        ("shield.a", &["youth", "note"]), ("shield.b", &["lika", "note"]), ("shield.c", &["villager", "note"]),
        ("egg", &["note", "turtle", "turtle", "hero", "note", "note", "lika"]), ("warm.a", &["baru"]), ("warm.b", &["chief"]), ("warm.c", &["fio"]),
        ("hatch", &["note", "note", "ryan", "note", "note", "envoy", "ryan", "hero"]),
        ("price", &["lika", "turtle", "turtle", "fio", "fio", "note", "envoy", "envoy", "note", "ryan", "hero", "ryan"]),
        ("north", &["note", "lika", "chief", "chief"]), ("murmur", &["note", "unknown", "hero", "unknown", "unknown"]),
        ("murmur.human", &["unknown"]), ("murmur.beast", &["unknown"]), ("murmur.middle", &["unknown"]), ("murmur.end", &["hero"]),
        ("chapter2", &["flag"]),
    ],
    lessons: &[],
    errand: &["big_leaf", "beeswax", "twine"],
    people: &["cloak", "turtle", "mochi", "youth", "ryan", "envoy", "trader", "bandit"],
};

impl super::Story {
    /// Those on the road and at the auction, in the human story.
    pub(super) fn road_people(&self) -> Vec<Npc> {
        let mut out = vec![];
        let mut add = |id: &str, x, z| out.push(Npc::new(id, x, z));
        add("turtle", 0.6, -2.6);
        add("lika", 3.0, 0.4);
        add("fio", 4.6, 2.6);
        add("baru", 4.3, -0.9);
        if self.during("bell", "warm") {
            add("mochi", -2.2, 0.4);
        } else {
            add("mochi", -5.4, 1.4);
        }
        if self.during("boots", "workshop") {
            add("bandit0", 0.2, 1.0);
            add("bandit1", -1.0, 1.6);
        }
        if self.since("workshop") {
            add("youth", 6.4, 2.6);
        }
        if self.since("auction") {
            add("ryan", 1.9, -0.9);
            add("envoy", -3.6, -2.0);
            add("trader0", -0.7, 4.4);
            add("trader1", 0.6, 5.2);
            add("villager", -2.0, 4.0);
            add("chief", 2.2, 5.6);
        }
        if self.during("auction", "bell") {
            add("cloak", -1.7, -1.7);
        }
        out
    }
}
