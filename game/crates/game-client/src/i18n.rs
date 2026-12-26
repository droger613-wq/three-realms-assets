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

#[cfg(test)]
mod tests {
    use super::*;
    use game_core::{
        skill_catalog::SKILL_CATALOG, skill_tree::SKILL_TREES, state::GameState, world::Village,
    };

    /// Every key written in the source, plus the ones built from game data.
    fn used_keys() -> Vec<String> {
        let source = [
            include_str!("act.rs"),
            include_str!("hud.rs"),
            include_str!("lane.rs"),
            include_str!("main.rs"),
            include_str!("modals.rs"),
        ]
        .concat();
        let prefixes = [
            "ui.",
            "goal.",
            "tab.",
            "effect.",
            "shop.",
            "room.",
            "visit.",
            "merge.",
            "martial.",
            "dungeon.",
            "building.",
        ];
        let mut keys: Vec<String> = source
            .split('"')
            .filter(|s| prefixes.iter().any(|p| s.starts_with(p)))
            .filter(|s| s.len() < 40 && !s.contains([' ', '{', '\n']) && !s.ends_with('.'))
            .map(String::from)
            .collect();
        assert!(keys.len() > 60, "the scan found the screens");
        keys.extend(
            [
                "outcome.won",
                "outcome.won.note",
                "outcome.home",
                "outcome.home.note",
            ]
            .map(String::from),
        );
        keys.extend(SKILL_CATALOG.iter().map(|s| format!("skill.{}", s.id)));
        keys.extend(SKILL_TREES.iter().map(|t| format!("tree.{}", t.id)));
        let g = GameState::new_game(1);
        for q in &g.quests {
            keys.extend([format!("quest.{}", q.id), format!("quest.{}.note", q.id)]);
        }
        keys.extend(g.shop.prices.keys().map(|i| format!("item.{i}")));
        let v = Village::miru();
        keys.extend(v.places.iter().map(|p| p.name_key.clone()));
        for n in &v.npcs {
            keys.push(n.name_key.clone());
            keys.extend(["before", "after"].map(|w| format!("dialogue.chat.{}.{w}", n.id)));
        }
        keys.extend(["pray", "farm", "walk"].map(|p| format!("visit.{p}")));
        keys
    }

    #[test]
    fn every_text_key_exists() {
        let loc = Locale::zh_tw();
        let missing: Vec<_> = used_keys().into_iter().filter(|k| !loc.has(k)).collect();
        assert!(missing.is_empty(), "missing in zh-TW.json: {missing:?}");
    }

    /// Reads the font's own character map, so a missing glyph (shown to the
    /// player as an empty box) fails here instead.
    #[test]
    fn font_has_every_character() {
        let font = include_bytes!("../assets/fonts/ui.ttf");
        let covered = glyphs(font);
        let mut missing: Vec<char> = Locale::zh_tw()
            .table
            .values()
            .flat_map(|s| s.chars())
            .chain("0123456789 +×/:（）　＋Lv".chars())
            .filter(|c| *c != '\n' && !covered.contains(&(*c as u32)))
            .collect();
        missing.sort();
        missing.dedup();
        assert!(
            missing.is_empty(),
            "run tools/build_font.py; font lacks {missing:?}"
        );
    }

    fn glyphs(f: &[u8]) -> std::collections::HashSet<u32> {
        let u16at = |i: usize| u16::from_be_bytes([f[i], f[i + 1]]) as usize;
        let u32at = |i: usize| (u16at(i) << 16) | u16at(i + 2);
        let cmap = (0..u16at(4))
            .map(|i| 12 + i * 16)
            .find(|t| &f[*t..*t + 4] == b"cmap")
            .map(|t| u32at(t + 8))
            .expect("cmap table");
        let mut out = std::collections::HashSet::new();
        for i in 0..u16at(cmap + 2) {
            let t = cmap + u32at(cmap + 4 + i * 8 + 4);
            match u16at(t) {
                4 => {
                    let n = u16at(t + 6) / 2;
                    for s in 0..n {
                        let (end, start) = (u16at(t + 14 + s * 2), u16at(t + 16 + (n + s) * 2));
                        out.extend((start..=end).filter(|c| *c != 0xFFFF).map(|c| c as u32));
                    }
                }
                12 => {
                    for g in 0..u32at(t + 12) {
                        let at = t + 16 + g * 12;
                        out.extend((u32at(at)..=u32at(at + 4)).map(|c| c as u32));
                    }
                }
                _ => {}
            }
        }
        out
    }
}
