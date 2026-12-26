//! Client of 轉生戰記：三界天秤. Phone first (portrait, touch); on a computer
//! the same screens are played by clicking and dragging with the mouse.
mod act;
mod actors;
mod board;
mod hud;
mod i18n;
mod input;
mod lane;
mod modals;
mod save;
mod scene;
mod theme;
mod ui;

use bevy::{input::InputSystems, prelude::*};
use game_core::state::GameState;

#[derive(Resource)]
pub struct Game(pub GameState);
#[derive(Resource)]
pub struct UiLocale(pub i18n::Locale);

fn main() {
    let locale = i18n::Locale::zh_tw();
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
                // Assets ship without .meta sidecars; don't 404 each one.
                .set(AssetPlugin {
                    meta_check: bevy::asset::AssetMetaCheck::Never,
                    ..default()
                }),
        )
        .insert_resource(Game(GameState::new_game(7)))
        .insert_resource(UiLocale(locale))
        .init_resource::<input::Pointer>()
        .init_resource::<act::Press>()
        .init_resource::<board::BoardPlay>()
        .init_resource::<scene::Walk>()
        .init_resource::<ui::UiState>()
        .add_message::<act::DoAct>()
        .add_systems(
            Startup,
            (
                theme::setup_theme,
                scene::setup,
                lane::setup,
                ui::setup_ui,
                ui::spawn_labels,
            ),
        )
        .add_systems(PreUpdate, input::read_pointer.after(InputSystems))
        .add_systems(
            Update,
            (
                (
                    act::press_ui,
                    act::carry_out,
                    ui::scroll,
                    scene::walk,
                    board::play_board,
                    ui::tick_game,
                )
                    .chain(),
                (
                    ui::build_ui,
                    ui::show_toast,
                    (ui::live, act::sink_pressed, board::draw_orbs),
                )
                    .chain(),
                (
                    scene::camera_rig,
                    scene::dress_lane,
                    scene::sync_player,
                    scene::sync_nodes,
                    scene::place_labels,
                    lane::stage_hero,
                    lane::sync_enemies,
                    lane::sync_enemy_bars,
                    lane::show_casts,
                    lane::fade_effects,
                )
                    .chain(),
                (
                    actors::spawn_actor_models,
                    actors::rig_actors,
                    actors::hold_weapons,
                    actors::animate_actors,
                )
                    .chain(),
            )
                .chain(),
        )
        .run();
}
