//! Save slot: browser localStorage on the web, a file on desktop. The game
//! saves itself every few seconds while the player is not in the middle of a
//! fight or a harvest run.
use crate::{
    ui::{Modal, UiState},
    Game, UiLocale,
};
use bevy::prelude::*;
use game_core::{
    save::{Problem, SaveData},
    state::GameState,
};

#[cfg(target_arch = "wasm32")]
const KEY: &str = "three-realms-save";
/// Copy of a save this version could not use whole.
#[cfg(target_arch = "wasm32")]
const KEPT: &str = "three-realms-save-kept";
const EVERY: f32 = 5.0;

pub fn store(g: &GameState) -> bool {
    let mut save = SaveData::new(&g.player_name, 7);
    save.level = g.level().min(255) as u8;
    save.saved_at = now();
    save.state = Some(g.clone());
    write(&save.to_json())
}
/// The saved game, if there is one. Whatever does not fit this version is
/// copied aside first, because the next save replaces it.
pub fn load() -> Option<Result<GameState, Problem>> {
    let text = read()?;
    let data = SaveData::from_json(&text);
    if !data.as_ref().is_ok_and(|d| !d.mended) {
        keep(&text);
    }
    let game = data.and_then(|d| d.resume(now()).ok_or(Problem::Unreadable));
    Some(game)
}

pub fn autosave(
    game: Res<Game>,
    time: Res<Time>,
    locale: Res<UiLocale>,
    mut ui: ResMut<UiState>,
    mut waited: Local<f32>,
    mut warned: Local<bool>,
) {
    let g = &game.0;
    // Before the player has chosen "continue", saving would wipe their game.
    if matches!(ui.modal, Modal::Title | Modal::NewGame)
        || g.battle.is_some()
        || g.harvest.is_some()
    {
        return;
    }
    *waited += time.delta_secs();
    if *waited < EVERY {
        return;
    }
    *waited = 0.0;
    if !store(g) && !*warned {
        *warned = true;
        ui.toast(locale.0.t("ui.save_failed").to_string());
    }
}

/// Unix seconds.
#[cfg(target_arch = "wasm32")]
pub fn now() -> u64 {
    (js_sys::Date::now() / 1000.0) as u64
}
#[cfg(not(target_arch = "wasm32"))]
pub fn now() -> u64 {
    let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    t.map_or(0, |d| d.as_secs())
}
#[cfg(target_arch = "wasm32")]
fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok().flatten()
}
#[cfg(target_arch = "wasm32")]
fn write(text: &str) -> bool {
    storage().is_some_and(|s| s.set_item(KEY, text).is_ok())
}
#[cfg(target_arch = "wasm32")]
fn keep(text: &str) {
    if let Some(s) = storage() {
        let _ = s.set_item(KEPT, text);
    }
}
#[cfg(target_arch = "wasm32")]
fn read() -> Option<String> {
    storage()?.get_item(KEY).ok().flatten()
}
#[cfg(not(target_arch = "wasm32"))]
fn write(text: &str) -> bool {
    std::fs::write("save.json", text).is_ok()
}
#[cfg(not(target_arch = "wasm32"))]
fn keep(text: &str) {
    let _ = std::fs::write("save.kept.json", text);
}
#[cfg(not(target_arch = "wasm32"))]
fn read() -> Option<String> {
    std::fs::read_to_string("save.json").ok()
}
