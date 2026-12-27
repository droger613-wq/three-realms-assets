//! Home of the monster story: the camp in the woods, and the dark water in
//! which the hero sees four reflections first.
use crate::{
    actors::Actor,
    cast,
    scene::{Kit, TreeParts, FLOWERS},
};
use bevy::prelude::*;
use game_core::{
    form::Form,
    world::{Village, DEN_POT},
};
use std::f32::consts::FRAC_PI_4;

/// Centre of the camp in the world.
pub const DEN: Vec3 = Vec3::new(-800.0, 0.0, 0.0);
pub const POOL: Vec3 = Vec3::new(-800.0, 0.0, 400.0);

pub fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    assets: Res<AssetServer>,
) {
    let mut kit = Kit {
        commands: &mut commands,
        meshes: &mut meshes,
        mats: &mut mats,
        assets: &assets,
    };
    camp(&mut kit);
    pool(&mut kit);
}

fn camp(kit: &mut Kit) {
    let trees = TreeParts::new(kit);
    let at = |x: f32, z: f32| DEN + Vec3::new(x, 0.0, z);
    let ground = kit.meshes.add(Plane3d::default().mesh().size(220.0, 220.0));
    let moss = kit.ground(Color::srgb(0.40, 0.56, 0.36), 0.95);
    let earth = kit.ground(Color::srgb(0.60, 0.50, 0.37), 0.55);
    kit.commands.spawn((
        Mesh3d(ground),
        MeshMaterial3d(moss),
        Transform::from_translation(DEN),
    ));
    let (x, z) = DEN_POT;
    let square = kit
        .meshes
        .add(Cylinder::new(3.8, 0.04).mesh().resolution(11));
    kit.commands.spawn((
        Mesh3d(square),
        MeshMaterial3d(earth.clone()),
        Transform::from_translation(at(x, z) + Vec3::Y * 0.02),
    ));
    let places = Village::den().places;
    for p in &places {
        let (from, to) = (at(x, z), at(p.x, p.z));
        let way = to - from;
        let path = kit.meshes.add(Cuboid::new(1.2, 0.03, way.length()));
        kit.commands.spawn((
            Mesh3d(path),
            MeshMaterial3d(earth.clone()),
            Transform::from_translation(from + way / 2.0 + Vec3::Y * 0.015)
                .looking_to(way, Vec3::Y),
        ));
        // A lone signpost is small beside tents.
        let size = if p.id == "bamboo" { 1.0 } else { 0.86 };
        kit.model(&p.model, to, size, 0.4);
    }
    // The big pot over its fire.
    let stone = kit.mat(Color::srgb(0.55, 0.53, 0.52));
    let ember = Color::srgb(1.0, 0.5, 0.15);
    let ember = kit.mats.add(StandardMaterial {
        base_color: ember,
        emissive: ember.to_linear() * 2.0,
        ..default()
    });
    let pebble = kit
        .meshes
        .add(Sphere::new(0.24).mesh().ico(0).expect("few faces"));
    for i in 0..9 {
        let a = i as f32 * 0.698;
        kit.commands.spawn((
            Mesh3d(pebble.clone()),
            MeshMaterial3d(stone.clone()),
            Transform::from_translation(at(x + a.cos() * 0.85, z + a.sin() * 0.85))
                .with_rotation(Quat::from_rotation_y(a * 2.0)),
        ));
    }
    let flame = kit
        .meshes
        .add(Cylinder::new(0.6, 0.12).mesh().resolution(8));
    kit.commands.spawn((
        Mesh3d(flame),
        MeshMaterial3d(ember),
        Transform::from_translation(at(x, z) + Vec3::Y * 0.08),
    ));
    let pot = at(x, z) + Vec3::Y * 0.15;
    kit.model("models/products/hot_stew_pot.glb", pot, 1.5, 0.5);

    let rock = "models/props/prop_rock_cluster.glb";
    let dead = "models/props/prop_dead_tree.glb";
    for (model, x, z, size, turn) in [
        (rock, -6.4, -10.6, 1.0, 0.3),
        (rock, -10.8, -5.8, 0.9, 1.8),
        (dead, -3.0, -8.6, 0.8, 0.9),
        (dead, 11.4, 3.6, 0.7, 2.0),
        ("models/props/prop_wooden_fence.glb", 5.0, 9.6, 1.0, 0.2),
        ("models/products/timber_bundle.glb", 4.8, -4.2, 1.1, 0.7),
        ("models/products/herb_bundle.glb", 5.8, -4.0, 1.0, 0.0),
        ("models/props/wooden_lantern.glb", -0.8, 6.6, 0.9, 0.0),
        ("models/props/wooden_lantern.glb", 6.8, 1.0, 0.9, 0.0),
        (FLOWERS, -6.2, 4.4, 0.8, 0.4),
        (FLOWERS, -5.6, -1.4, 0.8, 1.4),
        (FLOWERS, 3.2, 7.4, 0.8, 2.4),
    ] {
        kit.model(model, at(x, z), size, turn);
    }
    // The red berries at the mouth of the cave.
    let bush = at(-3.9, -5.2);
    trees.spawn(kit, bush - Vec3::Y * 0.75, 0.62, 2);
    let red = kit.mat(Color::srgb(0.88, 0.20, 0.16));
    let berry = kit
        .meshes
        .add(Sphere::new(0.12).mesh().ico(1).expect("few faces"));
    for (x, y, z) in [
        (0.45, 0.35, 0.42),
        (0.05, 0.55, 0.60),
        (0.62, 0.62, 0.10),
        (0.30, 0.85, 0.36),
    ] {
        kit.commands.spawn((
            Mesh3d(berry.clone()),
            MeshMaterial3d(red.clone()),
            Transform::from_translation(bush + Vec3::new(x, y, z)),
        ));
    }
    for i in 0..150 {
        let a = i as f32 * 2.399;
        let r = 14.6 + i as f32 * 0.15;
        // Keep the view from the camera's side clear.
        if (a.cos() + a.sin()) * r > 14.0 {
            continue;
        }
        let size = 1.1 + (i * 7 % 5) as f32 * 0.17;
        trees.spawn(kit, at(a.cos() * r, a.sin() * r), size, i);
    }
}

