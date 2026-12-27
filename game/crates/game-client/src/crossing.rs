//! What the sixth chapter puts into the world: a room of a hundred candles,
//! the middle of the broken bridge, frost on both thrones, two sleeping kings
//! and a crack in the stars.
use crate::{
    capital::{light, tower_lights, BRIDGE, CASTLE, CITY},
    fair::{block, child, root, BEAM, PLANK},
    lane::EnemyMarker,
    scene::Kit,
    Game,
};
use bevy::prelude::*;
use game_core::story::{Fight, Ground, Story};
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, TAU};

pub const CANDLES: Vec3 = Vec3::new(1600.0, 0.0, 1200.0);
const WALL: &str = "models/dungeon/wall.glb";
const PILLAR: &str = "models/dungeon/pillar.glb";
const LANTERN: &str = "models/props/wooden_lantern.glb";
const SHIELD: &str = "models/weapons/shield_oak_crest.glb";
const STEW: &str = "models/products/hot_stew_pot.glb";
const WAX: Color = Color::srgb(0.96, 0.92, 0.82);
const ICE: Color = Color::srgb(0.72, 0.88, 0.98);
const STEEL: Color = Color::srgb(0.70, 0.74, 0.80);
const RIM: Color = Color::srgb(0.80, 0.76, 1.0);
const ROOF: Color = Color::srgb(0.82, 0.42, 0.28);
const SHEET: Color = Color::srgb(0.90, 0.88, 0.84);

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
    candles(&mut kit);
    middle(&mut kit);
    for (base, bed) in [(CITY, city_bed as fn(&Story) -> bool), (CASTLE, castle_bed)] {
        frost(&mut kit, base);
        bedding(&mut kit, base, bed);
    }
    stars(&mut kit);
}
fn city_bed(s: &Story) -> bool {
    s.ground() == Ground::City && s.lies_down("king")
}
fn castle_bed(s: &Story) -> bool {
    s.ground() == Ground::Castle && s.lies_down("grum")
}

/// No window, and candles wherever nobody stands.
fn candles(kit: &mut Kit) {
    let r = root(kit, CANDLES, 0.0, 1.0, |s| s.ground() == Ground::Candles);
    let floor = Transform::from_xyz(0.0, -0.05, 0.0);
    let stone = Color::srgb(0.46, 0.42, 0.46);
    block(kit, r, Vec3::new(40.0, 0.1, 40.0), stone, floor);
    let rug = Transform::from_xyz(-1.6, 0.01, -1.6);
    block(
        kit,
        r,
        Vec3::new(2.6, 0.02, 2.6),
        Color::srgb(0.55, 0.26, 0.28),
        rug,
    );
    for i in 0..3 {
        let along = -4.0 + i as f32 * 4.0;
        kit.model(WALL, CANDLES + Vec3::new(along, 0.0, -6.6), 1.0, 0.0);
        kit.model(WALL, CANDLES + Vec3::new(-6.6, 0.0, along), 1.0, FRAC_PI_2);
    }
    kit.model(PILLAR, CANDLES + Vec3::new(-6.0, 0.0, -6.0), 1.0, 0.0);
    // All of them together are as warm as a stove.
    for (x, z) in [(-1.6, -1.6), (2.2, 2.2)] {
        kit.commands.spawn((
            PointLight {
                color: Color::srgb(1.0, 0.66, 0.34),
                intensity: 900_000.0,
                range: 16.0,
                ..default()
            },
            Transform::from_xyz(x, 3.2, z),
            ChildOf(r),
        ));
    }
    let stick = kit
        .meshes
        .add(Cylinder::new(0.09, 1.0).mesh().resolution(8));
    let wax = kit.mat(WAX);
    // One mesh and one colour for all the flames.
    let flame = kit.meshes.add(Sphere::new(0.09).mesh().uv(8, 6));
    let fire = kit.mats.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.72, 0.25),
        unlit: true,
        ..default()
    });
    for i in 0..100 {
        // Seeds of a sunflower, with the pope in the middle.
        let k = i as f32;
        let (a, far) = (k * 2.4, 1.15 + (k / 100.0).sqrt() * 4.6);
        let at = Vec3::new(-1.6 + a.cos() * far, 0.0, -1.6 + a.sin() * far);
        let tall = 0.22 + (i * 7 % 5) as f32 * 0.07;
        let body = Transform::from_translation(at + Vec3::Y * tall / 2.0)
            .with_scale(Vec3::new(1.0, tall, 1.0));
        kit.commands.spawn((
            Mesh3d(stick.clone()),
            MeshMaterial3d(wax.clone()),
            body,
            ChildOf(r),
        ));
        let tip = Transform::from_translation(at + Vec3::Y * (tall + 0.11))
            .with_scale(Vec3::new(0.8, 1.6, 0.8));
        kit.commands.spawn((
            Mesh3d(flame.clone()),
            MeshMaterial3d(fire.clone()),
            tip,
            ChildOf(r),
        ));
    }
}

