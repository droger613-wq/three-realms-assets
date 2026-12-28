//! The game kept on the device: fetching all of it, and new versions. The page
//! does the work (`web/offline.js`); this shows it and passes on the wishes.
use crate::{
    act::Act,
    save,
    theme::*,
    ui::{Modal, UiState, View},
    Game, UiLocale,
};
use bevy::prelude::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Offline {
    /// Not known yet, or this browser cannot keep files.
    #[default]
    Unknown,
    /// This many megabytes are still missing.
    Part(u32),
    /// Percent of the rest that is here.
    Getting(u32),
    Full,
    /// A new version, in megabytes to fetch.
    New(u32),
    Updating(u32),
    /// The new version is here and starts with the next page load.
    Ready,
}

#[cfg(target_arch = "wasm32")]
mod page {
    use wasm_bindgen::prelude::*;
    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_name = offlineState)]
        pub fn state() -> String;
        #[wasm_bindgen(js_name = offlineAll)]
        pub fn all();
        #[wasm_bindgen(js_name = offlineUpdate)]
        pub fn update();
        #[wasm_bindgen(js_name = offlineRestart)]
        pub fn restart();
    }
}
/// The desktop development build has everything already.
#[cfg(not(target_arch = "wasm32"))]
mod page {
    pub fn state() -> String {
        String::new()
    }
    pub fn all() {}
    pub fn update() {}
    pub fn restart() {}
}
pub use page::{all, restart, update};

fn read(state: &str) -> Offline {
    let (name, n) = state.split_once(':').unwrap_or((state, "0"));
    let n = n.parse().unwrap_or(0);
    match name {
        "part" => Offline::Part(n),
        "getting" => Offline::Getting(n),
        "full" => Offline::Full,
        "new" => Offline::New(n),
        "updating" => Offline::Updating(n),
        "ready" => Offline::Ready,
        _ => Offline::Unknown,
    }
}

/// What to tell the player when things change while they do something else.
fn news(was: Offline, now: Offline) -> Option<&'static str> {
    use Offline::*;
    match (was, now) {
        (Getting(_), Part(_)) | (Updating(_), New(_)) => Some("ui.offline.failed"),
        (Getting(_), Full) => Some("ui.offline.done"),
        (New(_) | Updating(_) | Ready, New(_)) => None,
        (_, New(_)) => Some("ui.update.news"),
        (Ready, Ready) => None,
        (_, Ready) => Some("ui.update.here"),
        _ => None,
    }
}

pub fn watch(
    game: Res<Game>,
    locale: Res<UiLocale>,
    time: Res<Time>,
    mut ui: ResMut<UiState>,
    mut waited: Local<f32>,
    mut waiting: Local<Option<&'static str>>,
) {
    *waited += time.delta_secs();
    if *waited < 0.3 {
        return;
    }
    *waited = 0.0;
    let (was, now) = (ui.offline, read(&page::state()));
    let title = matches!(ui.modal, Modal::Title | Modal::NewGame);
    if was != now {
        ui.offline = now;
        // The player asked for the new version and is still waiting for it.
        let asked = matches!(was, Offline::Updating(_)) && now == Offline::Ready;
        if asked && (title || ui.modal == Modal::Menu) && ui.naming.is_none() {
            start_anew(&game.0, title);
            return;
        }
        if let Some(key) = news(was, now) {
            *waiting = Some(key);
        }
    }
    // Not in the middle of a fight. The title screen shows new versions itself,
    // but not that a download failed.
    let g = &game.0;
    if g.battle.is_some() || g.harvest.is_some() || g.talking() || ui.message().is_some() {
        return;
    }
    // New versions stay in mind until the player has left the title screen.
    if title && *waiting != Some("ui.offline.failed") {
        return;
    }
    let Some(key) = waiting.take() else { return };
    if key != "ui.update.news" || matches!(now, Offline::New(_)) {
        ui.toast(locale.0.t(key).to_string());
    }
}
/// Load the page again with the new version. On the title screen there is
/// nothing to save, and saving there would overwrite the player's game.
pub fn start_anew(g: &game_core::state::GameState, title: bool) {
    if title || save::store(g) {
        restart();
    }
}

/// A new version, on the title screen and in the menu.
pub fn update_row(p: &mut ChildSpawnerCommands, v: &View) {
    match v.ui.offline {
        Offline::New(mb) => {
            text(p, v.t("ui.update.note"), 15.0, INK_SOFT);
            let label = v.t("ui.update").replace("{mb}", &mb.to_string());
            button(p, &label, Act::Update, LEAF);
        }
        Offline::Updating(share) => text(p, percent_text(v, "ui.updating", share), 17.0, INK),
        Offline::Ready => button(p, &v.t("ui.update.start"), Act::StartAnew, LEAF),
        _ => {}
    }
}
/// Fetching the whole game, in the menu.
pub fn whole_row(p: &mut ChildSpawnerCommands, v: &View) {
    match v.ui.offline {
        Offline::Part(mb) => {
            let label = v.t("ui.offline.get").replace("{mb}", &mb.to_string());
            button(p, &label, Act::GetAll, ROOF_BLUE);
            text(p, v.t("ui.offline.note"), 15.0, INK_SOFT);
        }
        Offline::Getting(share) => text(p, percent_text(v, "ui.offline.getting", share), 17.0, INK),
        Offline::Full => text(p, v.t("ui.offline.full"), 15.0, INK_SOFT),
        _ => {}
    }
}
fn percent_text(v: &View, key: &str, share: u32) -> String {
    v.t(key).replace("{n}", &share.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_page_is_understood() {
        assert_eq!(read(""), Offline::Unknown);
        assert_eq!(read("part:57"), Offline::Part(57));
        assert_eq!(read("updating:35"), Offline::Updating(35));
        assert_eq!(read("ready"), Offline::Ready);
    }
    #[test]
    fn news_is_told_once() {
        use Offline::*;
        assert_eq!(news(Full, New(11)), Some("ui.update.news"));
        assert_eq!(news(New(11), New(12)), None);
        assert_eq!(news(Updating(40), New(9)), Some("ui.offline.failed"));
        assert_eq!(news(Updating(95), Ready), Some("ui.update.here"));
        assert_eq!(news(Unknown, Part(57)), None);
        assert_eq!(news(Getting(95), Full), Some("ui.offline.done"));
    }
}
