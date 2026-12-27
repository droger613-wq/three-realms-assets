//! Chapter 5 of the god's story as data: the stall by the broken bridge, three
//! letters, a row left empty in a book, and a pair of hands for five minutes.
use super::god3::STEPS;
use super::{near, Chapter, Fight, Goal::*, Step::*, DOOR, NOTICES};

#[rustfmt::skip]
pub(super) const GOD5: Chapter = Chapter {
    prefix: "g5",
    steps: &[
        ("leave5", Say), ("bag5", Pick), ("supply5", Goal(Errand)), ("gear5", near(STEPS)), ("packed5", Say), ("set5", near(DOOR)), ("river5", Say),
        ("reunion5", Say), ("gates5", Pick), ("badge5", Say), ("city5", Say), ("desk51", near(NOTICES[0])), ("test51", Say),
        ("desk52", near(NOTICES[1])), ("test52", Say), ("desk53", near(NOTICES[2])), ("test53", Say), ("open5", Say),
        ("tourney5", Fight(Fight::Statues)), ("champion5", Say), ("word5", Pick), ("letter5", Say), ("chat5", Ask), ("speak5", Say), ("night5", Say),
        ("armor5", Pick), ("armor_fight5", Fight(Fight::Armor)), ("rest5", Say), ("gate5", Say), ("bridge5", Pick), ("gift5", Pick), ("sleep5", Say),
        ("chapter5", Say),
    ],
    questions: &[
        ("bag5", 3), ("gates5", 3), ("word5", 3), ("chat5", 4), ("armor5", 3), ("bridge5", 3), ("gift5", 3),
    ],
    scenes: &[
        ("leave5", &["note", "hero", "koyuki", "koyuki", "note", "hero", "koyuki", "koyuki", "hero", "koyuki", "hero", "koyuki", "note", "ichi", "koyuki", "ichi"]),
        ("leave5.noah", &["noah"]), ("leave5.guru", &["guru"]), ("leave5.mira", &["mira"]), ("bag5.a", &["agent", "note"]),
        ("bag5.b", &["koyuki", "note"]), ("bag5.c", &["koyuki", "hero", "note"]), ("packed5", &["note", "koyuki", "note", "koyuki"]),
        ("river5", &["koyuki", "note", "agent", "hero", "note", "note", "koyuki", "note"]),
        ("reunion5", &["dad", "note", "koyuki", "koyuki", "note", "mom", "koyuki", "mom", "koyuki", "koyuki", "koyuki", "note", "dad", "dad", "note", "dad", "mom", "note", "note", "koyuki", "koyuki", "note", "koyuki", "dad", "note", "mom", "koyuki", "mom"]),
        ("gates5.a", &["dad", "note"]), ("gates5.b", &["note", "note"]), ("gates5.c", &["agent", "note"]), ("badge5.a", &["note"]),
        ("badge5.b", &["note"]), ("badge5.c", &["note"]), ("city5", &["alicia", "alicia", "koyuki", "alicia", "hero", "koyuki"]),
        ("test51", &["granny"]), ("test52", &["knight"]), ("test52.noah", &["knight", "noah"]), ("test52.guru", &["knight", "guru"]),
        ("test52.mira", &["knight", "mira"]), ("test53", &["kid"]), ("open5.a", &["note"]), ("open5.b", &["note"]), ("open5.c", &["note"]),
        ("open5.end", &["alicia", "knight", "note", "statue", "alicia", "agent"]),
        ("champion5", &["note", "hero", "note", "koyuki", "note", "alicia", "agent", "alicia"]), ("word5.a", &["alicia", "note"]),
        ("word5.b", &["alicia", "note"]), ("word5.c", &["koyuki", "note"]),
        ("letter5", &["note", "sephia", "koyuki", "sephia", "note", "note", "sephia", "sephia", "note", "hero", "sephia", "sephia", "koyuki", "sephia", "koyuki", "note"]),
        ("chat5.a", &["sephia", "sephia"]), ("chat5.b", &["sephia", "sephia", "sephia"]), ("chat5.c", &["sephia", "sephia", "agent"]),
        ("speak5", &["note", "pope", "note", "pope", "pope", "note", "sephia", "sephia", "sephia", "sephia", "note", "pope", "pope"]),
        ("night5", &["note", "koyuki", "hero", "note", "note", "alicia", "sephia", "armor", "note", "armor", "note"]),
        ("armor5.a", &["agent", "note"]), ("armor5.b", &["alicia", "note"]), ("armor5.c", &["note", "note"]),
        ("rest5", &["note", "armor", "hero", "note", "hero", "koyuki", "note", "note", "armor", "hero", "note", "note", "koyuki", "note", "note", "hero", "note", "koyuki", "hero", "koyuki", "note", "koyuki", "hero", "koyuki", "note", "armor", "hero", "armor", "hero", "note", "note", "sephia", "sephia"]),
        ("gate5", &["note", "agent", "hero", "note", "note", "hero", "umbrella", "note", "umbrella", "sephia", "note", "sephia", "sephia", "umbrella", "note", "sephia", "sephia", "sephia", "note", "umbrella", "sephia", "umbrella", "umbrella", "note", "koyuki", "koyuki", "note", "umbrella", "umbrella", "note"]),
        ("gate5.human", &["umbrella"]), ("gate5.beast", &["umbrella"]), ("gate5.middle", &["umbrella"]),
        ("gate5.end", &["hero", "hero", "umbrella", "umbrella", "note", "koyuki", "note", "note", "note", "agent", "koyuki"]),
        ("bridge5.a", &["alicia", "note"]), ("bridge5.b", &["dad", "note"]), ("bridge5.c", &["dad", "note"]), ("gift5.a", &["mom", "note"]),
        ("gift5.b", &["dad", "note"]), ("gift5.c", &["agent", "note"]),
        ("sleep5", &["note", "koyuki", "dad", "koyuki", "mom", "note", "note", "alicia", "alicia", "note", "sephia", "sephia", "hero", "sephia", "hero", "hero", "note", "sephia", "koyuki", "sephia", "koyuki", "hero", "note", "koyuki", "hero", "koyuki"]),
        ("chapter5", &["flag"]),
    ],
    lessons: &[],
    errand: &["straw", "red_bean", "clay"],
    people: &[],
};
