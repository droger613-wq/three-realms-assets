//! The last chapter of the monster story as data: a lid full of letters, a
//! question asked for the second time, and a follower who can count to all.
use super::{near, Chapter, Fight, Step::*, LOOKS};

#[rustfmt::skip]
pub(super) const BEAST8: Chapter = Chapter {
    prefix: "m8",
    steps: &[
        ("recap8", Say), ("rain8", Say), ("lost8", Say), ("called8", Say), ("hold8", Pick), ("cross8", Say), ("find81", near(LOOKS[0])), ("look81", Say),
        ("find82", near(LOOKS[1])), ("look82", Say), ("find83", near(LOOKS[2])), ("look83", Say), ("shop8", Say), ("give8", Pick), ("stamp8", Say),
        ("stamp_fight8", Fight(Fight::Stamps)), ("papers8", Say), ("back8", Pick), ("faded8", Say), ("name8", Say), ("falls8", Say), ("clear8", Say), ("why8", Say),
        ("chat8", Ask), ("shake8", Say), ("scale8", Say), ("face8", Pick), ("scale_fight8", Fight(Fight::Scale)), ("calm8", Say), ("end8", Pick),
        ("door8", Say), ("dinner8", Say), ("bye8", Say), ("gone8", Say), ("days8", Pick), ("letter8", Say), ("cat8", NameCat), ("named8", Say),
        ("ending8", Say), ("chapter8", Say),
    ],
    questions: &[
        ("hold8", 3), ("give8", 3), ("back8", 3), ("chat8", 4), ("face8", 3), ("end8", 3), ("days8", 3),
    ],
    scenes: &[
        ("recap8", &["note", "note", "note", "note", "note", "note", "note", "note"]),
        ("rain8", &["note", "note", "grum", "hero", "note", "grum", "hero", "grum", "note", "grum", "hero"]),
        ("lost8", &["note", "grum", "hero", "note", "grum", "note", "note"]),
        ("called8", &["hero", "hero", "note", "grum", "hero", "note", "hero", "note", "note"]), ("hold8.a", &["dragon", "grum", "note"]),
        ("hold8.b", &["grum", "note"]), ("hold8.c", &["note", "note"]),
        ("cross8", &["note", "grum", "hero", "note", "note", "umbrella", "note", "grum", "umbrella", "grum", "note", "hero", "umbrella", "hero"]),
        ("look81", &["hero"]), ("look82", &["grum"]), ("look83", &["hero"]),
        ("shop8", &["note", "hero", "grum", "note", "umbrella", "umbrella", "umbrella", "grum", "umbrella", "note", "note"]),
        ("give8.a", &["umbrella", "note"]), ("give8.b", &["umbrella", "note"]), ("give8.c", &["umbrella", "note"]),
        ("stamp8", &["note", "note", "note", "stamp", "stamp", "note", "grum", "hero"]),
        ("papers8", &["note", "note", "hero", "grum", "note", "grum", "note", "note", "hero", "hero"]), ("back8.a", &["grum", "note"]),
        ("back8.b", &["grum", "note"]), ("back8.c", &["grum", "note"]), ("faded8", &["note"]),
        ("name8", &["note", "umbrella", "umbrella", "note", "hero", "hero", "note", "umbrella", "umbrella", "note", "grum", "umbrella", "note", "umbrella", "grum", "umbrella", "grum", "note", "grum", "grum", "note", "note", "grum", "note", "note", "grum", "note", "note", "umbrella", "umbrella", "umbrella", "umbrella", "umbrella"]),
        ("falls8", &["note", "umbrella", "note", "grum", "grum", "haru", "note", "grum", "note"]), ("clear8", &["note", "note", "haru", "haru"]),
        ("why8", &["haru", "haru", "haru", "haru", "haru", "grum", "hero"]), ("chat8.a", &["haru", "haru"]), ("chat8.b", &["grum", "grum"]),
        ("chat8.c", &["haru", "haru"]), ("shake8", &["note"]),
        ("scale8", &["note", "hero", "note", "balance", "balance", "balance", "note", "grum", "balance", "grum"]),
        ("face8.a", &["grum", "note", "note"]), ("face8.b", &["haru", "note", "note"]), ("face8.c", &["note", "buddy", "note", "note"]),
        ("calm8", &["note", "balance", "balance", "note", "note", "hero", "balance", "balance", "grum", "note", "note", "haru", "grum", "hero", "note", "haru", "haru", "note"]),
        ("end8.a", &["grum", "hero", "haru", "note"]), ("end8.b", &["grum", "hero", "haru", "note"]), ("end8.c", &["haru", "hero", "grum", "note"]),
        ("door8", &["note", "note", "haru", "haru", "note", "grum", "haru", "grum"]),
        ("dinner8", &["note", "note", "buddy", "note", "buddy", "buddy", "note", "buddy", "buddy", "note", "hero", "buddy", "hero", "note", "buddy", "note", "haru", "note", "grum", "haru", "haru", "note", "envoy", "haru", "envoy", "note"]),
        ("dinner8.human", &["king"]), ("dinner8.beast", &["ox"]), ("dinner8.middle", &["serpent"]),
        ("bye8", &["note", "haru", "grum", "note", "grum", "haru", "haru", "note", "buddy", "note", "crowd", "note", "haru"]), ("gone8", &["note"]),
        ("days8.a", &["buddy", "note"]), ("days8.b", &["grum", "note"]), ("days8.c", &["buddy", "note"]),
        ("letter8", &["note", "note", "buddy", "note", "hero", "hero", "hero", "note", "hero", "hero", "hero", "note", "note", "hero", "hero", "hero", "note", "buddy", "hero", "hero", "note", "note", "hero", "buddy"]),
        ("named8", &["note", "note", "note", "cat", "buddy", "hero"]), ("ending8.a", &["note", "note", "note"]), ("ending8.b", &["note", "note", "note"]),
        ("ending8.c", &["note", "note", "note"]),
        ("chapter8", &["flag"]),
    ],
    lessons: &[],
    errand: &[],
    people: &[],
};
