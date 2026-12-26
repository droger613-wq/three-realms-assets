//! Miru Village scene with real Wave models (repo assets).
//! Wave 4 art-matched buildings (models/buildings_art/bld_01..16) replace
//! all building block fallbacks; paths align with repo materials area.
use bevy::prelude::*;
use game_core::{gather::NodeKind, state::GameState};

#[derive(Component)]
pub struct PlayerMarker;
#[derive(Component)]
pub struct NodeMarker(pub String);
#[derive(Component)]
pub struct EnemyMarker(pub usize);
#[derive(Resource)]
pub struct Game(pub GameState);
#[derive(Resource, Default)]
pub struct MoveTarget(pub Option<Vec3>);
/// Last pointer position seen (debug line in HUD, touch diagnosis).
#[derive(Resource, Default)]
pub struct LastTap(pub Option<Vec2>);
#[derive(Component)]
pub struct HudText;

fn block(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    mats: &mut Assets<StandardMaterial>,
    size: Vec3,
    pos: Vec3,
    color: Color,
) -> Entity {
    commands
        .spawn((
            Mesh3d(meshes.add(Cuboid::new(size.x, size.y, size.z))),
            MeshMaterial3d(mats.add(StandardMaterial {
                base_color: color,
                ..default()
            })),
            Transform::from_translation(pos),
        ))
        .id()
}
fn model(commands: &mut Commands, assets: &AssetServer, path: &str, pos: Vec3, scale: f32) {
    commands.spawn((
        WorldAssetRoot(assets.load(format!("{path}#Scene0"))),
        Transform::from_translation(pos).with_scale(Vec3::splat(scale)),
    ));
}