/// Shields, doors, lids and a piece of roof, end to end over the river.
fn middle(kit: &mut Kit) {
    let r = root(kit, BRIDGE, 0.0, 1.0, |s| {
        s.ground() == Ground::Bridge && s.bridge_joined()
    });
    let lit = root(kit, BRIDGE, 0.0, 1.0, |s| {
        s.ground() == Ground::Bridge && s.bridge_joined() && s.since("tail6")
    });
    let mut put = |size, color, at| block(kit, r, size, color, at);
    for z in [-2.7, -0.5] {
        let beam = Transform::from_xyz(-15.5, 0.86, z);
        put(Vec3::new(7.0, 0.22, 0.24), BEAM, beam);
    }
    // Doors of the castle on their side, a table, a slice of the roof.
    for (i, x) in [-13.4, -14.3, -16.4, -17.6].into_iter().enumerate() {
        let k = i as f32;
        let door = Transform::from_xyz(x, 1.03 + k % 2.0 * 0.04, -1.6)
            .with_rotation(Quat::from_rotation_y((k - 1.5) * 0.05));
        put(Vec3::new(0.86, 0.12, 2.7), PLANK.darker(k * 0.05), door);
        let knob = door.mul_transform(Transform::from_xyz(0.25, 0.1, 0.9));
        put(Vec3::new(0.12, 0.1, 0.12), STEEL, knob);
    }
    for i in 0..4 {
        let tile = Transform::from_xyz(-15.35, 1.06, -2.6 + i as f32 * 0.68)
            .with_rotation(Quat::from_rotation_x(0.12));
        put(
            Vec3::new(1.1, 0.1, 0.72),
            ROOF.darker(i as f32 * 0.03),
            tile,
        );
    }
    for (x, z, turn) in [(-13.0, -2.2, 0.3), (-13.1, -0.9, 0.9), (-17.0, -2.2, 0.1)] {
        let flat = Quat::from_rotation_y(turn) * Quat::from_rotation_x(-FRAC_PI_2);
        child(kit, r, SHIELD, Vec3::new(x, 1.16, z), 0.9, flat);
    }
    let lid = kit
        .meshes
        .add(Cylinder::new(0.52, 0.08).mesh().resolution(14));
    let steel = kit.mat(STEEL);
    for (x, z) in [(-14.4, -1.0), (-16.1, -2.2), (-16.6, -0.9), (-17.9, -1.7)] {
        kit.commands.spawn((
            Mesh3d(lid.clone()),
            MeshMaterial3d(steel.clone()),
            Transform::from_xyz(x, 1.17, z),
            ChildOf(r),
        ));
        let grip = Transform::from_xyz(x, 1.25, z);
        block(kit, r, Vec3::new(0.16, 0.12, 0.16), BEAM, grip);
    }
    // One long table before the bridge, with a pot at either end.
    let top = Transform::from_xyz(-1.4, 0.8, -4.4).with_rotation(Quat::from_rotation_y(FRAC_PI_4));
    block(kit, r, Vec3::new(4.6, 0.14, 1.1), PLANK, top);
    for x in [-1.9, 1.9] {
        let leg = top.mul_transform(Transform::from_xyz(x, -0.4, 0.0));
        block(kit, r, Vec3::new(0.18, 0.75, 0.9), BEAM, leg);
        let pot = top.mul_transform(Transform::from_xyz(x * 0.7, 0.08, 0.0));
        child(kit, r, STEW, pot.translation, 0.5, Quat::IDENTITY);
    }
    for i in 0..9 {
        let x = -9.0 - i as f32 * 1.6;
        for z in [-3.2, 0.0] {
            let post = Transform::from_xyz(x, 1.9, z);
            block(kit, lit, Vec3::new(0.09, 1.6, 0.09), BEAM, post);
            let lamp = Transform::from_xyz(x, 2.7, z);
            light(kit, lit, Sphere::new(0.22).mesh().into(), lamp);
        }
    }
    for (x, z) in [(6.6, -2.6), (-7.0, 3.2), (6.6, 5.0)] {
        child(kit, lit, LANTERN, Vec3::new(x, 0.0, z), 1.2, Quat::IDENTITY);
    }
    tower_lights(kit, lit);
}

