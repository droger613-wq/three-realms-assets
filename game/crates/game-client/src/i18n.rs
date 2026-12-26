//! Minimal i18n: all player-visible text goes through keys.
//! zh-TW ships first; en/ja files can be added without code changes.
use std::collections::HashMap;

pub struct Locale {
    pub code: String,
    table: HashMap<String, String>,
}
impl Locale {
    pub fn zh_tw() -> Self {
        Self::from_json("zh-TW", include_str!("../assets/i18n/zh-TW.json"))
    }
    pub fn from_json(code: &str, json: &str) -> Self {
        let table = serde_json::from_str(json).unwrap_or_default();
        Self {
            code: code.into(),
            table,
        }
    }
    pub fn has(&self, key: &str) -> bool {
        self.table.contains_key(key)
    }
    pub fn t<'a>(&'a self, key: &'a str) -> &'a str {
        self.table.get(key).map(|s| s.as_str()).unwrap_or(key)
    }
}
