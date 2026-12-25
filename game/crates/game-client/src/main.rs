//! Phase 0 client: locked isometric camera, one glb character,
//! responsive portrait/landscape layout, i18n loaded at startup.
mod ads;
mod i18n;
mod input;
mod layout;

use bevy::prelude::*;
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
                title: locale.t("game.title").to_string(),
                ..default()
            }),
            ..default()
        }))
        .insert_resource(UiLayout(Layout::from_window(1280.0, 720.0)))
        .add_systems(Startup, setup)
        .add_systems(Update, track_resize)
        .run();
}

fn setup(mut commands: Commands, asset_server: Res<AssetServer>) {
    // Locked isometric camera: fixed angle, no free rotation in gameplay.
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(8.0, 8.0, 8.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    commands.spawn((
        DirectionalLight::default(),
        Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -0.9, 0.6, 0.0)),
    ));
    // Baru (Wave 1 glb copied into assets/models for Phase 0).
    commands.spawn(WorldAssetRoot(asset_server.load("models/baru.glb#Scene0")));
}

fn track_resize(windows: Query<&Window>, mut layout: ResMut<UiLayout>) {
    if let Ok(window) = windows.single() {
        let next = Layout::from_window(window.width(), window.height());
        if next.orientation != layout.0.orientation {
            layout.0 = next;
            println!("layout -> {:?}", match next.orientation {
                Orientation::Portrait => "portrait: orb board bottom",
                Orientation::Landscape => "landscape: orb board side",
            });
        }
    }
}
