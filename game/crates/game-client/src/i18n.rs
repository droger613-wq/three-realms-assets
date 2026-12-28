//! Minimal i18n: all player-visible text goes through keys.
//! A language is one JSON file with the same keys, listed in `LANGUAGES`.
use std::collections::HashMap;

/// Code, and what its speakers call it.
pub const LANGUAGES: [(&str, &str); 2] = [("zh-TW", "中文"), ("en", "English")];

/// The page keeps the choice, apart from the saved game (`web/index.html`).
#[cfg(target_arch = "wasm32")]
mod page {
    use wasm_bindgen::prelude::*;
    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_name = gameLanguage)]
        pub fn chosen() -> String;
        #[wasm_bindgen(js_name = keepLanguage)]
        pub fn keep(code: &str);
    }
}
#[cfg(not(target_arch = "wasm32"))]
mod page {
    pub fn chosen() -> String {
        std::env::var("GAME_LANGUAGE").unwrap_or_default()
    }
    pub fn keep(_: &str) {}
}
pub use page::{chosen, keep};

pub struct Locale {
    pub code: String,
    table: HashMap<String, String>,
}
impl Locale {
    pub fn zh_tw() -> Self {
        Self::from_json("zh-TW", include_str!("../assets/i18n/zh-TW.json"))
    }
    pub fn en() -> Self {
        Self::from_json("en", include_str!("../assets/i18n/en.json"))
    }
    pub fn of(code: &str) -> Self {
        match code {
            "en" => Self::en(),
            _ => Self::zh_tw(),
        }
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
        harvest::Area, skill_catalog::SKILL_CATALOG, skill_tree::SKILL_TREES, state::GameState,
        town::Kind, world::Village,
    };

    /// Every key written in the source, plus the ones built from game data.
    fn used_keys() -> Vec<String> {
        let source = [
            include_str!("act.rs"),
            include_str!("hud.rs"),
            include_str!("lane.rs"),
            include_str!("main.rs"),
            include_str!("modals.rs"),
            include_str!("modes.rs"),
            include_str!("naming.rs"),
            include_str!("save.rs"),
            include_str!("fair.rs"),
            include_str!("smithy.rs"),
            include_str!("town_view.rs"),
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
            "harvest.",
            "town.",
            "title.",
            "hero.",
            "shape.",
            "smithy.",
            "ch1.",
            "m1.",
            "ch2.",
            "ch3.",
            "ch4.",
            "ch8.",
            "wonder.",
        ];
        let mut keys: Vec<String> = source
            .split('"')
            .filter(|s| prefixes.iter().any(|p| s.starts_with(p)))
            .filter(|s| {
                s.len() < 40
                    && !s.ends_with(".rs")
                    && !s.contains([' ', '{', '\n'])
                    && !s.ends_with('.')
            })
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
        for p in v
            .places
            .iter()
            .chain(&Village::den().places)
            .chain(&Village::hill().places)
        {
            keys.push(p.name_key.clone());
        }
        for n in &v.npcs {
            keys.push(n.name_key.clone());
            keys.extend(["before", "after"].map(|w| format!("dialogue.chat.{}.{w}", n.id)));
        }
        keys.push("harvest.gift.wish".into());
        keys.extend([Area::ALL.map(|a| format!("area.{}", a.id()))].concat());
        keys.extend(Kind::ALL.map(|k| format!("town.kind.{}", k.id())));
        keys.extend(game_core::story::text_keys());
        keys
    }

    #[test]
    fn every_text_key_exists() {
        let loc = Locale::zh_tw();
        let missing: Vec<_> = used_keys().into_iter().filter(|k| !loc.has(k)).collect();
        assert!(missing.is_empty(), "missing in zh-TW.json: {missing:?}");
    }

    /// `{name}` and the like, sorted. The longest name differs by language.
    fn blanks(text: &str) -> Vec<&str> {
        let all = text.split('{').skip(1).filter_map(|s| s.split('}').next());
        let mut all: Vec<_> = all.collect();
        all.sort();
        all
    }
    #[test]
    fn every_language_says_everything() {
        let first = Locale::zh_tw();
        for (code, _) in LANGUAGES {
            let loc = Locale::of(code);
            assert_eq!(loc.code, code);
            assert_eq!(loc.table.len(), first.table.len(), "{code}");
            for (key, text) in &first.table {
                assert!(loc.has(key), "{code} lacks {key}");
                assert_eq!(blanks(loc.t(key)), blanks(text), "{code} {key}");
                assert_eq!(loc.t(key).is_empty(), text.is_empty(), "{code} {key}");
            }
        }
    }
    #[test]
    fn suggested_names_are_not_cut_short() {
        use crate::{naming::check, UiLocale};
        for (code, _) in LANGUAGES {
            let loc = UiLocale(Locale::of(code));
            for key in [
                "ch1.names",
                "m1.names",
                "g1.names",
                "m1.buddies",
                "ch2.dragons",
                "ch8.cats",
            ] {
                for name in loc.0.t(key).split(',') {
                    assert_eq!(check(&loc, name).as_deref(), Ok(name), "{code} {key}");
                }
            }
        }
    }

    /// Reads the font's own character map, so a missing glyph (shown to the
    /// player as an empty box) fails here instead.
    #[test]
    fn font_has_every_character() {
        let font = include_bytes!("../assets/fonts/ui.ttf");
        let covered = crate::theme::glyphs(font);
        let all = LANGUAGES.map(|(code, name)| {
            let texts = Locale::of(code).table.into_values().collect::<String>();
            texts + name
        });
        let mut missing: Vec<char> = all
            .iter()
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
}