/// Laid out like the temple hall, so the same camera shows it.
fn pool(kit: &mut Kit) {
    let hall = Transform::from_translation(POOL).with_rotation(Quat::from_rotation_y(FRAC_PI_4));
    let floor = kit.mat(Color::srgb(0.24, 0.23, 0.34));
    let glow = |color| StandardMaterial {
        base_color: color,
        unlit: true,
        ..default()
    };
    let water = kit.mats.add(glow(Color::srgb(0.24, 0.62, 0.95)));
    let deep = kit.mats.add(glow(Color::srgb(0.13, 0.36, 0.70)));
    for (r, y, z, mat) in [
        (9.5, -0.4, -2.0, &floor),
        (5.0, -0.18, -2.2, &water),
        (4.5, -0.16, -2.2, &deep),
    ] {
        let disc = kit.meshes.add(Cylinder::new(r, 0.4).mesh().resolution(20));
        kit.commands.spawn((
            Mesh3d(disc),
            MeshMaterial3d(mat.clone()),
            hall * Transform::from_xyz(0.0, y, z),
        ));
    }
    for (i, form) in Form::ALL.into_iter().enumerate() {
        let look = cast::hero(Some(form));
        let x = (i as f32 - 1.5) * 2.1;
        // An arc along the far side of the water.
        let z = -3.4 + (x * 0.22).powi(2) * 2.0;
        kit.commands.spawn((
            Actor::new(kit.assets, look.model),
            hall * Transform::from_xyz(x, 0.06, z).with_scale(Vec3::splat(look.size * 1.15)),
            Visibility::default(),
        ));
    }
    let crystal = "models/props/mana_crystal_node.glb";
    for (x, z, size) in [
        (-7.0, -4.6, 1.5),
        (7.0, -4.4, 1.3),
        (-2.4, -7.6, 1.1),
        (3.4, -7.8, 1.6),
    ] {
        let place = hall * Transform::from_xyz(x, 0.0, z);
        kit.model(crystal, place.translation, size, x);
    }
}
