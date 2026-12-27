//! Chapter 4 of the god's story as data: a lamp carried down the stairs, and a
//! grandmother who took soup to someone who forgot his umbrella.
use super::god3::STEPS;
use super::{near, Chapter, Fight, Goal::*, Step::*, DOOR, NOTICES};

#[rustfmt::skip]
pub(super) const GOD4: Chapter = Chapter {
    prefix: "g4",
    steps: &[
        ("melt", Say), ("lunch4", Pick), ("supply4", Goal(Errand)), ("cook4", near(STEPS)), ("packed4", Say),
        ("walk4", near(DOOR)), ("gate4", Say), ("lead", Pick),
        ("read1", near(NOTICES[0])), ("sign1", Say), ("read2", near(NOTICES[1])), ("sign2", Say), ("read3", near(NOTICES[2])), ("sign3", Say),
        ("shades", Fight(Fight::Shades)), ("hall4", Say), ("chair", Pick), ("knock4", Say), ("room4", Say), ("talk4", Ask), ("truth4", Say),
        ("deep4", Say), ("shadow", Pick), ("shadow_fight", Fight(Fight::Shadow)), ("mend4", Say), ("close4", Say), ("guard", Pick),
        ("plate4", Say), ("plate", Pick), ("home4", Say), ("umbrella4", Say), ("chapter4", Say),
    ],
    questions: &[
        ("lunch4", 3), ("lead", 3), ("chair", 3), ("talk4", 4), ("shadow", 3), ("guard", 3), ("plate", 3),
    ],
    scenes: &[
        ("melt", &["note", "koyuki", "note", "hero", "koyuki"]), ("melt.feast.a", &["note"]), ("melt.feast.b", &["note"]),
        ("melt.feast.c", &["note"]), ("melt.mid", &["note"]), ("melt.whither.a", &["note"]), ("melt.whither.b", &["note"]),
        ("melt.whither.c", &["note"]),
        ("melt.end", &["cloak", "note", "note", "note", "koyuki", "ichi", "ichi", "koyuki", "ichi", "koyuki", "note", "ichi", "ichi", "note", "hero", "hero", "koyuki"]),
        ("lunch4.a", &["noah", "note"]), ("lunch4.b", &["mira", "note"]), ("lunch4.c", &["guru", "note"]), ("packed4.a", &["note"]),
        ("packed4.b", &["note"]), ("packed4.c", &["note"]), ("gate4", &["note", "captain", "envoy", "alicia"]), ("gate4.shawl.a", &["note"]),
        ("gate4.shawl.b", &["note"]), ("gate4.shawl.c", &["note"]),
        ("gate4.end", &["agent", "captain", "note", "captain", "note", "note", "hero", "koyuki", "koyuki", "hero", "note", "koyuki", "captain", "note"]),
        ("lead.a", &["captain", "note"]), ("lead.b", &["envoy", "note"]), ("lead.c", &["note", "captain", "envoy", "note"]),
        ("sign1", &["note", "koyuki"]), ("sign2", &["koyuki"]), ("sign3", &["koyuki", "koyuki", "note"]),
        ("hall4", &["note", "agent", "hero", "note", "note", "note", "alicia", "envoy", "agent", "hero", "koyuki", "note", "note", "koyuki", "note", "koyuki", "koyuki"]),
        ("chair.a", &["captain", "note"]), ("chair.b", &["envoy", "note"]), ("chair.c", &["note", "koyuki", "note"]),
        ("knock4", &["note", "hero", "note"]),
        ("room4", &["note", "note", "note", "koyuki", "koyuki", "koyuki", "note", "hero", "koyuki", "hero", "note", "note", "sephia", "agent", "sephia"]),
        ("talk4.a", &["sephia", "sephia"]), ("talk4.b", &["sephia", "sephia", "sephia"]), ("talk4.c", &["sephia", "note", "sephia"]),
        ("truth4", &["note", "sephia", "sephia", "koyuki", "note", "koyuki", "koyuki", "note", "koyuki", "sephia", "sephia"]),
        ("deep4", &["note", "note", "note", "koyuki", "hero", "note", "shadow", "shadow", "agent", "hero", "note", "shadow", "note"]),
        ("shadow.a", &["agent", "note"]), ("shadow.b", &["sephia", "hero", "note"]), ("shadow.c", &["note", "note"]),
        ("mend4", &["note", "note", "hero", "shadow", "hero", "shadow", "shadow", "note", "hero", "shadow", "note", "koyuki", "hero", "koyuki", "note", "koyuki"]),
        ("close4", &["agent", "note", "koyuki", "koyuki", "note", "envoy", "hero", "koyuki", "note", "alicia", "hero", "agent", "note", "sephia", "hero", "sephia"]),
        ("guard.a", &["alicia", "note"]), ("guard.b", &["envoy", "note"]), ("guard.c", &["koyuki", "note", "note"]),
        ("plate4", &["note", "koyuki", "hero", "koyuki", "note", "sephia", "koyuki", "sephia"]), ("plate.a", &["agent", "note"]),
        ("plate.b", &["koyuki", "note"]), ("plate.c", &["koyuki", "note"]), ("home4", &["note", "koyuki"]),
        ("umbrella4", &["note", "note", "note", "umbrella", "hero", "note", "hero", "note", "umbrella", "hero", "umbrella", "hero", "umbrella", "umbrella", "note", "umbrella", "umbrella", "umbrella", "hero", "umbrella", "hero"]),
        ("umbrella4.human", &["umbrella"]), ("umbrella4.beast", &["umbrella"]), ("umbrella4.middle", &["umbrella"]),
        ("umbrella4.end", &["hero", "hero", "note", "hero", "note", "note", "koyuki", "hero", "koyuki", "note", "koyuki", "hero", "koyuki", "ichi", "note", "koyuki"]),
        ("chapter4", &["flag"]),
    ],
    lessons: &[],
    errand: &["big_leaf", "red_bean", "honey"],
    people: &["captain", "ichi"],
};
