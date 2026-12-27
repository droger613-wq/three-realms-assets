//! Chapter 7 of the monster story as data: a number nobody can say, a book
//! that has gone blank, and what an old king heard three times.
use super::{near, Chapter, Fight, Goal::*, Step::*, DOOR, FALLEN};
use crate::world::DEN_POT;

#[rustfmt::skip]
pub(super) const BEAST7: Chapter = Chapter {
    prefix: "m7",
    steps: &[
        ("morning7", Say), ("rice7", Pick), ("supply7", Goal(Errand)), ("gear7", near(DEN_POT)), ("packed7", Say), ("set7", near(DOOR)),
        ("top7", Say), ("lamp7", Pick), ("fall7", Say), ("find71", near(FALLEN[0])), ("name71", Say), ("find72", near(FALLEN[1])), ("name72", Say),
        ("find73", near(FALLEN[2])), ("name73", Say), ("dusk7", Say), ("shade_fight7", Fight(Fight::Forgotten)), ("after7", Say), ("who7", Pick),
        ("calm7", Say), ("camp7", Say), ("chat7", Ask), ("blank7", Say), ("grow7", Say), ("grown7", Say), ("face7", Pick),
        ("blank_fight7", Fight(Fight::Blank)), ("stars7", Say), ("door7", Say), ("gone7", Say), ("watch7", Pick), ("gift7", Pick), ("fly7", Say),
        ("chapter7", Say),
    ],
    questions: &[
        ("rice7", 3), ("lamp7", 3), ("who7", 3), ("chat7", 4), ("face7", 3), ("watch7", 3), ("gift7", 3),
    ],
    scenes: &[
        ("morning7", &["note", "buddy", "buddy", "note", "gob", "envoy", "hero", "buddy", "buddy", "note", "tiger", "tiger", "note", "serpent", "ox", "serpent", "buddy", "hero", "buddy", "grum", "ox", "buddy"]),
        ("rice7.a", &["ox", "note"]), ("rice7.b", &["bat", "note"]), ("rice7.c", &["grum", "note"]), ("packed7", &["note", "sisi", "note"]),
        ("top7", &["note", "note", "buddy", "note", "note", "soldier", "ox", "soldier", "ox", "note", "note", "buddy"]),
        ("lamp7.a", &["soldier", "note"]), ("lamp7.b", &["ox", "note"]), ("lamp7.c", &["note", "note"]), ("fall7.a", &["note"]),
        ("fall7.b", &["note"]), ("fall7.c", &["note"]), ("fall7.end", &["note", "note", "buddy", "note"]), ("name71", &["buddy"]),
        ("name72", &["chef"]), ("name73", &["armor", "note", "note", "buddy"]),
        ("dusk7", &["note", "owl", "owl", "note", "envoy", "owl", "owl", "note", "owl", "note", "tiger", "captain", "tiger", "ox"]),
        ("after7", &["note", "ox", "note", "buddy", "owl", "buddy", "buddy", "chef", "bat", "bat", "note", "owl", "buddy"]),
        ("who7.a", &["owl", "note"]), ("who7.b", &["shaman", "note"]), ("who7.c", &["owl", "note"]), ("calm7", &["note"]),
        ("camp7", &["note", "buddy", "grum", "note", "grum", "grum", "grum", "note", "envoy", "grum", "grum", "note", "buddy", "buddy", "grum", "grum", "hero", "grum", "grum", "note", "grum", "grum", "note", "grum", "grum", "grum", "buddy", "buddy", "grum", "grum", "note", "grum"]),
        ("chat7.a", &["tiger", "tiger"]), ("chat7.b", &["envoy", "envoy"]), ("chat7.c", &["buddy", "buddy"]),
        ("blank7", &["note", "note", "note", "blank", "blank", "note", "buddy"]), ("grow7", &["note", "note", "note", "sisi", "note", "note"]),
        ("grown7", &["note", "note", "dragon", "note", "buddy"]), ("grown7.slime", &["hero"]), ("grown7.goblin", &["hero"]),
        ("grown7.skeleton", &["hero"]), ("grown7.dragon", &["hero"]), ("face7.a", &["owl", "note", "note"]), ("face7.b", &["buddy", "note", "note"]),
        ("face7.c", &["note", "note", "note"]), ("stars7", &["note", "note", "buddy", "note"]),
        ("door7", &["note", "note", "umbrella", "umbrella", "note", "grum", "umbrella", "grum", "note", "grum", "note", "grum", "umbrella", "umbrella", "grum", "grum", "note", "umbrella", "umbrella", "note", "umbrella", "buddy", "umbrella", "note"]),
        ("door7.human", &["umbrella"]), ("door7.beast", &["umbrella"]), ("door7.middle", &["umbrella"]),
        ("gone7", &["note", "note", "buddy", "buddy", "buddy", "note", "buddy", "buddy", "hero", "hero", "grum", "envoy", "grum"]),
        ("watch7.a", &["king", "note"]), ("watch7.b", &["tiger", "note"]), ("watch7.c", &["owl", "note"]), ("gift7.a", &["sisi", "note"]),
        ("gift7.b", &["bat", "note"]), ("gift7.c", &["ox", "note"]),
        ("fly7", &["note", "note", "chef", "shaman", "note", "hero", "buddy", "buddy", "note", "buddy", "hero", "crowd", "note", "dragon", "grum", "note"]),
        ("chapter7", &["flag"]),
    ],
    lessons: &[],
    errand: &["salt", "big_leaf", "fireberry"],
    people: &[],
};
