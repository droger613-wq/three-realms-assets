//! Chapter 6 of the god's story as data: the same prayer on both banks, a
//! goddess who has to speak, and a light that is in two places at once.
use super::god3::STEPS;
use super::{near, Chapter, Fight, Goal::*, Step::*, DOOR, NOTICES};

#[rustfmt::skip]
pub(super) const GOD6: Chapter = Chapter {
    prefix: "g6",
    steps: &[
        ("leave6", Say), ("soup6", Pick), ("supply6", Goal(Errand)), ("gear6", near(STEPS)), ("packed6", Say), ("set6", near(DOOR)), ("river6", Say),
        ("pot6", Pick), ("badge6", Say), ("streets6", Say), ("desk61", near(NOTICES[0])), ("test61", Say), ("desk62", near(NOTICES[1])),
        ("test62", Say), ("desk63", near(NOTICES[2])), ("test63", Say), ("echo6", Say), ("chill_fight6", Fight(Fight::Chills)), ("after6", Say),
        ("heart6", Pick), ("open6", Say), ("candles6", Say), ("chat6", Ask), ("speak6", Say), ("shout6", Say), ("throne6", Say), ("frost6", Pick),
        ("frost_fight6", Fight(Fight::Frost)), ("chair6", Say), ("gate6", Say), ("dark6", Say), ("meet6", Say), ("road6", Pick), ("gift6", Pick),
        ("tail6", Say), ("sleep6", Say), ("chapter6", Say),
    ],
    questions: &[
        ("soup6", 3), ("pot6", 3), ("heart6", 3), ("chat6", 4), ("frost6", 3), ("road6", 3), ("gift6", 3),
    ],
    scenes: &[
        ("leave6", &["note", "sephia", "koyuki", "sephia", "note", "hero", "sephia", "sephia", "note", "mom", "sephia", "note", "ichi", "note", "koyuki", "koyuki", "note", "agent", "hero", "note", "sephia", "sephia", "note", "alicia", "alicia", "koyuki"]),
        ("soup6.a", &["koyuki", "note"]), ("soup6.b", &["mom", "note"]), ("soup6.c", &["sephia", "note"]), ("packed6.noah", &["noah"]),
        ("packed6.guru", &["guru"]), ("packed6.mira", &["mira"]), ("packed6.end", &["note", "armor", "dad", "armor"]),
        ("river6", &["note", "note", "koyuki", "note", "agent", "sephia", "hero", "sephia", "note", "sephia", "sephia", "sephia"]),
        ("pot6.a", &["soldier", "note"]), ("pot6.b", &["note", "note"]), ("pot6.c", &["note", "note"]), ("badge6.a", &["note"]),
        ("badge6.b", &["note"]), ("badge6.c", &["note"]), ("streets6", &["sephia", "hero"]), ("test61", &["granny"]), ("test62", &["knight"]),
        ("test63", &["kid", "note", "sephia", "kid", "sephia"]),
        ("echo6", &["note", "koyuki", "note", "koyuki", "koyuki", "note", "hero", "agent", "hero", "note", "sephia", "sephia", "note"]),
        ("after6", &["alicia", "note", "koyuki", "sephia", "hero", "hero"]), ("heart6.a", &["sephia", "note"]),
        ("heart6.b", &["sephia", "note", "note"]), ("heart6.c", &["sephia", "note", "note"]), ("open6", &["note", "captain", "note"]),
        ("candles6", &["note", "note", "pope", "pope", "note", "sephia", "sephia", "sephia", "pope", "sephia", "note", "pope", "sephia", "sephia", "pope", "note", "koyuki", "koyuki", "koyuki", "koyuki", "note", "hero", "koyuki"]),
        ("chat6.a", &["pope", "koyuki", "pope"]), ("chat6.b", &["sephia", "sephia"]), ("chat6.c", &["dad", "mom"]),
        ("speak6", &["note", "pope", "sephia", "note"]), ("shout6", &["note", "dad", "kid", "note", "note"]),
        ("throne6", &["note", "note", "note", "frost", "frost", "sephia", "frost", "note", "koyuki"]), ("frost6.a", &["agent", "note"]),
        ("frost6.b", &["sephia", "note"]), ("frost6.c", &["note", "note"]), ("chair6", &["note", "sephia", "koyuki", "note", "sephia"]),
        ("gate6", &["note", "agent", "koyuki", "sephia", "note", "hero", "hero", "koyuki", "note", "koyuki", "hero", "koyuki", "koyuki", "note", "hero", "hero", "note", "koyuki", "koyuki", "note", "note", "note", "note", "note", "note", "tiger", "note", "hero", "note", "umbrella", "hero", "umbrella", "note", "umbrella", "hero", "umbrella", "hero", "note", "sephia", "umbrella", "sephia", "sephia", "note", "sephia", "sephia", "note", "note", "umbrella", "umbrella"]),
        ("gate6.human", &["umbrella"]), ("gate6.beast", &["umbrella"]), ("gate6.middle", &["umbrella"]),
        ("gate6.end", &["note", "koyuki", "tiger", "note", "note"]),
        ("dark6", &["koyuki", "note", "koyuki", "note", "koyuki", "koyuki", "note", "note", "note", "note", "hero", "koyuki", "hero", "note", "koyuki"]),
        ("meet6", &["note", "note", "king", "grum", "note", "note", "grum", "koyuki", "grum", "grum", "note", "koyuki"]),
        ("road6.a", &["pope", "note"]), ("road6.b", &["tiger", "note"]), ("road6.c", &["koyuki", "note"]), ("gift6.a", &["koyuki", "note"]),
        ("gift6.b", &["agent", "note"]), ("gift6.c", &["sephia", "note"]),
        ("tail6", &["note", "kid", "sephia", "note", "note", "hero", "umbrella", "umbrella", "note", "umbrella", "umbrella", "hero", "umbrella", "note", "koyuki", "koyuki", "note", "umbrella", "note", "koyuki", "note"]),
        ("sleep6", &["note", "note", "sephia", "note", "sephia", "sephia", "note", "hero", "note", "sephia", "sephia", "koyuki", "hero", "note", "koyuki"]),
        ("chapter6", &["flag"]),
    ],
    lessons: &[],
    errand: &["salt", "mushroom", "water_grass"],
    people: &[],
};
