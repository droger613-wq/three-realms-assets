//! Versioned save data. Bump SAVE_VERSION and migrate on load.
use crate::{quest::Quest, rng::Rng, skill::Skill, state::GameState};
use serde::{Deserialize, Serialize};

pub const SAVE_VERSION: u32 = 2;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SaveData {
    pub version: u32,
    pub player_name: String,
    pub level: u8,
    pub skills: Vec<Skill>,
    pub quests: Vec<Quest>,
    pub rng: Rng,
    pub locale: String,
    #[serde(default)]
    pub state: Option<GameState>,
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
            state: Some(GameState::new_game(seed)),
        }
    }
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).expect("save serialize")
    }
    pub fn from_json(s: &str) -> Result<Self, String> {
        let data: SaveData = serde_json::from_str(s).map_err(|e| e.to_string())?;
        if data.version > SAVE_VERSION {
            return Err("save from newer version".into());
        }
        Ok(data)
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
}
