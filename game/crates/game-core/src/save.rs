//! Versioned save data. Bump SAVE_VERSION and migrate on load.
use crate::{quest::Quest, rng::Rng, skill::Skill, state::GameState};
use serde::{Deserialize, Serialize};

pub const SAVE_VERSION: u32 = 3;
/// Time away counts for the settlement up to this many seconds.
const AWAY_LIMIT: u64 = 8 * 3600;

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
        }
    }
    /// The game to continue. The settlement kept working while away.
    pub fn resume(self, now: u64) -> Option<GameState> {
        let mut g = self.state?;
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
    pub fn from_json(s: &str) -> Result<Self, String> {
        let mut data: SaveData = serde_json::from_str(s).map_err(|e| e.to_string())?;
        let older = data.version < 3;
        if data.version > SAVE_VERSION {
            return Err("save from newer version".into());
        }
        if let Some(g) = &mut data.state {
            g.shop.add_missing_goods();
            // From before the weapon shop: the art's weapon was always in hand.
            if older {
                g.receive_specialty();
            }
        }
        data.version = SAVE_VERSION;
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
}
