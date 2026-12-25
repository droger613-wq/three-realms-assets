//! Phase 1 client: Miru Village vertical slice.
//! Locked isometric camera, portrait/landscape layout, touch+mouse+keys.
mod ads;
mod i18n;
mod input;
mod layout;
mod scene;
mod systems;
mod ui;

use bevy::prelude::*;
use game_core::state::GameState;
use layout::{Layout, Orientation};

#[derive(Resource)]
struct UiLayout(Layout);

fn main() {
    let locale = i18n::Locale::zh_tw();
    println!("{} [{}]", locale.t("game.title"), locale.code);
    let content = game_content::Content::embedded();
    println!("content: {} races, {} buildings", content.races.len(), content.buildings.len());
    let ad = ads::MockAdProvider { available: false };
    use ads::AdProvider;
    println!("ads available: {}", ad.is_available());

    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: locale.t("game.title").to_string(), ..default() }),
            ..default() }))
        .insert_resource(UiLayout(Layout::from_window(1280.0, 720.0)))
        .insert_resource(scene::Game(GameState::new_game(7)))
        .insert_resource(scene::MoveTarget::default())
        .insert_resource(systems::UiLocale(locale))
        .add_systems(Startup, (scene::setup, ui::setup_ui))
        .add_systems(Update, (track_resize, systems::gameplay,
            systems::sync_player, systems::hud, ui::sync_ui))
        .run();
}

fn track_resize(windows: Query<&Window>, mut layout: ResMut<UiLayout>) {
    if let Ok(window) = windows.single() {
        let next = Layout::from_window(window.width(), window.height());
        if next.orientation != layout.0.orientation {
            layout.0 = next;
            println!("layout -> {:?}", match next.orientation {
                Orientation::Portrait => "portrait: orb board bottom",
                Orientation::Landscape => "landscape: orb board side" });
        }
    }
}
