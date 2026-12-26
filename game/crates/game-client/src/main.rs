//! Phase 1 client: Miru Village vertical slice.
//! Locked isometric camera, portrait/landscape layout, touch+mouse+keys.
mod ads;
mod i18n;
mod input;
mod layout;
mod scene;
mod skill_ui;
mod systems;
mod touch_ui;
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
    println!(
        "content: {} races, {} buildings",
        content.races.len(),
        content.buildings.len()
    );
    let ad = ads::MockAdProvider { available: false };
    use ads::AdProvider;
    println!("ads available: {}", ad.is_available());

    App::new()
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: locale.t("game.title").to_string(),
                        canvas: Some("#game-canvas".into()),
                        fit_canvas_to_parent: true,
                        ..default()
                    }),
                    ..default()
                })
                // Trial assets ship without .meta sidecars; don't 404 each one.
                .set(AssetPlugin {
                    meta_check: bevy::asset::AssetMetaCheck::Never,
                    ..default()
                }),
        )
        .insert_resource(UiLayout(Layout::from_window(1280.0, 720.0)))
        .insert_resource(scene::Game(GameState::new_game(7)))
        .insert_resource(scene::MoveTarget::default())
        .insert_resource(scene::LastTap::default())
        .insert_resource(systems::UiLocale(locale))
        .insert_resource(systems::StatusMsg::default())
        .insert_resource(skill_ui::SkillUi::default())
        .insert_resource(ui::OrbPreview::default())
        .add_systems(
            Startup,
            (
                scene::setup,
                ui::setup_ui,
                skill_ui::setup_skill_ui,
                touch_ui::setup_touch_ui,
            ),
        )
        .add_systems(
            Update,
            (
                track_resize,
                skill_ui::skill_ui_input,
                systems::gameplay,
                systems::sync_player,
                systems::hud,
                ui::sync_ui,
                skill_ui::skill_ui_system,
                touch_ui::touch_ui_system,
                touch_ui::touch_input,
                skill_ui::skill_button_input,
            ),
        )
        .run();
}

fn track_resize(windows: Query<&Window>, mut layout: ResMut<UiLayout>) {
    if let Ok(window) = windows.single() {
        let next = Layout::from_window(window.width(), window.height());
        if next.orientation != layout.0.orientation {
            layout.0 = next;
            println!(
                "layout -> {:?}",
                match next.orientation {
                    Orientation::Portrait => "portrait: orb board bottom",
                    Orientation::Landscape => "landscape: orb board side",
                }
            );
        }
    }
}