pub fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    assets: Res<AssetServer>,
    game: Res<Game>,
    windows: Query<&Window>,
) {
    let portrait = windows
        .single()
        .map(|w| w.height() >= w.width())
        .unwrap_or(false);
    let cam = if portrait { 24.0 } else { 20.0 };
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(cam, cam, cam).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    commands.spawn((
        DirectionalLight::default(),
        Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -0.9, 0.6, 0.0)),
    ));
    block(
        &mut commands,
        &mut meshes,
        &mut mats,
        Vec3::new(28.0, 0.2, 28.0),
        Vec3::new(0.0, -0.1, 0.0),
        Color::srgb(0.45, 0.72, 0.38),
    );
    // Buildings: Wave 4 art-matched glb for every place (core Place.model),
    // no block fallback. Hotspring keeps pool + bucket props beside ryokan.
    for p in &game.0.village.places {
        model(
            &mut commands,
            &assets,
            &p.model,
            Vec3::new(p.x, 0.0, p.z),
            0.82,
        );
        if p.id == "hotspring" {
            model(
                &mut commands,
                &assets,
                "models/props/hotspring_pool.glb",
                Vec3::new(p.x + 3.0, 0.0, p.z + 1.0),
                1.0,
            );
            model(
                &mut commands,
                &assets,
                "models/props/bath_bucket_towel.glb",
                Vec3::new(p.x + 4.5, 0.0, p.z + 2.0),
                1.0,
            );
        }
        model(
            &mut commands,
            &assets,
            "models/props/wooden_lantern.glb",
            Vec3::new(p.x + 2.2, 0.0, p.z + 2.2),
            1.0,
        );
    }
    // NPCs: Lika/Baru real character glb, villager fallback sphere.
    for npc in &game.0.village.npcs {
        match npc.id.as_str() {
            "lika" => model(
                &mut commands,
                &assets,
                "models/characters/female_lika_slim.glb",
                Vec3::new(npc.x, 0.0, npc.z),
                1.0,
            ),
            "baru" => model(
                &mut commands,
                &assets,
                "models/characters/tiger_beastman_baru.glb",
                Vec3::new(npc.x, 0.0, npc.z),
                1.0,
            ),
            _ => {
                commands.spawn((
                    Mesh3d(meshes.add(Sphere::new(0.45))),
                    MeshMaterial3d(mats.add(StandardMaterial {
                        base_color: Color::srgb(0.95, 0.8, 0.55),
                        ..default()
                    })),
                    Transform::from_xyz(npc.x, 0.8, npc.z),
                ));
            }
        }
    }
    // Gather nodes: crystal/slime real models, tree/herb shaped fallbacks.
    for n in &game.0.gather.nodes {
        let pos = Vec3::new(n.x, 0.0, n.z);
        let e = match n.kind {
            NodeKind::Rock => {
                model(
                    &mut commands,
                    &assets,
                    "models/props/mana_crystal_node.glb",
                    pos,
                    1.0,
                );
                block(
                    &mut commands,
                    &mut meshes,
                    &mut mats,
                    Vec3::new(0.3, 0.3, 0.3),
                    pos + Vec3::Y * 0.15,
                    Color::srgb(0.5, 0.5, 0.55),
                )
            }
            NodeKind::Beast => {
                model(
                    &mut commands,
                    &assets,
                    "models/monsters/slime_water.glb",
                    pos,
                    1.0,
                );
                block(
                    &mut commands,
                    &mut meshes,
                    &mut mats,
                    Vec3::new(0.3, 0.3, 0.3),
                    pos + Vec3::Y * 0.15,
                    Color::srgb(0.4, 0.7, 0.9),
                )
            }
            NodeKind::Tree => {
                let t = block(
                    &mut commands,
                    &mut meshes,
                    &mut mats,
                    Vec3::new(0.4, 1.2, 0.4),
                    pos + Vec3::Y * 0.6,
                    Color::srgb(0.45, 0.3, 0.2),
                );
                commands.spawn((
                    Mesh3d(meshes.add(Sphere::new(0.9))),
                    MeshMaterial3d(mats.add(StandardMaterial {
                        base_color: Color::srgb(0.25, 0.6, 0.3),
                        ..default()
                    })),
                    Transform::from_translation(pos + Vec3::Y * 1.8),
                ));
                t
            }
            NodeKind::Herb => block(
                &mut commands,
                &mut meshes,
                &mut mats,
                Vec3::new(0.9, 0.6, 0.9),
                pos + Vec3::Y * 0.3,
                Color::srgb(0.35, 0.8, 0.4),
            ),
        };
        commands.entity(e).insert(NodeMarker(n.id.clone()));
    }
    // Enemy slime preview near village edge + player marker.
    model(
        &mut commands,
        &assets,
        "models/monsters/slime_water.glb",
        Vec3::new(9.0, 0.0, 6.0),
        1.2,
    );
    // Player: bright orange pillar + floating marker so movement is
    // obvious on a phone screen (the old pale-yellow block hid behind
    // the HUD/orb board and looked like nothing moved).
    let e = block(
        &mut commands,
        &mut meshes,
        &mut mats,
        Vec3::new(0.8, 1.6, 0.8),
        Vec3::new(0.0, 0.8, 0.0),
        Color::srgb(1.0, 0.45, 0.05),
    );
    commands.entity(e).insert(PlayerMarker).with_children(|p| {
        p.spawn((
            Mesh3d(meshes.add(Sphere::new(0.32))),
            MeshMaterial3d(mats.add(StandardMaterial {
                base_color: Color::srgb(1.0, 0.15, 0.1),
                ..default()
            })),
            Transform::from_xyz(0.0, 1.35, 0.0),
        ));
    });
    commands.spawn((
        Text::new(""),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(12.0),
            top: Val::Px(12.0),
            max_width: Val::Percent(if portrait { 66.0 } else { 80.0 }),
            padding: UiRect::all(Val::Px(8.0)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.05, 0.08, 0.15, 0.72)),
        TextColor(Color::WHITE),
        TextFont {
            font: bevy::text::FontSource::Handle(assets.load("fonts/noto-sans-tc-subset.ttf")),
            font_size: FontSize::Px(20.0),
            ..default()
        },
        HudText,
    ));
}
