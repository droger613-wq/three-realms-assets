//! Chapter 5 of the human story as data: the queue at the gate of the capital,
//! a tournament for one sentence, a suit of armour with nobody in it, and the
//! other half of a city.
use super::human3::SHED;
use super::{near, Chapter, Fight, Goal::*, Step::*, DOOR, NOTICES};

#[rustfmt::skip]
pub(super) const HUMAN5: Chapter = Chapter {
    prefix: "ch5",
    steps: &[
        ("leave5", Say), ("bag5", Pick), ("supply5", Goal(Errand)), ("gear5", near(SHED)), ("packed5", Say), ("set5", near(DOOR)), ("queue5", Say),
        ("gates5", Pick), ("badge5", Say), ("study5", Say), ("desk51", near(NOTICES[0])), ("test51", Say), ("desk52", near(NOTICES[1])),
        ("test52", Say), ("desk53", near(NOTICES[2])), ("test53", Say), ("maps5", Say), ("notice5", Say), ("tourney5", Fight(Fight::Tourney)),
        ("champion5", Say), ("word5", Pick), ("supper5", Say), ("chat5", Ask), ("speak5", Say), ("night5", Say), ("armor5", Pick),
        ("armor_fight5", Fight(Fight::Armor)), ("rest5", Say), ("gate5", Say), ("bridge5", Pick), ("morning5", Say), ("gift5", Pick),
        ("sleep5", Say), ("chapter5", Say),
    ],
    questions: &[
        ("bag5", 3), ("gates5", 3), ("word5", 3), ("chat5", 4), ("armor5", 3), ("bridge5", 3), ("gift5", 3),
    ],
    scenes: &[
        ("leave5", &["note", "lika", "ryan", "ryan", "lika", "fio", "fio", "hero", "fio", "note", "baru", "ryan", "baru", "note", "chief", "villager", "note", "ichi"]),
        ("bag5.a", &["baru", "note"]), ("bag5.b", &["lika", "note"]), ("bag5.c", &["fio", "note"]), ("packed5", &["note", "baru", "lika"]),
        ("queue5", &["note", "hero", "ryan", "ryan", "note", "lika", "note", "note", "lika", "ryan", "lika", "ryan", "note", "fio", "fio", "note", "taxman", "taxman", "hero", "taxman"]),
        ("gates5.a", &["taxman", "note"]), ("gates5.b", &["lika", "note"]), ("gates5.c", &["taxman", "note"]), ("badge5.a", &["note"]),
        ("badge5.b", &["note"]), ("badge5.c", &["note"]), ("study5.a", &["note"]), ("study5.b", &["note"]), ("study5.c", &["note"]),
        ("study5.end", &["scholar", "hero", "scholar"]), ("test51", &["scholar"]), ("test52", &["scholar"]),
        ("test53", &["scholar", "note", "note", "scholar", "note", "scholar"]),
        ("maps5", &["note", "youth", "youth", "baru", "note", "note", "fio", "note", "lika", "scholar", "scholar", "note", "hero", "ryan"]),
        ("notice5", &["note", "lika", "ryan", "hero", "ryan", "note", "baru"]),
        ("champion5", &["gladiator", "baru", "note", "note", "king", "king"]), ("word5.a", &["king", "note"]), ("word5.b", &["king", "note"]),
        ("word5.c", &["note", "king", "note"]), ("supper5", &["note", "king", "note", "king", "lika", "note", "king"]),
        ("chat5.a", &["king", "king"]), ("chat5.b", &["king", "king"]), ("chat5.c", &["king", "king"]),
        ("speak5", &["note", "ryan", "king", "note", "ryan", "ryan", "ryan", "note", "ryan", "ryan", "note", "pope", "pope", "pope", "ryan", "note", "king", "king", "ryan", "king"]),
        ("night5", &["note", "ryan", "hero", "ryan", "note", "note", "pope", "ryan", "note", "note", "ryan", "lika", "hero", "armor", "armor", "note"]),
        ("armor5.a", &["ryan", "note"]), ("armor5.b", &["lika", "note"]), ("armor5.c", &["note", "note"]),
        ("rest5", &["note", "armor", "note", "ryan", "ryan", "ryan", "note", "armor", "ryan", "note", "note", "pope", "ryan", "ryan"]),
        ("gate5", &["note", "fio", "hero", "note", "note", "umbrella", "hero", "umbrella", "note", "umbrella", "umbrella", "note", "ryan", "umbrella", "umbrella", "ryan", "ryan", "note", "ryan", "ryan", "note", "umbrella"]),
        ("gate5.human", &["umbrella"]), ("gate5.beast", &["umbrella"]), ("gate5.middle", &["umbrella"]),
        ("gate5.end", &["hero", "umbrella", "hero", "note", "lika", "note", "note", "baru", "ryan"]), ("bridge5.a", &["king", "note"]),
        ("bridge5.b", &["fio", "note"]), ("bridge5.c", &["lika", "note"]), ("morning5", &["note", "note"]), ("gift5.a", &["villager", "note"]),
        ("gift5.b", &["ryan", "note"]), ("gift5.c", &["fio", "note"]),
        ("sleep5", &["note", "king", "hero", "king", "note", "ryan", "hero", "note", "note", "noble", "noble", "note", "lika", "hero", "hero", "note", "note", "ryan"]),
        ("chapter5", &["flag"]),
    ],
    lessons: &[],
    errand: &["straw", "red_bean", "rush"],
    people: &[],
};
