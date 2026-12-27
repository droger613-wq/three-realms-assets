//! Chapter 1 of the monster story as data. It shares the night of the attack
//! with the human story and shows it from the forest.
use super::{Chapter, Fight, Goal::*, Step, Step::*};
use crate::world::{Npc, DEN_POT};

/// The bush with the first thing to taste, and the way into the camp.
const BERRY: (f32, f32) = (-3.4, -4.6);
const CAMP: (f32, f32) = (1.8, 0.4);

const fn near(at: (f32, f32)) -> Step {
    Goal(Near(at.0, at.1))
}

#[rustfmt::skip]
pub(super) const BEAST: Chapter = Chapter {
    prefix: "m1",
    steps: &[
        ("past", Say), ("temple", Say), ("door", Door),
        ("pool", Form), ("sure", Pick),
        ("wake", Say), ("berry", near(BERRY)), ("taste", Say),
        ("stray", Pick), ("stray_fight", Fight(Fight::Wolf)), ("stray_after", Say),
        ("trail", near(CAMP)),
        ("camp", Say), ("gather", Goal(Errand)), ("pot", near(DEN_POT)),
        ("cook", Say), ("kids", Say), ("soup", Pick), ("leader", Say),
        ("sleep", Goal(Visit("rest"))),
        ("morning", Say), ("buddy", NameBuddy), ("grown", Say),
        ("hunters", Pick), ("duel", Fight(Fight::Duel)), ("source", Say),
        ("alarm", Say), ("night", Pick), ("night_fight", Fight(Fight::Night)),
        ("crystal", Say), ("field", Say),
        ("base", Goal(Town)),
        ("plan", Say), ("build", Pick), ("visitor", Say), ("chief", Pick),
        ("envoy", Say), ("name", Name), ("named", Say),
        ("flag", Pick), ("whisper", Say), ("quiet", Say), ("finish", Say),
    ],
    questions: &[
        ("pool", 4), ("sure", 2), ("stray", 3), ("soup", 3), ("hunters", 3),
        ("night", 3), ("build", 2), ("chief", 3), ("flag", 3),
    ],
    scenes: &[
        ("pool.a", &["note", "note"]), ("pool.b", &["note", "note"]),
        ("pool.c", &["note", "note"]), ("pool.d", &["note", "note"]),
        ("sure.slime", &["hero"]), ("sure.goblin", &["hero"]),
        ("sure.skeleton", &["hero"]), ("sure.dragon", &["hero"]),
        ("wake", &["note", "system", "system", "system", "hero", "sephia", "sephia", "system"]),
        ("taste", &["note", "hero", "system", "note", "hero", "hero"]),
        ("taste.skeleton", &["note", "hero", "system", "note", "hero", "hero"]),
        ("stray.a", &["note"]), ("stray.b", &["hero", "note"]), ("stray.c", &["note", "note"]),
        ("stray_after", &["note", "hero", "note", "gob", "gob"]),
        ("met.slime", &["gob"]), ("met.goblin", &["gob"]), ("met.skeleton", &["gob"]), ("met.dragon", &["gob"]),
        ("camp", &["note", "shaman", "shaman", "gob", "hero", "shaman", "hero", "shaman", "hero"]),
        ("cook", &["hero", "hero", "gob", "note", "shaman", "shaman"]),
        ("kids", &["note", "gob"]),
        ("soup.a", &["gob", "note"]), ("soup.b", &["shaman", "note"]), ("soup.c", &["gob", "hero", "note"]),
        ("leader", &["shaman", "shaman", "hero", "shaman"]),
        ("leader.skeleton", &["shaman", "shaman", "hero", "shaman"]),
        ("morning", &["note", "gob", "hero", "gob", "hero", "gob"]),
        ("grown", &["buddy", "note", "shaman", "note", "note", "buddy"]),
        ("hunters.a", &["hunter", "note"]), ("hunters.b", &["buddy", "note"]), ("hunters.c", &["hunter", "hero", "note"]),
        ("source", &["hunter", "hunter", "hero", "note"]),
        ("alarm", &["note", "buddy", "shaman", "hero", "shaman"]),
        ("night.a", &["buddy", "lika", "lika"]), ("night.b", &["shaman", "note"]), ("night.c", &["buddy", "note"]),
        ("crystal", &["note", "hero", "shaman", "hero", "note"]),
        ("field", &["note", "chief"]),
        ("field.a", &["chief"]), ("field.b", &["chief"]), ("field.c", &["chief"]),
        ("plan", &["note", "buddy", "shaman"]),
        ("build.a", &["gob"]), ("build.b", &["buddy"]),
        ("visitor", &["note", "chief", "chief"]),
        ("chief.a", &["chief", "note"]), ("chief.b", &["chief", "note"]), ("chief.c", &["chief", "hero", "chief", "note"]),
        ("envoy", &["note", "envoy", "envoy", "envoy", "buddy", "envoy", "hero", "envoy", "envoy", "envoy"]),
        ("named", &["shaman"]),
        ("flag.a", &["gob"]), ("flag.b", &["buddy"]), ("flag.c", &["shaman"]),
        ("whisper", &["note", "unknown", "hero", "unknown", "unknown", "scale"]),
        ("whisper.human", &["unknown"]), ("whisper.beast", &["unknown"]), ("whisper.middle", &["unknown"]),
        ("quiet", &["hero"]),
        ("finish", &["flag"]),
    ],
    // Tasting teaches; by the end of the chapter every element has its skill.
    lessons: &[
        ("taste", "temperature_control"),
        ("cook", "water_storage"), ("cook", "packing_knot"), ("cook", "pottery"),
        ("source", "swift_walk"), ("crystal", "keen_senses"), ("quiet", "puppet_play"),
    ],
    errand: &["mushroom", "fireberry", "bitter_root"],
    people: &["gob", "shaman", "buddy", "wolf", "hunter", "envoy", "kid"],
};

