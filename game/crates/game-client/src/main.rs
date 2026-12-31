//! Client of 轉生戰記：三界天秤. Phone first (portrait, touch); on a computer
//! the same screens are played by clicking and dragging with the mouse.
mod act;
mod actors;
mod balance;
mod board;
mod burst;
mod capital;
mod cast;
mod crossing;
mod den;
mod fair;
mod film;
mod harvest_view;
mod hud;
mod i18n;
mod input;
mod lane;
mod modals;
mod modes;
mod naming;
mod north;
mod offline;
mod rain;
mod save;
mod scene;
mod shrine;
mod smithy;
mod sound;
mod story_view;
mod summit;
mod temple;
mod theme;
mod town_view;
mod trail;
mod ui;
mod vault;
mod wear;
mod winter;

use bevy::{input::InputSystems, prelude::*};
use game_core::{form::Form, state::GameState};

#[derive(Resource)]
pub struct Game(pub GameState);
#[derive(Resource)]
pub struct UiLocale(pub i18n::Locale);
impl UiLocale {
    /// Text for `key`, with the hero's name filled in.
    pub fn with_name(&self, key: &str, g: &GameState) -> String {
        let name = if g.story.nameless() {
            "　　" // nobody remembers it
        } else if g.player_name.is_empty() {
            self.0.t("hero.default")
        } else {
            &g.player_name
        };
        let base = if g.story.base.is_empty() {
            self.0.t("town.title")
        } else {
            &g.story.base
        };
        let name_of = |f: Option<Form>| f.map_or("", |f| self.0.t(f.name_key()));
        let form = name_of(g.story.form());
        let agent = name_of(g.story.agent());
        self.0
            .t(key)
            .replace("{name}", name)
            .replace("{base}", base)
            .replace("{buddy}", &g.story.buddy)
            .replace("{dragon}", &g.story.dragon)
            .replace("{cat}", &g.story.cat)
            .replace("{form}", form)
            .replace("{agent}", agent)
    }
}

fn main() {
    let locale = i18n::Locale::of(&i18n::chosen());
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
        .add_plugins(trail::TrailPlugin)
        .insert_resource(Game(GameState::new_game(7)))
        .insert_resource(UiLocale(locale))
        .init_resource::<input::Pointer>()
        .init_resource::<act::Press>()
        .init_resource::<board::BoardPlay>()
        .init_resource::<scene::Walk>()
        .init_resource::<harvest_view::Blows>()
        .init_resource::<film::LaneBlows>()
        .init_resource::<film::Punch>()
        .init_resource::<ui::UiState>()
        .add_message::<act::DoAct>()
        .add_systems(
            Startup,
            (
                theme::setup_theme,
                scene::setup,
                lane::setup,
                wear::setup,
                harvest_view::setup,
                (burst::setup, film::setup),
                town_view::setup,
                story_view::setup,
                temple::setup,
                den::setup,
                shrine::setup,
                fair::setup,
                north::setup,
                vault::setup,
                capital::setup,
                (crossing::setup, summit::setup, rain::setup, balance::setup),
                winter::setup,
                ui::setup_ui,
                sound::setup,
                ui::spawn_labels,
            ),
        )
        .add_systems(PreUpdate, input::read_pointer.after(InputSystems))
        .add_systems(
            Update,
            (
                (
                    naming::receive_name,
                    act::press_ui,
                    act::carry_out,
                    ui::scroll,
                    scene::walk,
                    town_view::tap_plot,
                    harvest_view::play,
                    board::play_board,
                    ui::tick_game,
                    save::autosave,
                    offline::watch,
                    sound::listen,
                    sound::play_music,
                )
                    .chain(),
                (
                    ui::build_ui,
                    ui::show_toast,
                    (
                        ui::live,
                        act::sink_pressed,
                        board::draw_orbs,
                        board::draw_timer,
                    ),
                )
                    .chain(),
                (
                    (film::calm_camera, scene::camera_rig, film::shake_camera).chain(),
                    scene::dress_lane,
                    scene::sync_player,
                    scene::become_form,
                    scene::sync_nodes,
                    ui::translate_labels,
                    scene::place_labels,
                    lane::stage_hero,
                    lane::bring_friends,
                    lane::sync_enemies,
                    lane::sync_enemy_bars,
                    lane::show_casts,
                    lane::fade_effects,
                    film::show_lane_blows,
                )
                    .chain(),
                (
                    harvest_view::sync_field,
                    harvest_view::sync_growth,
                    harvest_view::sync_foes,
                    harvest_view::sync_drops,
                    harvest_view::show_strikes,
                    burst::move_pieces,
                    town_view::sync_town,
                    town_view::staff,
                    town_view::stroll,
                    town_view::place_tags,
                )
                    .chain(),
                (
                    story_view::sync_people,
                    vault::darken,
                    capital::repaint,
                    crossing::freeze,
                    (
                        summit::stick_together,
                        balance::put_together,
                        balance::lean_over,
                    ),
                    story_view::point_the_way,
                    story_view::sync_flag,
                    story_view::sync_wall,
                    story_view::sync_sky,
                    (
                        shrine::light_lanterns,
                        (shrine::let_it_rain, rain::hold_the_rain),
                        shrine::float_spirit,
                        fair::sync_scenery,
                        winter::cover,
                        winter::let_it_snow,
                        fair::sync_egg,
                        (fair::follow_hero, summit::take_off).chain(),
                    ),
                )
                    .chain(),
                (
                    actors::spawn_actor_models,
                    actors::rig_actors,
                    actors::hold_weapons,
                    wear::dress_hero,
                    actors::animate_actors,
                )
                    .chain(),
            )
                .chain(),
        )
        .run();
}
