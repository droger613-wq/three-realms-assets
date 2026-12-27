//! Chapter 7 of the human story as data: a spoon without a name, a mountain
//! full of people, an answer to a letter, and half of a name.
use super::human3::SHED;
use super::{near, Chapter, Fight, Goal::*, Step::*, DOOR, FALLEN};

#[rustfmt::skip]
pub(super) const HUMAN7: Chapter = Chapter {
    prefix: "ch7",
    steps: &[
        ("morning7", Say), ("rice7", Pick), ("supply7", Goal(Errand)), ("gear7", near(SHED)), ("packed7", Say), ("set7", near(DOOR)), ("top7", Say),
        ("lamp7", Pick), ("fall7", Say), ("find71", near(FALLEN[0])), ("name71", Say), ("find72", near(FALLEN[1])), ("name72", Say),
        ("find73", near(FALLEN[2])), ("name73", Say), ("dusk7", Say), ("shade_fight7", Fight(Fight::Forgotten)), ("after7", Say), ("who7", Pick),
        ("calm7", Say), ("camp7", Say), ("chat7", Ask), ("blank7", Say), ("grow7", Say), ("grown7", Say), ("face7", Pick),
        ("blank_fight7", Fight(Fight::Blank)), ("stars7", Say), ("door7", Say), ("gone7", Say), ("watch7", Pick), ("gift7", Pick), ("fly7", Say),
        ("chapter7", Say),
    ],
    questions: &[
        ("rice7", 3), ("lamp7", 3), ("who7", 3), ("chat7", 4), ("face7", 3), ("watch7", 3), ("gift7", 3),
    ],
    scenes: &[
        ("morning7", &["note", "villager", "lika", "villager", "note", "baru", "king", "note", "hero", "villager", "note", "fio", "fio", "scholar", "scholar", "note", "ryan", "scholar", "note", "lika", "hero", "grum", "king", "hero", "hero"]),
        ("rice7.a", &["baru", "note"]), ("rice7.b", &["lika", "note"]), ("rice7.c", &["chief", "note"]),
        ("packed7", &["note", "ichi", "ryan", "note"]),
        ("top7", &["note", "note", "lika", "note", "note", "captain", "ox", "captain", "ox", "note", "hero"]), ("lamp7.a", &["soldier", "note"]),
        ("lamp7.b", &["ox", "note"]), ("lamp7.c", &["note", "note"]), ("fall7.a", &["note"]), ("fall7.b", &["note"]), ("fall7.c", &["note"]),
        ("fall7.end", &["note", "note", "scholar", "hero"]), ("name71", &["hero"]), ("name72", &["granny"]),
        ("name73", &["lika", "note", "note", "lika", "ryan"]), ("dusk7", &["note", "captain", "ox", "note", "captain", "ox"]),
        ("after7", &["note", "ox", "captain", "ox", "note", "note", "note"]), ("who7.a", &["scholar", "note"]), ("who7.b", &["note", "ox", "note"]),
        ("who7.c", &["lika", "note"]), ("calm7", &["note"]),
        ("camp7", &["note", "note", "note", "ryan", "note", "hero", "ryan", "note", "ryan", "note", "ryan", "ryan", "ryan", "ryan", "note", "lika", "ryan", "note", "ryan", "ryan", "ryan", "note", "hero", "ryan", "note", "note", "fio", "fio", "note", "ryan", "hero"]),
        ("chat7.a", &["ryan", "ryan"]), ("chat7.b", &["lika", "lika"]), ("chat7.c", &["fio", "fio"]),
        ("blank7", &["note", "note", "note", "blank", "blank", "note", "soldier", "captain"]),
        ("grow7", &["note", "note", "note", "lika", "note", "note"]), ("grown7", &["note", "note", "dragon", "note", "baru"]),
        ("face7.a", &["ryan", "note", "note"]), ("face7.b", &["fio", "note", "note"]), ("face7.c", &["note", "note", "note"]),
        ("stars7", &["note", "note", "alu", "captain", "note"]),
        ("door7", &["note", "note", "umbrella", "umbrella", "hero", "umbrella", "umbrella", "note", "ryan", "note", "ryan", "ryan", "note", "umbrella", "ryan", "note", "umbrella", "umbrella", "note", "umbrella", "hero", "umbrella"]),
        ("door7.human", &["umbrella"]), ("door7.beast", &["umbrella"]), ("door7.middle", &["umbrella"]),
        ("gone7", &["note", "note", "lika", "hero", "lika", "note", "king", "grum", "hero", "hero"]), ("watch7.a", &["king", "note"]),
        ("watch7.b", &["grum", "note"]), ("watch7.c", &["king", "grum", "note"]), ("gift7.a", &["lika", "note"]), ("gift7.b", &["scholar", "note"]),
        ("gift7.c", &["captain", "note"]),
        ("fly7", &["note", "note", "baru", "villager", "hero", "villager", "note", "chief", "hero", "crowd", "note", "dragon", "ryan", "note"]),
        ("chapter7", &["flag"]),
    ],
    lessons: &[],
    errand: &["salt", "big_leaf", "mushroom"],
    people: &[],
};