/// Splinters of ice: tall ones behind the seat, small ones before it.
fn frost(kit: &mut Kit, base: Vec3) {
    let r = root(kit, base, 0.0, 1.0, |s| {
        s.part == 6 && s.active() && s.during("throne6", "chair6")
    });
    let seat = Transform::from_xyz(-4.6, 0.0, -4.6).with_rotation(Quat::from_rotation_y(FRAC_PI_4));
    let cone = kit.meshes.add(Cone::new(0.28, 1.0).mesh().resolution(5));
    let ice = kit.mats.add(ice());
    for i in 0..22 {
        let k = i as f32;
        let a = k * 2.4;
        let far = 0.7 + (k / 22.0) * 1.5;
        let (x, z) = (a.cos() * far, a.sin() * far * 0.8 - 0.7);
        let behind = z < -1.0;
        let tall = if behind { 3.0 } else { 0.7 } + (i % 3) as f32 * 0.3;
        let deep = if behind { z - 0.9 } else { z + 0.3 };
        let at = seat.mul_transform(
            Transform::from_xyz(x * 1.25, tall / 2.0, deep)
                .with_rotation(Quat::from_rotation_z(a.cos() * -0.22))
                .with_scale(Vec3::new(1.0, tall, 1.0)),
        );
        kit.commands.spawn((
            Mesh3d(cone.clone()),
            MeshMaterial3d(ice.clone()),
            at,
            ChildOf(r),
        ));
    }
}
fn ice() -> StandardMaterial {
    StandardMaterial {
        base_color: ICE.with_alpha(0.86),
        emissive: LinearRgba::rgb(0.05, 0.12, 0.18),
        perceptual_roughness: 0.25,
        alpha_mode: AlphaMode::Blend,
        ..default()
    }
}
/// A mattress under the one who sleeps beside the throne.
fn bedding(kit: &mut Kit, base: Vec3, when: fn(&Story) -> bool) {
    let r = root(kit, base + Vec3::new(-6.4, 0.0, -2.6), 0.7, 1.0, when);
    let mut put = |size, color, y, z| block(kit, r, size, color, Transform::from_xyz(0.0, y, z));
    put(Vec3::new(1.7, 0.18, 2.6), BEAM, 0.09, -0.9);
    put(Vec3::new(1.5, 0.12, 2.4), SHEET, 0.2, -0.9);
    put(Vec3::new(0.9, 0.16, 0.45), Color::WHITE, 0.3, -1.8);
}

/// Far behind the towers: stars, and the crack that runs through them.
fn stars(kit: &mut Kit) {
    let r = root(kit, BRIDGE, 0.0, 1.0, |s| s.sky_cracks());
    let far =
        Transform::from_xyz(-46.0, 0.0, -46.0).with_rotation(Quat::from_rotation_y(FRAC_PI_4));
    let star = kit.meshes.add(Sphere::new(0.16).mesh().uv(6, 4));
    let shine = kit.mats.add(StandardMaterial {
        base_color: Color::WHITE,
        emissive: LinearRgba::rgb(1.6, 1.6, 1.3),
        unlit: true,
        ..default()
    });
    for i in 0..220 {
        let k = i as f32;
        let x = (k * 0.618).fract() * 84.0 - 42.0;
        let y = 7.0 + (k * 0.382 + k * k * 0.013).fract() * 32.0;
        let size = 0.8 + (i % 4) as f32 * 0.35;
        kit.commands.spawn((
            Mesh3d(star.clone()),
            MeshMaterial3d(shine.clone()),
            far.mul_transform(Transform::from_xyz(x, y, 0.0).with_scale(Vec3::splat(size))),
            ChildOf(r),
        ));
    }
    let bends = [
        (-13.0, 25.0),
        (-9.0, 21.5),
        (-6.5, 22.5),
        (-2.5, 17.5),
        (0.0, 18.5),
        (3.0, 14.0),
        (8.0, 11.5),
    ];
    for pair in bends.windows(2) {
        let (a, b) = (Vec2::from(pair[0]), Vec2::from(pair[1]));
        let (mid, way) = ((a + b) / 2.0, b - a);
        let at = far.mul_transform(
            Transform::from_xyz(mid.x, mid.y, 0.4)
                .with_rotation(Quat::from_rotation_z(way.y.atan2(way.x))),
        );
        // Black, with a pale rim, or nobody would see it at night.
        for (wide, near, color) in [(0.62, 0.0, RIM), (0.36, 0.1, Color::BLACK)] {
            let mesh = kit
                .meshes
                .add(Cuboid::new(way.length() + wide * 0.6, wide, 0.1));
            let mat = kit.mats.add(StandardMaterial {
                base_color: color,
                unlit: true,
                ..default()
            });
            let at = at.mul_transform(Transform::from_xyz(0.0, 0.0, near));
            kit.commands
                .spawn((Mesh3d(mesh), MeshMaterial3d(mat), at, ChildOf(r)));
        }
    }
}

