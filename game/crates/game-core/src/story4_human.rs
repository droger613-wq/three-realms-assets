//! Chapter 4 of the human story as data: a door that has to be pulled, the room
//! behind it, and the shadow of the one who never got home.
use super::human3::SHED;
use super::{near, Chapter, Fight, Goal::*, Step::*, DOOR, NOTICES};

#[rustfmt::skip]
pub(super) const HUMAN4: Chapter = Chapter {
    prefix: "ch4",
    steps: &[
        ("melt", Say), ("lunch4", Pick), ("supply4", Goal(Errand)), ("cook4", near(SHED)), ("packed4", Say),
        ("walk4", near(DOOR)), ("gate4", Say), ("lead", Pick),
        ("read1", near(NOTICES[0])), ("sign1", Say), ("read2", near(NOTICES[1])), ("sign2", Say), ("read3", near(NOTICES[2])), ("sign3", Say),
        ("shades", Fight(Fight::Shades)), ("hall4", Say), ("mural", Pick), ("knock4", Say), ("room4", Say), ("talk4", Ask), ("truth4", Say),
        ("deep4", Say), ("shadow", Pick), ("shadow_fight", Fight(Fight::Shadow)), ("mend4", Say), ("close4", Say), ("guard", Pick),
        ("plate4", Say), ("plate", Pick), ("supper4", Say), ("umbrella4", Say), ("chapter4", Say),
    ],
    questions: &[
        ("lunch4", 3), ("lead", 3), ("mural", 3), ("talk4", 4), ("shadow", 3), ("guard", 3), ("plate", 3),
    ],
    scenes: &[
        ("melt", &["note", "lika", "note"]), ("melt.feast.a", &["note"]), ("melt.feast.b", &["note"]), ("melt.feast.c", &["note"]),
        ("melt.mid", &["note", "stonefolk", "villager", "lika", "note"]), ("melt.whither.a", &["note"]), ("melt.whither.b", &["note"]),
        ("melt.whither.c", &["note"]),
        ("melt.end", &["cloak", "fio", "cloak", "note", "cloak", "villager", "ichi", "ichi", "note", "fio", "fio", "lika", "note", "ichi", "ichi", "chief", "hero", "villager"]),
        ("lunch4.a", &["villager", "note"]), ("lunch4.b", &["baru", "note"]), ("lunch4.c", &["lika", "note"]), ("packed4.a", &["note"]),
        ("packed4.b", &["note"]), ("packed4.c", &["note"]),
        ("gate4", &["note", "captain", "envoy", "ryan", "hero", "note", "note", "note", "villager", "lika", "note", "hero", "lika", "hero", "note", "captain", "hero", "note", "envoy", "captain", "note"]),
        ("lead.a", &["captain", "note"]), ("lead.b", &["envoy", "note"]), ("lead.c", &["captain", "envoy", "note"]), ("sign1", &["note", "hero"]),
        ("sign2", &["hero"]), ("sign3", &["hero", "lika", "hero", "note", "note"]),
        ("hall4", &["note", "lika", "ichi", "note", "note", "captain", "envoy", "note", "baru", "baru", "note", "fio", "captain", "envoy", "chief", "note", "baru", "baru"]),
        ("mural.a", &["captain", "note"]), ("mural.b", &["envoy", "note"]), ("mural.c", &["villager", "note"]),
        ("knock4", &["note", "hero", "lika", "hero", "note"]),
        ("room4", &["note", "lika", "lika", "note", "note", "hero", "hero", "fio", "hero", "note", "ichi", "ichi", "note", "ryan", "note", "hero", "ryan", "ryan"]),
        ("talk4.a", &["ryan", "ryan"]), ("talk4.b", &["ryan", "ryan"]), ("talk4.c", &["ryan", "lika", "ryan"]),
        ("truth4", &["note", "ryan", "ryan", "ryan", "hero", "ryan", "note", "baru", "fio", "ryan", "note", "hero", "hero", "hero", "note", "lika", "ryan", "lika"]),
        ("deep4", &["note", "note", "note", "hero", "note", "ryan", "lika", "note", "shadow", "shadow", "note", "lika", "lika", "lika"]),
        ("shadow.a", &["ryan", "note"]), ("shadow.b", &["lika", "note"]), ("shadow.c", &["note", "note"]),
        ("mend4", &["note", "shadow", "hero", "note", "hero", "hero", "shadow", "hero", "note", "note", "ryan", "hero", "note", "ryan", "hero", "hero", "ryan", "lika"]),
        ("close4", &["ichi", "note", "note", "baru", "captain", "envoy", "villager", "hero", "note", "note", "captain", "hero", "captain", "hero"]),
        ("guard.a", &["captain", "note"]), ("guard.b", &["envoy", "note"]), ("guard.c", &["captain", "envoy", "note"]),
        ("plate4", &["note", "baru", "hero", "baru", "note", "note"]), ("plate.a", &["baru", "note"]), ("plate.b", &["lika", "note"]),
        ("plate.c", &["fio", "note"]), ("supper4", &["note", "ryan", "lika", "ryan", "hero", "ryan"]),
        ("umbrella4", &["note", "note", "note", "umbrella", "hero", "note", "umbrella", "hero", "umbrella", "hero", "umbrella", "hero", "umbrella", "umbrella"]),
        ("umbrella4.human", &["umbrella"]), ("umbrella4.beast", &["umbrella"]), ("umbrella4.middle", &["umbrella"]),
        ("umbrella4.end", &["hero", "umbrella", "note", "hero", "note", "note", "lika", "hero", "lika", "note", "hero"]), ("chapter4", &["flag"]),
    ],
    lessons: &[],
    errand: &["big_leaf", "salt", "twine"],
    people: &["captain", "ichi"],
};
