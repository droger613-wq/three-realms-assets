//! Miru Village scene with real Wave models (repo assets) and block
//! fallbacks where Wave2/3 binaries are not synced locally yet.
//! Model paths align with repo materials area: models/{characters,props,monsters}.
use bevy::prelude::*;
use game_core::{gather::NodeKind, state::GameState};

#[derive(Component)] pub struct PlayerMarker;
#[derive(Component)] pub struct NodeMarker(pub String);
#[derive(Component)] pub struct EnemyMarker(pub usize);
#[derive(Resource)] pub struct Game(pub GameState);
#[derive(Resource, Default)] pub struct MoveTarget(pub Option<Vec3>);
#[derive(Component)] pub struct HudText;

fn block(commands: &mut Commands, meshes: &mut Assets<Mesh>,
    mats: &mut Assets<StandardMaterial>, size: Vec3, pos: Vec3, color: Color) -> Entity {
    commands.spawn((Mesh3d(meshes.add(Cuboid::new(size.x, size.y, size.z))),
        MeshMaterial3d(mats.add(StandardMaterial { base_color: color, ..default() })),
        Transform::from_translation(pos))).id()
}
fn model(commands: &mut Commands, assets: &AssetServer, path: &str, pos: Vec3, scale: f32) {
    commands.spawn((WorldAssetRoot(assets.load(format!("{path}#Scene0"))),
        Transform::from_translation(pos).with_scale(Vec3::splat(scale))));
}

pub fn setup(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>, assets: Res<AssetServer>, game: Res<Game>) {
    commands.spawn((Camera3d::default(),
        Transform::from_xyz(14.0, 14.0, 14.0).looking_at(Vec3::ZERO, Vec3::Y)));
    commands.spawn((DirectionalLight::default(),
        Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -0.9, 0.6, 0.0))));
    block(&mut commands, &mut meshes, &mut mats, Vec3::new(28.0, 0.2, 28.0),
        Vec3::new(0.0, -0.1, 0.0), Color::srgb(0.45, 0.72, 0.38));
    // Buildings: real model where synced (hotspring), fallback block + lantern prop else.
    // Wave2/3 building glb paths are recorded in core Place.model for later swap-in.
    let colors = [Color::srgb(0.3, 0.45, 0.85), Color::srgb(0.9, 0.6, 0.25),
        Color::srgb(0.75, 0.4, 0.3), Color::srgb(0.55, 0.4, 0.3), Color::srgb(0.4, 0.75, 0.8)];
    for (i, p) in game.0.village.places.iter().enumerate() {
        if p.id == "hotspring" {
            model(&mut commands, &assets, "models/props/hotspring_pool.glb",
                Vec3::new(p.x, 0.0, p.z), 1.0);
            model(&mut commands, &assets, "models/props/bath_bucket_towel.glb",
                Vec3::new(p.x + 2.0, 0.0, p.z + 1.0), 1.0);
        } else {
            block(&mut commands, &mut meshes, &mut mats, Vec3::new(3.0, 2.4, 3.0),
                Vec3::new(p.x, 1.2, p.z), colors[i % colors.len()]);
            block(&mut commands, &mut meshes, &mut mats, Vec3::new(3.6, 0.5, 3.6),
                Vec3::new(p.x, 2.65, p.z), Color::srgb(0.65, 0.3, 0.25));
        }
        model(&mut commands, &assets, "models/props/wooden_lantern.glb",
            Vec3::new(p.x + 2.2, 0.0, p.z + 2.2), 1.0);
    }
    // NPCs: Lika/Baru real character glb, villager fallback sphere.
    for npc in &game.0.village.npcs {
        match npc.id.as_str() {
            "lika" => model(&mut commands, &assets,
                "models/characters/female_lika_slim.glb", Vec3::new(npc.x, 0.0, npc.z), 1.0),
            "baru" => model(&mut commands, &assets,
                "models/characters/tiger_beastman_baru.glb", Vec3::new(npc.x, 0.0, npc.z), 1.0),
            _ => { commands.spawn((Mesh3d(meshes.add(Sphere::new(0.45))),
                MeshMaterial3d(mats.add(StandardMaterial {
                    base_color: Color::srgb(0.95, 0.8, 0.55), ..default() })),
                Transform::from_xyz(npc.x, 0.8, npc.z))); }
        }
    }
    // Gather nodes: crystal/slime real models, tree/herb shaped fallbacks.
    for n in &game.0.gather.nodes {
        let pos = Vec3::new(n.x, 0.0, n.z);
        let e = match n.kind {
            NodeKind::Rock => { model(&mut commands, &assets,
                "models/props/mana_crystal_node.glb", pos, 1.0);
                block(&mut commands, &mut meshes, &mut mats, Vec3::new(0.3, 0.3, 0.3),
                    pos + Vec3::Y * 0.15, Color::srgb(0.5, 0.5, 0.55)) }
            NodeKind::Beast => { model(&mut commands, &assets,
                "models/monsters/slime_water.glb", pos, 1.0);
                block(&mut commands, &mut meshes, &mut mats, Vec3::new(0.3, 0.3, 0.3),
                    pos + Vec3::Y * 0.15, Color::srgb(0.4, 0.7, 0.9)) }
            NodeKind::Tree => { let t = block(&mut commands, &mut meshes, &mut mats,
                    Vec3::new(0.4, 1.2, 0.4), pos + Vec3::Y * 0.6, Color::srgb(0.45, 0.3, 0.2));
                commands.spawn((Mesh3d(meshes.add(Sphere::new(0.9))),
                    MeshMaterial3d(mats.add(StandardMaterial {
                        base_color: Color::srgb(0.25, 0.6, 0.3), ..default() })),
                    Transform::from_translation(pos + Vec3::Y * 1.8))); t }
            NodeKind::Herb => block(&mut commands, &mut meshes, &mut mats,
                Vec3::new(0.9, 0.6, 0.9), pos + Vec3::Y * 0.3, Color::srgb(0.35, 0.8, 0.4)),
        };
        commands.entity(e).insert(NodeMarker(n.id.clone()));
    }
    // Enemy slime preview near village edge + player marker.
    model(&mut commands, &assets, "models/monsters/slime_water.glb",
        Vec3::new(9.0, 0.0, 6.0), 1.2);
    let e = block(&mut commands, &mut meshes, &mut mats, Vec3::new(0.7, 1.2, 0.7),
        Vec3::new(0.0, 0.6, 0.0), Color::srgb(0.95, 0.85, 0.3));
    commands.entity(e).insert(PlayerMarker);
    commands.spawn((Text::new(""), Node { position_type: PositionType::Absolute,
        left: Val::Px(12.0), top: Val::Px(12.0), ..default() },
        TextFont { font_size: FontSize::Px(20.0), ..default() }, HudText));
}