/// Ice on the frost king; it falls off while he is bare.
#[derive(Component)]
pub struct Shell;
pub fn freeze(
    mut commands: Commands,
    game: Res<Game>,
    foes: Query<Entity, Added<EnemyMarker>>,
    mut shells: Query<&mut Visibility, With<Shell>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
) {
    let g = &game.0;
    if g.story.fight() != Some(Fight::Frost) {
        return;
    }
    let Some(b) = &g.battle else { return };
    for foe in &foes {
        let ice = mats.add(ice());
        let mut paint = |color: Color| {
            mats.add(StandardMaterial {
                base_color: color,
                perceptual_roughness: 0.6,
                ..default()
            })
        };
        let stone = paint(Color::srgb(0.78, 0.86, 0.93));
        let deep = paint(Color::srgb(0.46, 0.66, 0.86));
        let gold = paint(Color::srgb(0.85, 0.68, 0.30));
        let dark = paint(Color::srgb(0.10, 0.14, 0.28));
        let mut cube = |x, y, z| meshes.add(Cuboid::new(x, y, z));
        // The throne itself: legs to walk on, a back with eyes in it, arms
        // that end in hands.
        let mut parts = vec![
            (
                cube(1.7, 0.4, 1.3),
                stone.clone(),
                Vec3::new(0.0, 0.95, 0.0),
            ),
            (
                cube(1.3, 0.14, 1.0),
                deep.clone(),
                Vec3::new(0.0, 1.2, 0.05),
            ),
            (
                cube(1.7, 2.2, 0.34),
                stone.clone(),
                Vec3::new(0.0, 2.1, -0.5),
            ),
            (
                cube(1.15, 0.12, 0.1),
                dark.clone(),
                Vec3::new(0.0, 1.85, -0.31),
            ),
        ];
        let (leg, arm) = (cube(0.34, 0.8, 0.34), cube(0.3, 0.3, 1.2));
        let (hand, eye) = (cube(0.46, 0.4, 0.46), cube(0.24, 0.36, 0.1));
        for x in [-1.0, 1.0] {
            for z in [-0.42, 0.42] {
                parts.push((leg.clone(), deep.clone(), Vec3::new(x * 0.62, 0.4, z)));
            }
            parts.push((arm.clone(), stone.clone(), Vec3::new(x * 1.0, 1.55, 0.2)));
            parts.push((hand.clone(), deep.clone(), Vec3::new(x * 1.0, 1.55, 0.95)));
            parts.push((eye.clone(), dark.clone(), Vec3::new(x * 0.38, 2.4, -0.31)));
        }
        let band = cube(1.5, 0.2, 0.4);
        parts.push((band, gold.clone(), Vec3::new(0.0, 3.28, -0.5)));
        let spike = meshes.add(Cone::new(0.16, 0.5).mesh().resolution(5));
        for i in 0..5 {
            let at = Vec3::new(i as f32 * 0.32 - 0.64, 3.6, -0.5);
            parts.push((spike.clone(), gold.clone(), at));
        }
        let cone = meshes.add(Cone::new(0.2, 1.0).mesh().resolution(5));
        commands.entity(foe).with_children(|f| {
            for (mesh, mat, at) in parts {
                f.spawn((
                    Mesh3d(mesh),
                    MeshMaterial3d(mat),
                    Transform::from_translation(at),
                ));
            }
            for i in 0..14 {
                let a = i as f32 * TAU / 14.0;
                let tall = 0.9 + (i % 3) as f32 * 0.55;
                f.spawn((
                    Mesh3d(cone.clone()),
                    MeshMaterial3d(ice.clone()),
                    Transform::from_xyz(a.cos() * 1.25, tall / 2.0, a.sin() * 1.1)
                        .with_scale(Vec3::new(1.2, tall, 1.2)),
                    Shell,
                ));
            }
        });
    }
    for mut visible in &mut shells {
        visible.set_if_neq(if b.bare() {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
    }
}
