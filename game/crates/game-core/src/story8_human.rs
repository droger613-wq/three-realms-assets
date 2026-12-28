//! The last chapter of the human story as data: rain that has stopped in the
//! air, two halves of a name, and a cat on top of an umbrella stand.
use super::{near, Chapter, Fight, Step::*, LOOKS};

#[rustfmt::skip]
pub(super) const HUMAN8: Chapter = Chapter {
    prefix: "ch8",
    steps: &[
        ("rain8", Say), ("lost8", Say), ("called8", Say), ("hold8", Pick), ("cross8", Say), ("find81", near(LOOKS[0])), ("look81", Say),
        ("find82", near(LOOKS[1])), ("look82", Say), ("find83", near(LOOKS[2])), ("look83", Say), ("shop8", Say), ("give8", Pick), ("stamp8", Say),
        ("stamp_fight8", Fight(Fight::Stamps)), ("papers8", Say), ("back8", Pick), ("faded8", Say), ("name8", Say), ("falls8", Say), ("clear8", Say),
        ("chat8", Ask), ("shake8", Say), ("scale8", Say), ("face8", Pick), ("scale_fight8", Fight(Fight::Scale)), ("calm8", Say), ("end8", Pick),
        ("door8", Say), ("dinner8", Say), ("bye8", Say), ("gone8", Say), ("days8", Pick), ("letter8", Say), ("cat8", NameCat), ("named8", Say),
        ("ending8", Say), ("chapter8", Say),
    ],
    questions: &[
        ("hold8", 3), ("give8", 3), ("back8", 3), ("chat8", 4), ("face8", 3), ("end8", 3), ("days8", 3),
    ],
    scenes: &[
        ("rain8", &["note", "note", "ryan", "ryan", "note", "note", "hero", "ryan", "note", "ryan", "hero", "ryan", "note", "ryan", "hero", "ryan"]),
        ("lost8", &["note", "ryan", "hero", "note", "ryan", "note", "hero"]), ("called8", &["ryan", "note", "ryan", "hero"]),
        ("hold8.a", &["dragon", "note", "note"]), ("hold8.b", &["ryan", "note"]), ("hold8.c", &["ryan", "note"]),
        ("cross8", &["note", "note", "ryan", "ryan", "note", "umbrella", "note", "hero", "umbrella", "umbrella", "hero"]), ("look81", &["hero"]),
        ("look82", &["ryan"]), ("look83", &["ryan"]),
        ("shop8", &["note", "hero", "ryan", "note", "umbrella", "umbrella", "umbrella", "note", "hero", "umbrella", "umbrella", "note"]),
        ("give8.a", &["umbrella", "note"]), ("give8.b", &["umbrella", "note"]), ("give8.c", &["umbrella", "note"]),
        ("stamp8", &["note", "note", "note", "stamp", "stamp", "note", "ryan", "hero"]),
        ("papers8", &["note", "note", "ryan", "ryan", "note", "hero", "ryan", "hero", "note", "ryan"]), ("back8.a", &["ryan", "note"]),
        ("back8.b", &["ryan", "note"]), ("back8.c", &["ryan", "note"]), ("faded8", &["note"]),
        ("name8", &["note", "umbrella", "umbrella", "ryan", "note", "ryan", "note", "umbrella", "ryan", "ryan", "umbrella", "note", "hero", "umbrella", "hero", "note", "umbrella", "umbrella", "umbrella", "note", "umbrella", "umbrella", "umbrella", "hero", "note", "note", "note", "ryan", "ryan", "note", "umbrella"]),
        ("falls8", &["note", "umbrella", "note", "hero", "ryan", "note"]), ("clear8", &["note", "note", "haru", "haru"]),
        ("chat8.a", &["haru", "haru"]), ("chat8.b", &["ryan", "ryan"]), ("chat8.c", &["haru", "haru"]), ("shake8", &["note"]),
        ("scale8", &["note", "hero", "note", "balance", "balance", "balance", "note", "haru", "hero", "ryan", "balance"]),
        ("face8.a", &["ryan", "note", "note"]), ("face8.b", &["haru", "note", "note"]), ("face8.c", &["note", "lika", "note", "note"]),
        ("calm8", &["note", "balance", "balance", "note", "note", "hero", "balance", "balance", "hero", "note", "note", "haru", "ryan", "hero", "note", "haru", "haru", "note"]),
        ("end8.a", &["haru", "hero", "ryan", "note"]), ("end8.b", &["ryan", "hero", "haru", "note"]), ("end8.c", &["haru", "hero", "ryan", "note"]),
        ("door8", &["note", "note", "ryan", "ryan", "hero", "ryan", "note", "hero", "haru", "hero"]),
        ("dinner8", &["note", "lika", "note", "lika", "hero", "lika", "note", "note", "haru", "note", "grum", "haru", "haru", "note", "grum", "haru", "grum", "grum", "note", "villager"]),
        ("dinner8.human", &["king"]), ("dinner8.beast", &["ox"]), ("dinner8.middle", &["fio"]),
        ("bye8", &["note", "haru", "grum", "note", "grum", "haru", "haru", "note", "hero", "haru", "note", "crowd", "note", "haru"]),
        ("gone8", &["note"]), ("days8.a", &["lika", "note"]), ("days8.b", &["ryan", "note"]), ("days8.c", &["dragon", "note", "note"]),
        ("letter8", &["note", "note", "lika", "note", "hero", "hero", "hero", "note", "hero", "hero", "hero", "note", "hero", "hero", "hero", "note", "lika", "hero", "hero", "note", "hero"]),
        ("named8", &["note", "note", "note", "cat", "lika", "hero"]), ("ending8.a", &["note"]), ("ending8.b", &["note"]), ("ending8.c", &["note"]),
        ("chapter8", &["flag"]),
    ],
    lessons: &[],
    errand: &[],
    people: &[],
};
