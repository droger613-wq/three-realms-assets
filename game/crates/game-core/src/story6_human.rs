//! Chapter 6 of the human story as data: soup for a city behind closed
//! shutters, a hundred candles, a sweet that was never paid for, and a chair
//! that stands up by itself.
use super::human3::SHED;
use super::{near, Chapter, Fight, Goal::*, Step::*, DOOR, NOTICES};

#[rustfmt::skip]
pub(super) const HUMAN6: Chapter = Chapter {
    prefix: "ch6",
    steps: &[
        ("leave6", Say), ("soup6", Pick), ("supply6", Goal(Errand)), ("gear6", near(SHED)), ("packed6", Say), ("set6", near(DOOR)), ("river6", Say),
        ("pot6", Pick), ("badge6", Say), ("streets6", Say), ("desk61", near(NOTICES[0])), ("test61", Say), ("desk62", near(NOTICES[1])),
        ("test62", Say), ("desk63", near(NOTICES[2])), ("test63", Say), ("echo6", Say), ("guards6", Say), ("guard_fight6", Fight(Fight::Guards)),
        ("after6", Say), ("candles6", Say), ("heart6", Pick), ("open6", Say), ("coin6", Say), ("chat6", Ask), ("speak6", Say), ("throne6", Say),
        ("frost6", Pick), ("frost_fight6", Fight(Fight::Frost)), ("chair6", Say), ("gate6", Say), ("wake6", Say), ("meet6", Say), ("road6", Pick),
        ("gift6", Pick), ("tail6", Say), ("sleep6", Say), ("chapter6", Say),
    ],
    questions: &[
        ("soup6", 3), ("pot6", 3), ("heart6", 3), ("chat6", 4), ("frost6", 3), ("road6", 3), ("gift6", 3),
    ],
    scenes: &[
        ("leave6", &["note", "baru", "villager", "lika", "note", "taxman", "taxman", "ryan", "taxman", "note", "taxman", "taxman", "lika", "note", "lika", "ichi", "hero", "taxman", "hero", "fio", "note", "note", "lika", "fio", "note"]),
        ("soup6.a", &["baru", "note"]), ("soup6.b", &["chief", "note"]), ("soup6.c", &["lika", "note"]),
        ("packed6", &["note", "ryan", "hero", "ryan"]),
        ("river6", &["note", "note", "lika", "note", "captain", "hero", "captain", "note", "captain", "captain", "ryan", "captain", "note", "hero", "captain"]),
        ("pot6.a", &["captain", "note"]), ("pot6.b", &["note", "note"]), ("pot6.c", &["lika", "note"]), ("badge6.a", &["note"]),
        ("badge6.b", &["note"]), ("badge6.c", &["note"]), ("badge6.end", &["note", "captain"]), ("streets6", &["note", "hero"]),
        ("test61", &["granny"]), ("test62", &["youth"]), ("test63", &["scholar", "baru", "youth", "baru", "note"]),
        ("echo6", &["note", "lika", "note", "lika", "scholar", "lika", "note", "lika", "note", "dragon", "note", "lika", "hero", "note", "scholar", "ryan", "fio", "hero"]),
        ("guards6", &["note", "noble", "ryan", "noble", "hero", "noble", "lika", "note", "guard", "baru", "guard"]), ("after6", &["noble"]),
        ("after6.a", &["guard"]), ("after6.b", &["guard"]), ("after6.c", &["guard"]),
        ("candles6", &["note", "note", "pope", "ryan", "pope", "pope", "note", "ryan", "ryan", "note", "pope", "hero", "note"]),
        ("heart6.a", &["pope", "note"]), ("heart6.b", &["note", "note"]), ("heart6.c", &["pope", "note"]),
        ("open6", &["note", "pope", "noble", "granny", "note", "noble", "note"]),
        ("coin6", &["note", "hero", "fio", "note", "fio", "hero", "fio", "fio", "fio", "fio", "fio", "note", "fio", "fio", "fio", "hero", "fio", "fio", "note", "fio", "fio", "hero", "fio", "note", "note", "pope", "fio", "pope", "hero", "note"]),
        ("chat6.a", &["pope", "pope"]), ("chat6.b", &["ryan", "ryan"]), ("chat6.c", &["fio", "fio"]),
        ("speak6", &["note", "lika", "note", "captain", "hero", "note", "note", "note", "captain", "soldier", "captain", "note", "note", "baru", "note", "note"]),
        ("throne6", &["note", "note", "note", "frost", "ryan", "hero", "frost", "frost", "fio"]), ("frost6.a", &["ryan", "note"]),
        ("frost6.b", &["fio", "note"]), ("frost6.c", &["baru", "note"]), ("chair6", &["note", "ryan", "baru", "note", "note", "hero"]),
        ("gate6", &["note", "note", "umbrella", "umbrella", "note", "ryan", "umbrella", "note", "note", "ryan", "umbrella", "note", "ryan", "umbrella", "note", "note", "ryan", "note", "note", "umbrella", "ryan", "ryan", "note", "hero", "umbrella", "hero", "note", "note", "note", "umbrella", "hero"]),
        ("gate6.human", &["umbrella"]), ("gate6.beast", &["umbrella"]), ("gate6.middle", &["umbrella"]),
        ("gate6.end", &["lika", "note", "note", "note"]), ("wake6", &["note", "king", "ryan", "king", "hero", "note"]),
        ("meet6", &["note", "note", "note", "king", "grum", "king", "grum", "grum", "note", "king", "grum", "note", "fio", "note", "grum", "grum", "note", "grum", "grum", "note", "fio", "fio"]),
        ("road6.a", &["king", "note"]), ("road6.b", &["grum", "note"]), ("road6.c", &["king", "note"]), ("gift6.a", &["granny", "note"]),
        ("gift6.b", &["scholar", "note"]), ("gift6.c", &["fio", "note"]),
        ("tail6", &["note", "note", "note", "noble", "lika", "noble", "note", "umbrella", "hero", "umbrella", "note", "umbrella", "umbrella", "hero", "umbrella", "hero", "note", "umbrella", "hero", "umbrella", "note", "lika", "note"]),
        ("sleep6", &["note", "note", "dragon", "note", "note", "ryan", "hero", "hero", "note", "grum", "king"]), ("chapter6", &["flag"]),
    ],
    lessons: &[],
    errand: &["salt", "mushroom", "honey"],
    people: &[],
};
