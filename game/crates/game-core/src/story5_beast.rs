//! Chapter 5 of the monster story as data: the castle where everybody eats
//! behind closed doors, and a letter that is twenty years late.
use super::{near, Chapter, Fight, Goal::*, Step::*, DOOR, NOTICES};
use crate::world::DEN_POT;

#[rustfmt::skip]
pub(super) const BEAST5: Chapter = Chapter {
    prefix: "m5",
    steps: &[
        ("leave5", Say), ("bag5", Pick), ("supply5", Goal(Errand)), ("gear5", near(DEN_POT)), ("packed5", Say), ("set5", near(DOOR)),
        ("river5", Say), ("gates5", Pick), ("badge5", Say), ("city5", Say), ("desk51", near(NOTICES[0])), ("test51", Say),
        ("desk52", near(NOTICES[1])), ("test52", Say), ("desk53", near(NOTICES[2])), ("test53", Say), ("open5", Say),
        ("tourney5", Fight(Fight::Tourney)), ("champion5", Say), ("word5", Pick), ("supper5", Say), ("letter5", Say), ("chat5", Ask),
        ("speak5", Say), ("night5", Say), ("armor5", Pick), ("armor_fight5", Fight(Fight::Armor)), ("rest5", Say), ("gate5", Say), ("bridge5", Pick),
        ("gift5", Pick), ("sleep5", Say), ("chapter5", Say),
    ],
    questions: &[
        ("bag5", 3), ("gates5", 3), ("word5", 3), ("chat5", 4), ("armor5", 3), ("bridge5", 3), ("gift5", 3),
    ],
    scenes: &[
        ("leave5", &["buddy", "gob", "buddy", "note", "hero", "envoy", "envoy", "buddy", "note", "hero", "envoy", "shaman", "gob", "shaman"]),
        ("bag5.a", &["sisi", "note"]), ("bag5.b", &["shaman", "note"]), ("bag5.c", &["sisi", "note"]),
        ("packed5", &["note", "buddy", "note", "hero"]),
        ("river5", &["note", "buddy", "envoy", "buddy", "envoy", "note", "hero", "envoy", "envoy", "note", "note", "sentry", "buddy", "sentry", "note"]),
        ("gates5.a", &["buddy", "note"]), ("gates5.b", &["sentry", "note"]), ("gates5.c", &["note", "note"]), ("badge5.a", &["note"]),
        ("badge5.b", &["note"]), ("badge5.c", &["note"]),
        ("city5", &["buddy", "note", "hero", "envoy", "chef", "chef", "buddy", "chef", "note", "buddy", "note"]), ("city5.slime", &["hero"]),
        ("city5.goblin", &["hero"]), ("city5.skeleton", &["hero"]), ("city5.dragon", &["hero"]), ("test51", &["envoy"]), ("test52", &["envoy"]),
        ("test53", &["envoy"]), ("open5.a", &["note"]), ("open5.b", &["note"]), ("open5.c", &["note"]),
        ("open5.end", &["note", "ox", "serpent", "owl", "tiger", "note", "dragon", "note", "hero", "chef", "buddy", "hero"]),
        ("champion5", &["note", "buddy", "chef", "buddy", "hero", "buddy", "buddy"]), ("word5.a", &["trader", "note"]),
        ("word5.b", &["sentry", "note"]), ("word5.c", &["serpent", "buddy", "note"]), ("supper5", &["note", "ox"]),
        ("letter5", &["grum", "buddy", "grum", "grum", "note", "hero", "grum", "note", "grum", "envoy", "note", "envoy", "envoy", "envoy", "note", "grum", "note", "grum", "note", "hero", "hero", "hero", "hero", "hero", "note", "hero", "note", "grum", "hero", "note", "grum", "grum", "envoy", "grum", "note", "grum", "grum", "envoy", "grum", "note"]),
        ("chat5.a", &["grum", "grum"]), ("chat5.b", &["grum", "grum", "buddy", "grum"]), ("chat5.c", &["grum", "grum"]),
        ("speak5", &["note", "grum", "grum", "envoy", "note"]),
        ("night5", &["note", "note", "buddy", "note", "buddy", "envoy", "hero", "envoy", "note", "armor", "chef", "armor", "buddy", "armor", "note", "note"]),
        ("armor5.a", &["envoy", "note"]), ("armor5.b", &["buddy", "note"]), ("armor5.c", &["note", "note"]),
        ("rest5", &["note", "armor", "hero", "armor", "buddy", "note", "note", "chef", "armor", "buddy", "armor", "note", "note", "note", "tiger", "hero", "note"]),
        ("gate5", &["note", "grum", "hero", "buddy", "envoy", "hero", "note", "note", "umbrella", "note", "grum", "note", "grum", "umbrella", "umbrella", "grum", "note", "grum", "envoy", "umbrella", "grum", "umbrella", "grum", "note", "umbrella", "note", "grum", "grum", "grum", "note", "umbrella", "umbrella"]),
        ("gate5.human", &["umbrella"]), ("gate5.beast", &["umbrella"]), ("gate5.middle", &["umbrella"]),
        ("gate5.end", &["hero", "umbrella", "note", "buddy", "note", "note", "ox", "grum"]), ("bridge5.a", &["envoy", "note"]),
        ("bridge5.b", &["ox", "note"]), ("bridge5.c", &["sisi", "note"]), ("gift5.a", &["buddy", "note"]), ("gift5.b", &["bat", "note"]),
        ("gift5.c", &["gob", "note"]),
        ("sleep5", &["note", "grum", "buddy", "grum", "note", "note", "buddy", "hero", "envoy", "note", "note", "serpent", "ox", "owl", "tiger", "note", "note", "buddy", "buddy", "note", "envoy", "hero", "buddy", "note", "hero", "buddy", "buddy"]),
        ("chapter5", &["flag"]),
    ],
    lessons: &[],
    errand: &["straw", "salt", "rush"],
    people: &[],
};
