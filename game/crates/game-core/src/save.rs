//! Versioned save data that outlives new versions of the game.
//!
//! What the player did is kept; what the game defines (where buildings stand,
//! recipes, the list of quests) always comes from the running version. Fields
//! a save lacks get their value from a new game, and a part that no longer
//! fits is replaced on its own instead of losing the whole game.
//!
//! `tests/saves` holds saves written by every released version; the tests
//! load them all. Add one whenever a release changes what is saved.
use crate::{
    gather::GatherField, quest::Quest, rng::Rng, skill::Skill, state::GameState, world::Village,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const SAVE_VERSION: u32 = 3;
/// Time away counts for the settlement up to this many seconds.
const AWAY_LIMIT: u64 = 8 * 3600;

/// Why a save cannot be used. It must not be overwritten without a copy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Problem {
    /// Written by a newer version than the one running.
    Newer,
    Unreadable,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SaveData {
    pub version: u32,
    pub player_name: String,
    pub level: u8,
    pub skills: Vec<Skill>,
    pub quests: Vec<Quest>,
    pub rng: Rng,
    pub locale: String,
    /// Unix seconds; 0 in saves that predate it.
    #[serde(default)]
    pub saved_at: u64,
    #[serde(default)]
    pub state: Option<GameState>,
    /// Some parts did not fit and had to be filled in.
    #[serde(skip)]
    pub mended: bool,
}
impl SaveData {
    pub fn new(player_name: &str, seed: u64) -> Self {
        Self {
            version: SAVE_VERSION,
            player_name: player_name.into(),
            level: 1,
            skills: vec![],
            quests: vec![],
            rng: Rng::new(seed),
            locale: "zh-TW".into(),
            saved_at: 0,
            state: Some(GameState::new_game(seed)),
            mended: false,
        }
    }
    /// The game to continue. The settlement kept working while away.
    pub fn resume(self, now: u64) -> Option<GameState> {
        let mut g = self.state?;
        g.refresh();
        g.resume_story();
        if self.saved_at > 0 {
            let away = now.saturating_sub(self.saved_at).min(AWAY_LIMIT);
            g.tick_town(away as f32);
        }
        Some(g)
    }
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).expect("save serialize")
    }
    pub fn from_json(s: &str) -> Result<Self, Problem> {
        let old: Value = serde_json::from_str(s).map_err(|_| Problem::Unreadable)?;
        let version = old["version"].as_u64().ok_or(Problem::Unreadable)?;
        if version > SAVE_VERSION as u64 {
            return Err(Problem::Newer);
        }
        let mut data = match SaveData::deserialize(&old) {
            Ok(data) => data,
            Err(_) => mend(&old).ok_or(Problem::Unreadable)?,
        };
        if let Some(g) = &mut data.state {
            g.shop.add_missing_goods();
            // From before the weapon shop: the art's weapon was always in hand.
            if version < 3 {
                g.receive_specialty();
            }
        }
        data.version = SAVE_VERSION;
        Ok(data)
    }
}

/// Puts everything that still fits into a new game.
fn mend(old: &Value) -> Option<SaveData> {
    old["state"].as_object()?;
    let mut whole = serde_json::to_value(SaveData::new("", 7)).ok()?;
    adopt(&mut whole, "", old);
    let mut data = SaveData::deserialize(&whole).ok()?;
    data.mended = true;
    Some(data)
}
/// Takes over `old` at `path`, or as many of its parts as can be read.
fn adopt(whole: &mut Value, path: &str, old: &Value) {
    let fits = |whole: &Value| SaveData::deserialize(whole).is_ok();
    let Some(slot) = whole.pointer_mut(path) else {
        return;
    };
    let before = slot.clone();
    *slot = filled(old, &before);
    if fits(whole) {
        return;
    }
    let slot = whole.pointer_mut(path).expect("just written");
    match (old, &before) {
        (Value::Object(parts), Value::Object(_)) => {
            *slot = before.clone();
            for (key, part) in parts {
                let key = key.replace('~', "~0").replace('/', "~1");
                adopt(whole, &format!("{path}/{key}"), part);
            }
        }
        (Value::Array(items), Value::Array(_)) => {
            *slot = Value::Array(vec![]);
            for item in items {
                // An empty place keeps the others where they were.
                for candidate in [item, &Value::Null] {
                    let list = whole.pointer_mut(path).and_then(Value::as_array_mut);
                    list.expect("a list").push(candidate.clone());
                    if fits(whole) {
                        break;
                    }
                    let list = whole.pointer_mut(path).and_then(Value::as_array_mut);
                    list.expect("a list").pop();
                }
            }
        }
        _ => *slot = before,
    }
}
/// `old` with the fields it lacks taken from `base`.
fn filled(old: &Value, base: &Value) -> Value {
    let (Value::Object(old), Value::Object(base)) = (old, base) else {
        return old.clone();
    };
    let mut out = base.clone();
    for (key, part) in old {
        let part = base.get(key).map_or(part.clone(), |b| filled(part, b));
        out.insert(key.clone(), part);
    }
    Value::Object(out)
}

