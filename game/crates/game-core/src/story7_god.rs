//! Chapter 7 of the god's story as data: a goddess who asks for help, a light
//! whose name slips away, and a child who draws the sun.
use super::god3::STEPS;
use super::{near, Chapter, Fight, Goal::*, Step::*, DOOR, FALLEN};

#[rustfmt::skip]
pub(super) const GOD7: Chapter = Chapter {
    prefix: "g7",
    steps: &[
        ("morning7", Say), ("rice7", Pick), ("supply7", Goal(Errand)), ("gear7", near(STEPS)), ("packed7", Say), ("set7", near(DOOR)), ("top7", Say),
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
        ("morning7", &["note", "sephia", "note", "sephia", "hero", "koyuki", "note", "sephia", "note", "crowd", "note", "sephia", "sephia", "sephia", "dad", "mom", "sephia", "sephia", "note", "king", "grum", "knight", "gob", "note", "sephia", "koyuki"]),
        ("rice7.a", &["koyuki", "note"]), ("rice7.b", &["dad", "note"]), ("rice7.c", &["sephia", "note"]), ("packed7", &["note", "note", "koyuki"]),
        ("packed7.noah", &["noah"]), ("packed7.guru", &["guru"]), ("packed7.mira", &["mira"]),
        ("top7", &["note", "note", "sephia", "sephia", "note", "note", "dad", "mom", "hero", "koyuki", "hero", "note", "koyuki", "alicia"]),
        ("lamp7.a", &["knight", "note"]), ("lamp7.b", &["ox", "note"]), ("lamp7.c", &["sephia", "note"]), ("fall7.a", &["note"]),
        ("fall7.b", &["note"]), ("fall7.c", &["note"]), ("fall7.end", &["note", "note", "sephia", "hero"]), ("name71", &["mom"]),
        ("name72", &["pope"]), ("name73", &["sephia", "note", "sephia", "sephia"]),
        ("dusk7", &["note", "note", "koyuki", "hero", "note", "koyuki", "note", "note", "koyuki", "note", "agent", "koyuki", "hero"]),
        ("after7", &["note", "note", "granny", "koyuki", "granny", "fishman", "kid", "note", "hero", "hero", "note"]),
        ("who7.a", &["alicia", "note"]), ("who7.b", &["oldtree", "note"]), ("who7.c", &["koyuki", "note"]), ("calm7", &["note", "note", "koyuki"]),
        ("camp7", &["note", "note", "koyuki", "koyuki", "note", "hero", "koyuki", "koyuki", "note", "koyuki", "koyuki", "note", "hero", "koyuki", "note", "note", "hero", "hero", "note", "note", "koyuki", "hero", "note", "koyuki", "koyuki", "koyuki", "koyuki", "note", "note", "agent", "note", "note", "koyuki", "hero", "koyuki", "hero", "koyuki", "note", "sephia", "note", "sephia", "sephia", "note", "sephia", "sephia"]),
        ("chat7.a", &["sephia", "sephia"]), ("chat7.b", &["agent", "agent"]), ("chat7.c", &["koyuki", "hero", "koyuki"]),
        ("blank7", &["note", "note", "note", "blank", "blank", "koyuki", "koyuki"]), ("grow7", &["note", "note", "note", "sephia", "note", "note"]),
        ("grown7", &["note", "note", "dragon", "note", "koyuki"]), ("face7.a", &["agent", "note", "note"]), ("face7.b", &["sephia", "note", "note"]),
        ("face7.c", &["note", "note", "note"]), ("stars7", &["note", "note", "koyuki", "note", "koyuki", "note"]),
        ("door7", &["note", "note", "note", "umbrella", "umbrella", "koyuki", "umbrella", "umbrella", "note", "koyuki", "umbrella", "sephia", "sephia", "note", "umbrella", "umbrella", "note", "sephia", "note", "note", "kid", "sephia", "kid", "note", "note", "note", "hero", "sephia", "note", "umbrella", "note", "umbrella", "umbrella", "hero", "hero"]),
        ("door7.human", &["umbrella"]), ("door7.beast", &["umbrella"]), ("door7.middle", &["umbrella"]),
        ("gone7", &["note", "note", "koyuki", "koyuki", "note", "koyuki", "hero", "koyuki", "koyuki", "sephia", "sephia"]),
        ("watch7.a", &["pope", "note"]), ("watch7.b", &["grum", "note"]), ("watch7.c", &["mom", "note", "note"]), ("gift7.a", &["mom", "note"]),
        ("gift7.b", &["sephia", "note"]), ("gift7.c", &["koyuki", "note"]),
        ("fly7", &["note", "note", "dad", "ichi", "ichi", "note", "koyuki", "sephia", "note", "crowd", "note", "koyuki", "dragon", "hero", "note"]),
        ("chapter7", &["flag"]),
    ],
    lessons: &[],
    errand: &["salt", "big_leaf", "water_grass"],
    people: &[],
};
