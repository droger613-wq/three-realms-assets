//! The hero's name: typed in a real text field on the page, checked here.
use crate::{act::DoAct, ui::UiState, UiLocale};
use bevy::prelude::*;

/// What the name being typed is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Naming {
    NewGame,
    Rename,
    /// The settlement gets its name in the story.
    Base,
    /// So does the first follower.
    Buddy,
    /// And the young dragon.
    Dragon,
    /// And the last one in the story: a cat.
    Cat,
}
/// Eight Chinese characters or twelve Latin letters: about as wide as each other.
const MAX_NAME: usize = 24;
fn shortened(name: &str) -> String {
    let mut left = MAX_NAME;
    let fits = |c: &char| {
        let size = if c.is_ascii() { 2 } else { 3 };
        let ok = left >= size;
        left = if ok { left - size } else { 0 };
        ok
    };
    name.chars().take_while(fits).collect()
}

#[cfg(target_arch = "wasm32")]
mod page {
    use wasm_bindgen::prelude::*;
    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_name = askName)]
        pub fn ask(title: &str, current: &str, ok: &str, cancel: &str, problem: &str);
        #[wasm_bindgen(js_name = takeName)]
        pub fn take() -> Option<String>;
    }
}
/// Desktop development build: no text field, the default name is used.
#[cfg(not(target_arch = "wasm32"))]
mod page {
    pub fn ask(_: &str, _: &str, _: &str, _: &str, _: &str) {}
    pub fn take() -> Option<String> {
        Some("Hero".into())
    }
}

pub fn ask(loc: &UiLocale, purpose: Naming, current: &str, problem: &str) {
    let t = |k| loc.0.t(k);
    page::ask(
        t(match purpose {
            Naming::Base => "ch1.name.ask",
            Naming::Buddy => "m1.buddy.ask",
            Naming::Dragon => "ch2.dragon.ask",
            Naming::Cat => "ch8.cat.ask",
            _ => "hero.name.ask",
        }),
        current,
        t("ui.ok"),
        t("ui.cancel"),
        problem,
    );
}

/// The usable name, or what to tell the player.
pub fn check(loc: &UiLocale, typed: &str) -> Result<String, String> {
    let name: String = typed.trim().chars().filter(|c| !c.is_control()).collect();
    let name = shortened(&name).trim_end().to_string();
    if name.is_empty() {
        return Err(loc.0.t("hero.name.empty").into());
    }
    let missing: String = name
        .chars()
        .filter(|c| !crate::theme::can_show(*c))
        .collect();
    if missing.is_empty() {
        Ok(name)
    } else {
        Err(format!("{}{missing}", loc.0.t("hero.name.glyph")))
    }
}

pub fn receive_name(
    mut ui: ResMut<UiState>,
    mut acts: MessageWriter<DoAct>,
    locale: Res<UiLocale>,
) {
    let Some(purpose) = ui.naming else { return };
    let Some(typed) = page::take() else { return };
    match check(&locale, &typed) {
        Ok(name) => {
            ui.naming = None;
            acts.write(DoAct(match purpose {
                Naming::NewGame => crate::act::Act::NewGame(name),
                Naming::Rename => crate::act::Act::Rename(name),
                Naming::Base | Naming::Buddy | Naming::Dragon | Naming::Cat => {
                    crate::act::Act::GiveName(name)
                }
            }));
        }
        Err(problem) => ask(&locale, purpose, typed.trim(), &problem),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn names_are_cleaned_and_must_be_showable() {
        let loc = UiLocale(crate::i18n::Locale::zh_tw());
        assert_eq!(check(&loc, "  陳小龍 "), Ok("陳小龍".into()));
        assert_eq!(check(&loc, "Droger"), Ok("Droger".into()));
        assert_eq!(
            check(&loc, "一二三四五六七八九"),
            Ok("一二三四五六七八".into())
        );
        assert_eq!(check(&loc, "Chestnut Hill"), Ok("Chestnut Hil".into()));
        assert!(check(&loc, " \n").is_err());
        assert!(check(&loc, "🐉").unwrap_err().ends_with("🐉"));
    }
}