impl super::Story {
    pub(super) fn den_people(&self) -> Vec<Npc> {
        let mut out = vec![];
        let mut add = |id: &str, x, z| out.push(Npc::new(id, x, z));
        if self.at("stray", "trail") {
            add("wolf", -0.9, -6.4);
        }
        if self.at("stray_after", "camp") {
            add("gob0", 0.6, -2.2);
        }
        if !self.reached("camp") {
            return out;
        }
        add("shaman", DEN_POT.0 - 1.5, DEN_POT.1 - 0.9);
        if self.reached("grown") {
            add("buddy", 3.5, -0.9);
        } else {
            add("gob0", DEN_POT.0 + 1.7, DEN_POT.1 - 0.4);
        }
        add("gob1", 0.4, 4.6);
        add("gob2", -2.6, 2.4);
        if self.at("kids", "sleep") {
            add("kid0", 5.6, -0.8);
            add("kid1", 6.4, -1.6);
        }
        if self.at("hunters", "alarm") {
            add("hunter0", 5.9, -0.2);
            add("hunter1", 6.8, -1.1);
        }
        // Whoever was led back into the woods stays there.
        if self.reached("field") {
            add("beast", -6.4, 6.6);
        }
        out.extend(self.den_friends());
        out.extend(self.den_winter());
        out
    }
    pub(super) fn nest_guests(&self) -> Vec<Npc> {
        let mut out = vec![];
        let mut add = |id: &str, x, z| out.push(Npc::new(id, x, z));
        if self.gathered_at_home() {
            add("buddy", -1.3, 0.1);
            add("shaman", -2.5, 0.2);
            add("gob0", 1.2, 0.1);
            if self.at("visitor", "envoy") {
                add("chief", 2.5, 0.2);
            } else if self.at("envoy", "named") {
                add("envoy", 2.7, 0.2);
            }
        }
        if self.town_open() {
            if self.since("asked") && self.picked("helpers", 1) || self.since("bat") {
                add("sisi", -9.4, 0.4);
            }
            if self.since("chapter2") && self.picked("hiel", 1) {
                add("hiel", -9.2, -3.4);
            }
            add("beast", 9.6, 0.4);
            if self.picked("chief", 2) {
                add("lika", -9.4, 6.0);
            }
            if self.lives_here() {
                add("cloak", 9.4, 6.2);
            }
        }
        out
    }
}
