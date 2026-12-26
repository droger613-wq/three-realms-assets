//! Save slot: browser localStorage on the web, a file on desktop.
use game_core::{save::SaveData, state::GameState};

#[cfg(target_arch = "wasm32")]
const KEY: &str = "three-realms-save";

pub fn store(g: &GameState) -> bool {
    let mut save = SaveData::new("player", 7);
    save.state = Some(g.clone());
    write(&save.to_json())
}
pub fn load() -> Option<GameState> {
    SaveData::from_json(&read()?).ok()?.state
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
fn read() -> Option<String> {
    storage()?.get_item(KEY).ok().flatten()
}
#[cfg(not(target_arch = "wasm32"))]
fn write(text: &str) -> bool {
    std::fs::write("save.json", text).is_ok()
}
#[cfg(not(target_arch = "wasm32"))]
fn read() -> Option<String> {
    std::fs::read_to_string("save.json").ok()
}