impl GameState {
    /// What the game defines comes from this version, not from the save.
    fn refresh(&mut self) {
        let new = GameState::new_game(7);
        let (player_x, player_z) = (self.village.player_x, self.village.player_z);
        self.village = Village {
            player_x,
            player_z,
            ..new.village
        };
        self.gather = GatherField::starter();
        self.evolution.recipes = new.evolution.recipes;
        self.quests = new
            .quests
            .into_iter()
            .map(|q| match self.quests.iter().find(|old| old.id == q.id) {
                Some(old) => Quest {
                    state: old.state,
                    ..q
                },
                None => q,
            })
            .collect();
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn roundtrip() {
        let s = SaveData::new("Droger", 99);
        let back = SaveData::from_json(&s.to_json()).unwrap();
        assert_eq!(back.version, SAVE_VERSION);
        assert_eq!(back.player_name, "Droger");
    }
    #[test]
    fn settlement_works_while_away() {
        use crate::town::{Building, Kind};
        let mut s = SaveData::new("x", 1);
        s.saved_at = 1000;
        s.state.as_mut().unwrap().town.plots[1] = Some(Building::new(Kind::Farm));
        let stock = |now| {
            let g = s.clone().resume(now).unwrap();
            g.town.plots[1].as_ref().unwrap().stock
        };
        assert_eq!((stock(1000), stock(1030), stock(500)), (0, 2, 0));
        assert_eq!(stock(9_999_999), 10);
    }

    /// Saves written by the released versions, by file name.
    fn released() -> Vec<(String, String)> {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/saves");
        let read = |f: std::io::Result<std::fs::DirEntry>| {
            let path = f.unwrap().path();
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            (name, std::fs::read_to_string(path).unwrap())
        };
        std::fs::read_dir(dir).unwrap().map(read).collect()
    }
    #[test]
    fn saves_of_every_released_version_load_whole() {
        let all = released();
        assert!(all.len() >= 17);
        for (file, text) in all {
            let data = SaveData::from_json(&text).unwrap();
            assert!(!data.mended, "{file}: give new fields #[serde(default)]");
            let g = data.resume(0).unwrap();
            assert_eq!(g.player_name, "舊玩家", "{file}");
            assert!(g.inventory.gold >= 777, "{file}");
            assert!(g.inventory.count("wood") >= 12, "{file}");
            assert_eq!((g.level(), g.max_floor), (6, 3), "{file}");
            assert_eq!(g.town.plots[1].as_ref().unwrap().level, 2, "{file}");
            let known = crate::skill_catalog::SKILL_CATALOG;
            for s in &g.skills {
                assert!(known.iter().any(|k| k.id == s.id), "{file}: {}", s.id);
            }
        }
    }
    /// The same save as an older or damaged version could have left it.
    fn changed(change: impl Fn(&mut Value)) -> GameState {
        let mut s = SaveData::new("x", 1);
        let g = s.state.as_mut().unwrap();
        g.inventory.gold = 555;
        g.town.plots[1] = Some(crate::town::Building::new(crate::town::Kind::Farm));
        g.town.plots[2] = g.town.plots[1].clone();
        let mut v = serde_json::to_value(&s).unwrap();
        change(&mut v["state"]);
        let back = SaveData::from_json(&v.to_string()).unwrap();
        assert!(back.mended);
        back.resume(0).unwrap()
    }
    #[test]
    fn missing_and_broken_parts_do_not_cost_the_game() {
        let g = changed(|v| {
            v["town"].as_object_mut().unwrap().remove("fame");
            v.as_object_mut().unwrap().remove("skills");
            v["progression"]["level"] = 4.into();
            v["progression"].as_object_mut().unwrap().remove("exp");
        });
        assert_eq!((g.inventory.gold, g.level()), (555, 4));
        assert!(g.town.plots[1].is_some() && !g.skills.is_empty());

        // A kind of building that is gone leaves its plot empty.
        let g = changed(|v| {
            v["town"]["plots"][1]["kind"] = "Castle".into();
            v["dungeon"] = "old".into();
        });
        assert_eq!(g.inventory.gold, 555);
        assert!(g.town.plots[1].is_none() && g.town.plots[2].is_some());
    }
    #[test]
    fn definitions_come_from_the_running_version() {
        let mut s = SaveData::new("x", 1);
        let g = s.state.as_mut().unwrap();
        g.village.places.truncate(2);
        g.village.player_x = 3.0;
        g.evolution.recipes.clear();
        g.quests.remove(0);
        g.quests[0].accept();
        let g = s.resume(0).unwrap();
        let new = GameState::new_game(1);
        assert_eq!(g.village.places.len(), new.village.places.len());
        assert_eq!(g.village.player_x, 3.0);
        assert_eq!(g.evolution.recipes.len(), new.evolution.recipes.len());
        assert_eq!(g.quests.len(), new.quests.len());
        assert_eq!(g.quests[1].state, crate::quest::QuestState::Accepted);
    }
    #[test]
    fn unusable_saves_say_why() {
        let newer = SaveData::new("x", 1).to_json().replace(
            &format!("\"version\":{SAVE_VERSION}"),
            &format!("\"version\":{}", SAVE_VERSION + 1),
        );
        let why = |s: &str| SaveData::from_json(s).unwrap_err();
        assert_eq!(why(&newer), Problem::Newer);
        assert_eq!(why("{"), Problem::Unreadable);
        assert_eq!(why("{\"version\":3}"), Problem::Unreadable);
    }
}
