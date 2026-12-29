//! The last chapter of the god's story as data: a light that is told who it
//! is, a bag with half of a name, and the taste of a sweet potato.
use super::{near, Chapter, Fight, Step::*, LOOKS};

#[rustfmt::skip]
pub(super) const GOD8: Chapter = Chapter {
    prefix: "g8",
    steps: &[
        ("recap8", Say), ("rain8", Say), ("lost8", Say), ("called8", Say), ("hold8", Pick), ("cross8", Say), ("find81", near(LOOKS[0])), ("look81", Say),
        ("find82", near(LOOKS[1])), ("look82", Say), ("find83", near(LOOKS[2])), ("look83", Say), ("shop8", Say), ("give8", Pick), ("stamp8", Say),
        ("stamp_fight8", Fight(Fight::Stamps)), ("papers8", Say), ("back8", Pick), ("faded8", Say), ("name8", Say), ("riddle8", Riddle(2)), ("found8", Say),
        ("falls8", Say), ("clear8", Say), ("why8", Say),
        ("chat8", Ask), ("shake8", Say), ("scale8", Say), ("face8", Pick), ("scale_fight8", Fight(Fight::Scale)), ("calm8", Say), ("end8", Pick),
        ("door8", Say), ("dinner8", Say), ("sweet8", Say), ("bye8", Say), ("gone8", Say), ("days8", Pick), ("letter8", Say), ("cat8", NameCat),
        ("named8", Say), ("ending8", Say), ("chapter8", Say),
    ],
    questions: &[
        ("hold8", 3), ("give8", 3), ("back8", 3), ("riddle8", 4), ("chat8", 4), ("face8", 3), ("end8", 3), ("days8", 3),
    ],
    scenes: &[
        ("recap8", &["note", "note", "note", "note", "note", "note", "note", "note"]),
        ("rain8", &["note", "note", "koyuki", "hero", "koyuki", "hero", "note", "sephia", "sephia"]), ("lost8", &["note", "koyuki", "hero", "note"]),
        ("called8", &["koyuki", "koyuki", "koyuki", "note", "agent", "hero", "agent", "sephia", "sephia", "note", "hero", "koyuki"]),
        ("hold8.a", &["agent", "note"]), ("hold8.b", &["koyuki", "note"]), ("hold8.c", &["sephia", "note"]),
        ("cross8", &["note", "note", "koyuki", "hero", "hero", "note", "note", "umbrella", "hero", "umbrella", "hero", "umbrella", "umbrella", "hero"]),
        ("look81", &["hero"]), ("look82", &["sephia"]), ("look83", &["koyuki"]),
        ("shop8", &["note", "hero", "note", "umbrella", "umbrella", "umbrella", "note", "koyuki", "umbrella", "koyuki", "note", "umbrella", "note"]),
        ("give8.a", &["umbrella", "note"]), ("give8.b", &["umbrella", "note"]), ("give8.c", &["umbrella", "note"]),
        ("stamp8", &["note", "note", "note", "stamp", "stamp", "note", "sephia", "sephia", "note", "sephia"]),
        ("papers8", &["note", "note", "koyuki", "koyuki", "note", "sephia", "hero", "note", "sephia", "hero", "koyuki", "note"]),
        ("back8.a", &["sephia", "note"]), ("back8.b", &["sephia", "note"]), ("back8.c", &["koyuki", "note"]), ("faded8", &["note"]),
        ("name8", &["note", "umbrella", "sephia", "note", "sephia", "agent", "koyuki", "umbrella", "note", "koyuki", "note", "koyuki", "koyuki", "note", "koyuki"]),
        ("riddle8.a", &["koyuki"]), ("riddle8.b", &["koyuki"]), ("riddle8.c", &["umbrella", "koyuki"]), ("riddle8.d", &["umbrella", "note", "koyuki"]),
        ("found8", &["koyuki", "koyuki", "koyuki", "note", "note", "hero", "sephia", "note", "note", "note", "sephia", "note", "umbrella", "umbrella", "umbrella", "umbrella"]), ("falls8", &["note", "sephia", "koyuki", "hero", "note", "hero", "note"]), ("clear8", &["note", "note", "haru", "haru", "sephia"]),
        ("why8", &["haru", "haru", "haru", "haru", "haru", "sephia", "haru", "hero"]), ("chat8.a", &["haru", "koyuki"]), ("chat8.b", &["sephia", "sephia"]),
        ("chat8.c", &["haru", "haru"]), ("shake8", &["note"]),
        ("scale8", &["note", "hero", "note", "balance", "balance", "balance", "note", "sephia", "balance", "note", "sephia", "sephia"]),
        ("face8.a", &["agent", "note", "note"]), ("face8.b", &["haru", "note", "note"]), ("face8.c", &["note", "note", "note"]),
        ("calm8", &["note", "balance", "balance", "note", "note", "hero", "balance", "balance", "sephia", "note", "note", "haru", "koyuki", "hero", "note", "sephia", "sephia", "note"]),
        ("end8.a", &["sephia", "hero", "koyuki", "note"]), ("end8.b", &["koyuki", "hero", "haru", "note"]),
        ("end8.c", &["haru", "hero", "koyuki", "note"]), ("door8", &["note", "note", "haru", "sephia", "note", "koyuki", "haru", "koyuki"]),
        ("dinner8", &["note", "note", "koyuki", "mom", "dad", "koyuki", "note", "haru", "note", "grum", "haru", "haru", "note", "grum", "haru", "grum", "grum", "note", "sephia", "note", "sephia", "sephia"]),
        ("sweet8", &["note", "note", "koyuki", "koyuki", "note", "koyuki", "note", "hero", "koyuki", "hero", "hero", "note", "koyuki"]),
        ("sweet8.human", &["pope"]), ("sweet8.beast", &["grum"]), ("sweet8.middle", &["alicia"]),
        ("bye8", &["note", "haru", "grum", "note", "grum", "haru", "haru", "note", "koyuki", "note", "crowd", "note", "haru"]), ("gone8", &["note"]),
        ("days8.a", &["koyuki", "note"]), ("days8.b", &["agent", "note"]), ("days8.c", &["sephia", "note"]),
        ("letter8", &["note", "note", "koyuki", "note", "hero", "hero", "hero", "koyuki", "note", "hero", "hero", "hero", "note", "note", "hero", "hero", "hero", "note", "koyuki", "hero", "hero", "note", "note", "hero"]),
        ("named8", &["note", "note", "note", "cat", "note", "koyuki", "hero"]), ("ending8.a", &["note", "note", "note"]), ("ending8.b", &["note", "note", "note"]),
        ("ending8.c", &["note", "note", "note"]), ("chapter8", &["flag"]),
    ],
    lessons: &[],
    errand: &[],
    people: &[],
};
