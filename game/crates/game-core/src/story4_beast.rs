//! Chapter 4 of the monster story as data: the same door, found by the echo of a
//! lid, and a letter that was never delivered.
use super::{near, Chapter, Fight, Goal::*, Step::*, DOOR, NOTICES};
use crate::world::DEN_POT;

#[rustfmt::skip]
pub(super) const BEAST4: Chapter = Chapter {
    prefix: "m4",
    steps: &[
        ("melt", Say), ("lunch4", Pick), ("supply4", Goal(Errand)), ("cook4", near(DEN_POT)), ("packed4", Say),
        ("walk4", near(DOOR)), ("gate4", Say), ("lead", Pick),
        ("read1", near(NOTICES[0])), ("sign1", Say), ("read2", near(NOTICES[1])), ("sign2", Say), ("read3", near(NOTICES[2])), ("sign3", Say),
        ("shades", Fight(Fight::Shades)), ("hall4", Say), ("chair", Pick), ("knock4", Say), ("room4", Say), ("talk4", Ask), ("truth4", Say),
        ("deep4", Say), ("shadow", Pick), ("shadow_fight", Fight(Fight::Shadow)), ("mend4", Say), ("close4", Say), ("guard", Pick),
        ("plate4", Say), ("plate", Pick), ("umbrella4", Say), ("chapter4", Say),
    ],
    questions: &[
        ("lunch4", 3), ("lead", 3), ("chair", 3), ("talk4", 4), ("shadow", 3), ("guard", 3), ("plate", 3),
    ],
    scenes: &[
        ("melt", &["note", "buddy", "bat", "buddy"]), ("melt.feast.a", &["note"]), ("melt.feast.b", &["note"]), ("melt.feast.c", &["note"]),
        ("melt.mid", &["buddy", "hero", "buddy", "note"]), ("melt.whither.a", &["note"]), ("melt.whither.b", &["note"]),
        ("melt.whither.c", &["note"]),
        ("melt.end", &["cloak", "buddy", "cloak", "note", "cloak", "buddy", "ichi", "ichi", "buddy", "buddy", "note", "ichi", "ichi", "shaman", "hero", "buddy"]),
        ("lunch4.a", &["gob", "note"]), ("lunch4.b", &["buddy", "note"]), ("lunch4.c", &["sisi", "note"]), ("packed4.a", &["note"]),
        ("packed4.b", &["note"]), ("packed4.c", &["note"]),
        ("gate4", &["note", "captain", "envoy", "captain", "envoy", "note", "hero", "captain", "buddy", "note", "note", "buddy", "note", "hero", "buddy", "hero", "note", "buddy", "note"]),
        ("lead.a", &["captain", "buddy", "note"]), ("lead.b", &["bat", "note"]), ("lead.c", &["sisi", "note"]),
        ("sign1", &["note", "captain", "hero", "buddy"]), ("sign2", &["buddy"]), ("sign3", &["buddy", "captain", "buddy", "note"]),
        ("hall4", &["note", "note", "buddy", "ichi", "note", "note", "buddy", "sisi", "note", "shaman", "shaman", "captain", "shaman", "note", "hero", "note", "note", "buddy"]),
        ("chair.a", &["captain", "buddy", "note"]), ("chair.b", &["shaman", "note"]), ("chair.c", &["buddy", "note"]),
        ("knock4", &["note", "hero", "envoy", "note"]),
        ("room4", &["note", "note", "note", "buddy", "note", "buddy", "hero", "note", "note", "envoy", "hero", "note", "envoy", "envoy", "envoy", "envoy", "note"]),
        ("talk4.a", &["envoy", "envoy", "envoy"]), ("talk4.b", &["envoy", "buddy", "envoy"]), ("talk4.c", &["envoy", "hero"]),
        ("truth4", &["note", "hero", "hero", "envoy", "note", "envoy", "buddy", "envoy", "buddy", "hero", "envoy", "hero"]),
        ("deep4", &["note", "note", "note", "buddy", "hero", "note", "shadow", "buddy", "buddy", "note", "shadow"]), ("deep4.slime", &["hero"]),
        ("deep4.goblin", &["hero"]), ("deep4.skeleton", &["hero"]), ("deep4.dragon", &["hero"]), ("deep4.end", &["note"]),
        ("shadow.a", &["captain", "note"]), ("shadow.b", &["buddy", "note"]), ("shadow.c", &["note", "note"]),
        ("mend4", &["note", "shadow", "hero", "note", "hero", "shadow", "hero", "hero", "note", "buddy", "hero", "note", "buddy", "buddy", "note", "hero", "hero", "buddy", "hero", "buddy"]),
        ("close4", &["shaman", "note", "note", "buddy", "captain", "hero", "buddy", "envoy", "buddy", "note", "captain", "hero", "note"]),
        ("guard.a", &["captain", "note"]), ("guard.b", &["gob", "note"]), ("guard.c", &["buddy", "note"]),
        ("plate4", &["note", "shaman", "hero", "shaman", "note", "buddy", "hero"]), ("plate.a", &["gob", "note"]), ("plate.b", &["buddy", "note"]),
        ("plate.c", &["sisi", "note"]),
        ("umbrella4", &["note", "note", "note", "umbrella", "hero", "note", "hero", "umbrella", "hero", "umbrella", "umbrella", "hero", "hero", "note", "umbrella", "umbrella", "umbrella"]),
        ("umbrella4.human", &["umbrella"]), ("umbrella4.beast", &["umbrella"]), ("umbrella4.middle", &["umbrella"]),
        ("umbrella4.end", &["hero", "umbrella", "hero", "note", "hero", "note", "note", "buddy", "hero", "buddy", "hero", "buddy"]),
        ("chapter4", &["flag"]),
    ],
    lessons: &[],
    errand: &["big_leaf", "salt", "twine"],
    people: &["captain", "ichi"],
};
