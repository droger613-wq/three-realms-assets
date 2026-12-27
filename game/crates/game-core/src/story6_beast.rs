//! Chapter 6 of the monster story as data: three generals behind three doors,
//! a fourth who holds a door shut, and porridge that has to be warmed up.
use super::{near, Chapter, Fight, Goal::*, Step::*, DOOR, NOTICES};
use crate::world::DEN_POT;

#[rustfmt::skip]
pub(super) const BEAST6: Chapter = Chapter {
    prefix: "m6",
    steps: &[
        ("leave6", Say), ("soup6", Pick), ("supply6", Goal(Errand)), ("gear6", near(DEN_POT)), ("packed6", Say), ("set6", near(DOOR)),
        ("river6", Say), ("pot6", Pick), ("badge6", Say), ("streets6", Say), ("desk61", near(NOTICES[0])), ("test61", Say),
        ("desk62", near(NOTICES[1])), ("test62", Say), ("desk63", near(NOTICES[2])), ("test63", Say), ("echo6", Say), ("stairs6", Say),
        ("chill_fight6", Fight(Fight::Chills)), ("back6", Say), ("heart6", Pick), ("cold6", Say), ("room6", Say), ("chat6", Ask), ("shout6", Say),
        ("speak6", Say), ("throne6", Say), ("frost6", Pick), ("frost_fight6", Fight(Fight::Frost)), ("chair6", Say), ("gate6", Say), ("wake6", Say),
        ("meet6", Say), ("road6", Pick), ("gift6", Pick), ("tail6", Say), ("sleep6", Say), ("chapter6", Say),
    ],
    questions: &[
        ("soup6", 3), ("pot6", 3), ("heart6", 3), ("chat6", 4), ("frost6", 3), ("road6", 3), ("gift6", 3),
    ],
    scenes: &[
        ("leave6", &["note", "buddy", "buddy", "gob", "buddy", "note", "sisi", "hero", "note", "envoy", "envoy", "hero", "envoy", "shaman", "buddy", "shaman"]),
        ("soup6.a", &["bat", "note"]), ("soup6.b", &["buddy", "note"]), ("soup6.c", &["shaman", "note"]), ("packed6", &["note", "buddy"]),
        ("river6", &["note", "note", "sentry", "buddy", "sentry", "note", "sentry", "buddy", "note", "sentry", "hero", "sentry"]),
        ("pot6.a", &["note", "note"]), ("pot6.b", &["sentry", "note"]), ("pot6.c", &["buddy", "note"]), ("badge6.a", &["note"]),
        ("badge6.b", &["note"]), ("badge6.c", &["note"]), ("streets6", &["note", "chef", "chef", "buddy", "chef"]), ("test61", &["ox"]),
        ("test62", &["serpent"]), ("test63", &["owl", "note", "hero", "note", "ox", "serpent", "owl", "buddy", "buddy", "note"]),
        ("echo6", &["note", "ox", "buddy", "note", "buddy", "buddy", "note", "note", "buddy", "note", "buddy", "hero", "note", "serpent", "owl", "envoy", "note", "note", "ox", "envoy", "hero"]),
        ("stairs6", &["note"]), ("back6", &["note", "note", "tiger", "tiger", "ox", "tiger", "note", "buddy", "note", "note"]),
        ("back6.slime", &["hero"]), ("back6.goblin", &["hero"]), ("back6.skeleton", &["hero"]), ("back6.dragon", &["hero"]),
        ("back6.end", &["hero", "tiger", "note"]), ("heart6.a", &["hiel", "note"]), ("heart6.b", &["shaman", "note"]),
        ("heart6.c", &["buddy", "note"]),
        ("cold6", &["note", "buddy", "tiger", "note", "envoy", "tiger", "tiger", "hero", "tiger", "tiger", "ox", "tiger", "note", "ox", "serpent", "owl", "note", "buddy", "buddy", "note", "tiger", "tiger", "buddy", "note", "note", "tiger", "buddy", "tiger", "note"]),
        ("room6", &["note", "note", "note", "envoy", "umbrella", "note", "hero", "umbrella", "note"]), ("chat6.a", &["umbrella", "umbrella"]),
        ("chat6.b", &["umbrella", "umbrella"]), ("chat6.c", &["umbrella", "hero", "umbrella"]),
        ("shout6", &["note", "sentry", "note", "buddy", "ox", "serpent"]), ("speak6", &["note", "note", "hero", "buddy", "note", "note"]),
        ("throne6", &["note", "note", "note", "frost", "ox", "frost", "note", "buddy", "buddy"]), ("frost6.a", &["tiger", "note"]),
        ("frost6.b", &["buddy", "note"]), ("frost6.c", &["note", "note"]), ("chair6", &["note", "buddy", "chef", "note", "hero", "ox", "buddy"]),
        ("gate6", &["note", "note", "ox", "hero", "note", "note", "buddy", "note", "umbrella", "umbrella", "note", "envoy", "umbrella", "envoy", "envoy", "note", "note", "umbrella", "hero", "note", "note", "note", "umbrella"]),
        ("gate6.human", &["umbrella"]), ("gate6.beast", &["umbrella"]), ("gate6.middle", &["umbrella"]),
        ("gate6.end", &["buddy", "ox", "buddy", "note", "note", "tiger", "tiger"]),
        ("wake6", &["note", "note", "grum", "buddy", "buddy", "grum", "note", "grum", "buddy"]),
        ("meet6", &["note", "note", "king", "grum", "king", "grum", "note", "note", "fio", "grum", "note", "grum", "envoy", "grum", "note", "grum", "note", "grum", "ox", "grum", "serpent", "grum", "grum", "grum", "note", "buddy", "grum"]),
        ("road6.a", &["king", "note"]), ("road6.b", &["ox", "note"]), ("road6.c", &["buddy", "note"]), ("gift6.a", &["sisi", "note"]),
        ("gift6.b", &["owl", "note"]), ("gift6.c", &["grum", "note"]),
        ("tail6", &["note", "armor", "tiger", "armor", "tiger", "note", "umbrella", "hero", "umbrella", "note", "umbrella", "umbrella", "hero", "umbrella", "hero", "umbrella", "hero", "note", "buddy", "note"]),
        ("sleep6", &["note", "buddy", "note", "note", "dragon", "tiger", "tiger", "note", "grum", "hero", "note", "buddy"]), ("chapter6", &["flag"]),
    ],
    lessons: &[],
    errand: &["salt", "mushroom", "fireberry"],
    people: &[],
};
