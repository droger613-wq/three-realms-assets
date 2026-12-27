//! Chapter 1 of the god's story as data. It shares the night of the attack
//! with the other two and stands between them, on the hill with the shrine.
use super::{Chapter, Fight, Goal::*, Step, Step::*};
use crate::world::{Npc, SPRING};

/// The first lantern the new god can light.
const LANTERN: (f32, f32) = (-0.4, -5.4);

const fn near(at: (f32, f32)) -> Step {
    Goal(Near(at.0, at.1))
}

#[rustfmt::skip]
pub(super) const SHRINE: Chapter = Chapter {
    prefix: "g1",
    steps: &[
        ("past", Say), ("temple", Say), ("door", Door),
        ("wake", Say), ("lantern", near(LANTERN)), ("lit", Say),
        ("rain", Say), ("agent", Form), ("sure", Pick), ("bond", Say),
        ("growl", Say), ("stray", Pick), ("stray_fight", Fight(Fight::Wolf)), ("stray_after", Say),
        ("spring", Say), ("gather", Goal(Errand)), ("source", near(SPRING)),
        ("pipe", Say), ("stream", Pick), ("nine", Say),
        ("wishes", Say), ("wish", Pick), ("later", Say),
        ("sleep", Goal(Visit("rest"))),
        ("alarm", Say), ("night", Pick), ("night_fight", Fight(Fight::Night)),
        ("crystal", Say), ("field", Say),
        ("base", Goal(Town)),
        ("plan", Say), ("build", Pick), ("side", Say), ("lamps", Pick), ("thirty", Say),
        ("goddess", Say), ("name", Name), ("named", Say),
        ("flag", Pick), ("whisper", Say), ("quiet", Say), ("finish", Say),
    ],
    questions: &[
        ("agent", 3), ("sure", 2), ("stray", 3), ("stream", 3), ("wish", 3),
        ("night", 3), ("build", 2), ("lamps", 3), ("flag", 3),
    ],
    scenes: &[
        ("wake", &["note", "system", "system", "hero", "sephia", "system", "note", "koyuki", "hero", "koyuki", "hero"]),
        ("lit", &["note", "koyuki", "koyuki", "hero", "koyuki", "koyuki", "koyuki", "hero", "koyuki", "system", "koyuki"]),
        ("rain", &["note", "noah", "guru", "mira", "note", "koyuki", "koyuki", "hero", "koyuki", "note"]),
        ("agent.a", &["note", "note"]), ("agent.b", &["note", "note"]), ("agent.c", &["note", "note"]),
        ("sure.noah", &["noah", "hero", "noah"]), ("sure.guru", &["guru", "hero", "guru"]), ("sure.mira", &["mira", "hero", "mira"]),
        ("bond", &["system", "agent", "hero"]),
        ("growl", &["note", "koyuki"]),
        ("stray.a", &["koyuki", "note"]), ("stray.b", &["koyuki", "note"]), ("stray.c", &["note", "note"]),
        ("stray_after", &["note", "agent", "hero", "agent"]),
        ("spring", &["note", "koyuki", "hero", "koyuki", "koyuki", "note", "agent", "koyuki", "hero"]),
        ("pipe", &["agent", "hero", "note", "koyuki", "hero", "koyuki", "note"]),
        ("stream.a", &["villager", "note"]), ("stream.b", &["shaman", "note"]), ("stream.c", &["koyuki", "hero", "note"]),
        ("nine", &["system", "koyuki"]),
        ("wishes", &["note", "koyuki", "koyuki"]),
        ("wish.a", &["note", "villager", "note"]), ("wish.b", &["note", "gob", "note"]), ("wish.c", &["koyuki", "note"]),
        ("later", &["koyuki", "hero", "koyuki"]),
        ("alarm", &["note"]),
        ("alarm.a", &["villager"]), ("alarm.b", &["gob"]), ("alarm.c", &["koyuki"]),
        ("cries", &["note", "koyuki", "hero", "koyuki", "hero"]),
        ("night.a", &["lika", "note"]), ("night.b", &["shaman", "note"]), ("night.c", &["koyuki", "hero", "note"]),
        ("crystal", &["note", "agent", "hero", "koyuki", "koyuki"]),
        ("field", &["note", "chief", "shaman"]),
        ("plan", &["note", "koyuki", "agent"]),
        ("build.a", &["koyuki"]), ("build.b", &["koyuki"]),
        ("side.noah", &["noah"]), ("side.guru", &["guru"]), ("side.mira", &["mira"]),
        ("side", &["koyuki"]),
        ("lamps.a", &["chief", "note"]), ("lamps.b", &["shaman", "note"]), ("lamps.c", &["koyuki", "hero", "note"]),
        ("thirty", &["system", "hero", "koyuki"]),
        ("goddess", &["note", "sephia", "koyuki", "sephia", "sephia", "hero", "sephia", "hero", "sephia"]),
        ("goddess.noah", &["noah", "sephia"]), ("goddess.guru", &["guru", "sephia"]), ("goddess.mira", &["mira", "sephia"]),
        ("parting", &["sephia", "sephia", "note"]),
        ("named", &["koyuki"]),
        ("flag.a", &["koyuki"]), ("flag.b", &["note"]), ("flag.c", &["koyuki"]),
        ("whisper", &["note", "unknown", "hero", "unknown", "unknown", "scale"]),
        ("whisper.human", &["unknown"]), ("whisper.beast", &["unknown"]), ("whisper.middle", &["unknown"]),
        ("quiet", &["hero"]),
        ("finish", &["flag"]),
    ],
    // Small miracles; by the end of the chapter every element has its skill.
    lessons: &[
        ("stray_after", "keen_senses"),
        ("pipe", "water_storage"), ("pipe", "pottery"), ("pipe", "packing_knot"),
        ("later", "swift_walk"), ("crystal", "temperature_control"), ("quiet", "puppet_play"),
    ],
    errand: &["bamboo", "flat_stone", "water_grass"],
    people: &["koyuki", "noah", "guru", "mira", "shaman", "gob", "wolf"],
};
/// Where the three wait out the rain.
const CORNERS: [(&str, f32, f32); 3] = [
    ("noah", 0.2, -2.0),
    ("guru", -3.2, -5.6),
    ("mira", 0.3, -4.0),
];

impl super::Story {
    /// How many of the ten lanterns on the hill are alight.
    pub fn lanterns(&self) -> usize {
        let lit = ["lit", "stray_after", "pipe", "nine", "later", "field"];
        match lit.iter().filter(|s| self.reached(s)).count() {
            // The night puts out all but the first.
            _ if self.at("alarm", "crystal") => 1,
            // Everything was spent on one quiet moment.
            _ if self.during("mochi_fight", "small") && self.picked("glow", 2) => 0,
            _ if self.during("small", "hatch") => 3,
            n @ 0..=2 => n,
            n => n * 2 - 2,
        }
    }
    pub fn raining(&self) -> bool {
        self.at("wake", "spring") && !self.fighting
    }
    /// Those who stay at the shrine without being the agent.
    pub(super) fn lodgers(&self) -> impl Iterator<Item = &'static str> {
        let agent = self.picks.get("agent").copied().unwrap_or(0) as usize;
        (0..3).filter(move |i| *i != agent).map(|i| CORNERS[i].0)
    }
    pub(super) fn hill_people(&self) -> Vec<Npc> {
        let mut out = vec![];
        let mut add = |id: &str, x, z| out.push(Npc::new(id, x, z));
        add("koyuki", -4.6, -2.2);
        let agreed = self.picks.contains_key("sure");
        if self.reached("rain") && !agreed {
            CORNERS.iter().for_each(|(id, x, z)| add(id, *x, *z));
        } else if agreed {
            let places = [(4.6, -5.0), (-7.4, 1.2)];
            for (id, (x, z)) in self.lodgers().zip(places) {
                add(id, x, z);
            }
        }
        if self.reached("growl") {
            add("wolf", 2.6, -2.6);
        }
        // Whoever comes for the water.
        let first = self.picks.get("stream");
        if self.reached("nine") || self.step == "stream" {
            if first.is_some_and(|f| *f != 1) {
                add("villager", 5.4, 1.4);
            }
            if first.is_some_and(|f| *f != 0) {
                add("gob0", 0.4, 5.2);
            }
        }
        if self.at("field", "plan") {
            add("chief", 0.2, 0.4);
            add("shaman", -5.4, 0.2);
            add("beast", -1.0, -3.6);
        }
        out.extend(self.festival_people());
        out.extend(self.hill_winter());
        out
    }
    pub(super) fn yard_guests(&self) -> Vec<Npc> {
        let mut out = vec![];
        let mut add = |id: &str, x, z| out.push(Npc::new(id, x, z));
        if self.gathered_at_home() {
            add("koyuki", -1.3, 0.1);
            for (i, id) in self.lodgers().enumerate() {
                add(id, -2.6 - 1.2 * i as f32, 0.2);
            }
            if self.at("goddess", "named") {
                add("sephia", 1.7, 0.2);
            } else {
                add("chief", 1.3, 0.1);
                add("shaman", 2.6, 0.2);
            }
        }
        if self.town_open() {
            add("wolf", 9.6, 0.4);
            if !self.picked("night", 0) {
                add("beast", -9.4, 6.0);
            }
        }
        out
    }
    /// The scenes of a step; some lines depend on who lends the body.
    pub(super) fn hill_scenes(&self) -> Vec<String> {
        let step = self.step.as_str();
        let agent = self.agent().map_or("noah", |a| a.id());
        let stream = self.picks.get("stream").copied().unwrap_or(0) as usize;
        let all: &[String] = match step {
            "alarm" => &[
                step.into(),
                format!("alarm.{}", super::LETTERS[stream]),
                "cries".into(),
            ],
            "side" => &[format!("side.{agent}"), step.into()],
            "goddess" => &[step.into(), format!("goddess.{agent}"), "parting".into()],
            "whisper" => &[step.into(), format!("whisper.{}", self.leaning())],
            _ => &[step.into()],
        };
        all.to_vec()
    }
}
