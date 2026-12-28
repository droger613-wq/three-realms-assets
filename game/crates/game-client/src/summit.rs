//! What the seventh chapter puts into the world: a mountain top above the
//! clouds with the camps of both sides, a broken pillar, things that fell from
//! a crack in the sky, the door it turns into, and the white shape.
use crate::{
    capital::{light, Paint},
    fair::{block, child, root, BEAM, PLANK},
    lane::EnemyMarker,
    scene::{origin, Kit},
    Game,
};
use bevy::{light::NotShadowCaster, prelude::*};
use game_core::story::{Fight, Ground, Sky, Story, FALLEN};
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, TAU};

pub const SUMMIT: Vec3 = Vec3::new(1600.0, 0.0, 1600.0);
/// How high somebody stands who looks out of the door.
pub const DOORSTEP: f32 = 2.35;
/// Too dark to tell what it once was.
pub const FORGOTTEN: Paint = Paint(Color::srgb(0.16, 0.14, 0.22));
const LANTERN: &str = "models/props/wooden_lantern.glb";
const STONE: Color = Color::srgb(0.62, 0.61, 0.64);
const OLD: Color = Color::srgb(0.80, 0.78, 0.74);
const CLOUD: Color = Color::srgb(0.95, 0.96, 0.99);
const RED: Color = Color::srgb(0.80, 0.33, 0.26);
const VIOLET: Color = Color::srgb(0.40, 0.30, 0.56);
const RIM: Color = Color::srgb(0.80, 0.76, 1.0);
/// What is behind the crack.
const NOTHING: Color = Color::srgb(0.03, 0.02, 0.07);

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
    mountain(&mut kit);
    camps(&mut kit);
    fallen(&mut kit);
    crack(&mut kit);
}
fn here(s: &Story) -> bool {
    s.ground() == Ground::Summit
}
fn put(kit: &mut Kit, of: Entity, mesh: &Handle<Mesh>, color: Color, at: Transform) {
    let mat = kit.mat(color);
    kit.commands
        .spawn((Mesh3d(mesh.clone()), MeshMaterial3d(mat), at, ChildOf(of)));
}

/// Bare rock with clouds all around, and what is left of the great scale.
fn mountain(kit: &mut Kit) {
    let r = root(kit, SUMMIT, 0.0, 1.0, here);
    let rock = kit
        .meshes
        .add(Cylinder::new(12.5, 0.1).mesh().resolution(18));
    put(kit, r, &rock, STONE, Transform::from_xyz(0.0, -0.05, 0.0));
    let sea = kit
        .meshes
        .add(Cylinder::new(260.0, 0.1).mesh().resolution(24));
    put(kit, r, &sea, CLOUD, Transform::from_xyz(0.0, -0.09, 0.0));
    let puff = kit.meshes.add(Sphere::new(1.0).mesh().ico(1).unwrap());
    let white = kit.mat(CLOUD);
    for i in 0..64 {
        let k = i as f32;
        let (a, far) = (k * 2.4, 14.2 + (k * 0.37).fract() * 13.0);
        let size = 1.3 + (k * 0.61).fract() * 1.5;
        // Further down in front, or they would hide the hero.
        let front = (a.cos() + a.sin()).max(0.0);
        let far = far + front * 3.5;
        let at = Transform::from_xyz(a.cos() * far, 0.1 - front * 0.5, a.sin() * far)
            .with_scale(Vec3::new(size * 1.6, size * 0.7, size * 1.2));
        kit.commands.spawn((
            Mesh3d(puff.clone()),
            MeshMaterial3d(white.clone()),
            at,
            ChildOf(r),
        ));
    }
    let boulder = kit.meshes.add(Sphere::new(1.0).mesh().ico(0).unwrap());
    for i in 0..14 {
        let a = i as f32 * TAU / 14.0 + 0.2;
        let size = 0.6 + (i % 4) as f32 * 0.22;
        let at = Transform::from_xyz(a.cos() * 11.6, 0.2, a.sin() * 11.6)
            .with_scale(Vec3::new(size, size * 0.8, size))
            .with_rotation(Quat::from_rotation_y(a * 3.0));
        put(kit, r, &boulder, STONE.darker((i % 3) as f32 * 0.05), at);
    }
    // The pillar: steps, a shaft, and a top that broke off long ago.
    let (x, z) = Story::PILLAR;
    let round = kit
        .meshes
        .add(Cylinder::new(1.0, 1.0).mesh().resolution(12));
    for (wide, tall, y, dark) in [
        (1.7, 0.24, 0.12, 0.10),
        (1.35, 0.24, 0.36, 0.05),
        (0.95, 1.7, 1.33, 0.0),
    ] {
        let at = Transform::from_xyz(x, y, z).with_scale(Vec3::new(wide, tall, wide));
        put(kit, r, &round, OLD.darker(dark), at);
    }
    for i in 0..5 {
        let a = i as f32 * TAU / 5.0;
        let at = Transform::from_xyz(x + a.cos() * 0.6, 2.2, z + a.sin() * 0.6)
            .with_scale(Vec3::splat(0.26 + (i % 2) as f32 * 0.12));
        put(kit, r, &boulder, OLD.darker(0.04), at);
    }
    let lying = Transform::from_xyz(x - 3.6, 0.7, z + 1.8)
        .with_scale(Vec3::new(0.8, 2.6, 0.8))
        .with_rotation(Quat::from_rotation_y(0.5) * Quat::from_rotation_x(FRAC_PI_2));
    put(kit, r, &round, OLD.darker(0.08), lying);
}

/// Pointed tents: pale ones on the left, dark ones on the right.
fn camps(kit: &mut Kit) {
    let r = root(kit, SUMMIT, 0.0, 1.0, here);
    let tent = kit.meshes.add(Cone::new(1.5, 2.3).mesh().resolution(5));
    let door = kit.meshes.add(Cone::new(0.62, 1.4).mesh().resolution(3));
    let pale = Color::srgb(0.95, 0.92, 0.84);
    let dark = Color::srgb(0.30, 0.26, 0.36);
    let spots = [(-9.9, -0.8), (-9.6, 3.0), (-8.6, 7.0), (-5.2, 9.2)];
    for (i, (x, z)) in spots.into_iter().enumerate() {
        let turn = Quat::from_rotation_y(i as f32 * 0.7);
        // The other side is the same place, seen in a mirror.
        for (x, z, cloth, flap, top) in [(x, z, pale, RED, RED), (z, x, dark, VIOLET, VIOLET)] {
            let at = Transform::from_xyz(x, 1.15, z).with_rotation(turn);
            put(kit, r, &tent, cloth, at);
            let out = Vec3::new(-x, 0.0, -z).normalize();
            let entry = Transform::from_translation(Vec3::new(x, 0.66, z) + out * 0.62)
                .with_rotation(Quat::from_rotation_y(out.x.atan2(out.z)));
            put(kit, r, &door, flap.darker(0.08), entry);
            let pole = Transform::from_xyz(x, 2.6, z);
            block(kit, r, Vec3::new(0.08, 0.9, 0.08), BEAM, pole);
            let flag = Transform::from_xyz(x + 0.3, 2.85, z);
            block(kit, r, Vec3::new(0.55, 0.32, 0.05), top, flag);
        }
    }
    // Both great flags beside the pillar, blown together.
    for (x, z, cloth, lean) in [(-7.4, -3.2, RED, 0.10), (-3.2, -7.4, VIOLET, -0.10)] {
        let pole = Transform::from_xyz(x, 2.2, z);
        block(kit, r, Vec3::new(0.14, 4.4, 0.14), BEAM, pole);
        for i in 0..4 {
            let k = i as f32;
            let at = Transform::from_xyz(x + 0.35 + k * 0.3, 3.75 - k * 0.05, z - 0.35 - k * 0.3)
                .with_rotation(
                    Quat::from_rotation_y(FRAC_PI_4 + (k * 1.7).sin() * 0.3)
                        * Quat::from_rotation_z(lean),
                );
            block(kit, r, Vec3::new(0.46, 1.05, 0.06), cloth, at);
        }
    }
    // Logs in the middle, which burn when it gets dark.
    let lit = root(kit, SUMMIT, 0.0, 1.0, |s| here(s) && s.sky() != Sky::Day);
    for i in 0..5 {
        let a = i as f32 * TAU / 5.0;
        let log = Transform::from_xyz(-0.6 + a.cos() * 0.3, 0.18, -0.6 + a.sin() * 0.3)
            .with_rotation(Quat::from_rotation_y(-a) * Quat::from_rotation_z(0.5));
        block(kit, r, Vec3::new(0.85, 0.17, 0.17), BEAM, log);
    }
    let flame = Cone::new(0.34, 1.0).mesh().resolution(6).build();
    let mid = Transform::from_xyz(-0.6, 0.72, -0.6);
    light(kit, lit, flame.clone(), mid);
    for (x, z) in [(0.22, 0.1), (-0.2, 0.16)] {
        let at = Transform::from_xyz(-0.6 + x, 0.55, -0.6 + z).with_scale(Vec3::splat(0.6));
        light(kit, lit, flame.clone(), at);
    }
    kit.commands.spawn((
        PointLight {
            color: Color::srgb(1.0, 0.66, 0.34),
            intensity: 900_000.0,
            range: 15.0,
            ..default()
        },
        Transform::from_xyz(-0.6, 2.6, -0.6),
        ChildOf(lit),
    ));
    // The first light hangs wherever the player put it.
    let lamps: [(f32, f32, fn(&Story) -> bool); 3] = [
        (-6.0, 5.6, |s| hung(s, 0)),
        (5.6, -6.0, |s| hung(s, 1)),
        (-3.6, -3.6, |s| hung(s, 2)),
    ];
    for (x, z, when) in lamps {
        let l = root(kit, SUMMIT, 0.0, 1.0, when);
        child(kit, l, LANTERN, Vec3::new(x, 0.0, z), 1.5, Quat::IDENTITY);
    }
    // The table from the middle of the bridge.
    let t = root(kit, SUMMIT, 0.0, 1.0, |s| {
        here(s) && s.part == 7 && s.picked("road6", 2)
    });
    let top = Transform::from_xyz(-3.0, 0.8, -1.6).with_rotation(Quat::from_rotation_y(FRAC_PI_4));
    block(kit, t, Vec3::new(2.6, 0.14, 1.0), PLANK, top);
    for x in [-1.0, 1.0] {
        let leg = top.mul_transform(Transform::from_xyz(x, -0.4, 0.0));
        block(kit, t, Vec3::new(0.18, 0.75, 0.8), BEAM, leg);
    }
}
fn hung(s: &Story, option: u8) -> bool {
    here(s) && s.since("fall7") && s.picked("lamp7", option)
}

/// Dark lumps; once somebody says their name they are small and bright.
fn fallen(kit: &mut Kit) {
    let lump = kit.meshes.add(Sphere::new(0.5).mesh().ico(1).unwrap());
    let whens: [[fn(&Story) -> bool; 2]; 3] = [
        [|s| here(s) && s.unnamed(0), |s| found(s, 0)],
        [|s| here(s) && s.unnamed(1), |s| found(s, 1)],
        [|s| here(s) && s.unnamed(2), |s| found(s, 2)],
    ];
    for ((x, z), [dark, bright]) in FALLEN.into_iter().zip(whens) {
        let at = SUMMIT + Vec3::new(x, 0.0, z);
        let r = root(kit, at, 0.0, 1.0, dark);
        for (dx, y, dz, size) in [
            (0.0, 0.42, 0.0, 1.0),
            (0.38, 0.28, 0.1, 0.62),
            (-0.3, 0.26, 0.3, 0.55),
            (0.02, 0.86, 0.0, 0.5),
        ] {
            let at = Transform::from_xyz(dx, y, dz).with_scale(Vec3::splat(size));
            put(kit, r, &lump, FORGOTTEN.0, at);
        }
        let r = root(kit, at, 0.0, 1.0, bright);
        let glow = Transform::from_xyz(0.0, 0.5, 0.0);
        light(kit, r, Sphere::new(0.2).mesh().ico(1).unwrap(), glow);
    }
}
fn found(s: &Story, which: usize) -> bool {
    here(s) && !s.unnamed(which) && s.since("find71") && !s.since("dusk7")
}

/// A line in the sky behind the pillar, a gap, and in the end a door.
fn crack(kit: &mut Kit) {
    let line = root(kit, SUMMIT, 0.0, 1.0, |s| matches!(s.crack(), Some(0 | 1)));
    let wide = root(kit, SUMMIT, 0.0, 1.0, |s| s.crack() == Some(1));
    let door = root(kit, SUMMIT, 0.0, 1.0, |s| s.crack() == Some(2));
    let far = Transform::from_xyz(-8.0, 0.0, -8.0).with_rotation(Quat::from_rotation_y(FRAC_PI_4));
    let bends = [
        (-2.2, 12.6),
        (-0.9, 10.6),
        (-1.3, 9.3),
        (0.5, 7.4),
        (0.1, 6.2),
        (0.9, 4.6),
    ];
    let mut flat = |of, color: Color, size: Vec2, at: Transform| {
        let mesh = kit.meshes.add(Cuboid::new(size.x, size.y, 0.05));
        let mat = kit.mats.add(StandardMaterial {
            base_color: color,
            unlit: true,
            fog_enabled: false,
            ..default()
        });
        let at = far.mul_transform(at);
        kit.commands.spawn((
            Mesh3d(mesh),
            MeshMaterial3d(mat),
            at,
            ChildOf(of),
            NotShadowCaster,
        ));
    };
    for (of, more, deep) in [(line, 0.0, 0.0), (wide, 0.75, 0.2)] {
        for pair in bends.windows(2) {
            let (a, b) = (Vec2::from(pair[0]), Vec2::from(pair[1]));
            let (mid, way) = ((a + b) / 2.0, b - a);
            let turn = Quat::from_rotation_z(way.y.atan2(way.x));
            for (thick, near, color) in [(0.46, 0.0, RIM), (0.24, 0.1, NOTHING)] {
                let thick = thick + more;
                let size = Vec2::new(way.length() + thick * 0.6, thick);
                let at = Transform::from_xyz(mid.x, mid.y, near + deep).with_rotation(turn);
                flat(of, color, size, at);
            }
        }
    }
    // An arch made of steps, taller than anyone needs.
    for (grow, near, color) in [(0.22, 0.0, RIM), (0.0, 0.1, NOTHING)] {
        for (half, top) in [(1.75, 7.2), (1.4, 7.9), (0.95, 8.4), (0.45, 8.7)] {
            let low = 1.6 - grow;
            let size = Vec2::new((half + grow) * 2.0, top + grow - low);
            let at = Transform::from_xyz(0.0, low + size.y / 2.0, near);
            flat(door, color, size, at);
        }
    }
}

/// The last to see the hero off: the dragon carries them up to the door.
pub fn take_off(
    game: Res<Game>,
    time: Res<Time>,
    mut hero: Single<&mut Transform, With<crate::scene::PlayerMarker>>,
    mut young: Query<
        &mut Transform,
        (
            With<crate::fair::Young>,
            Without<crate::scene::PlayerMarker>,
        ),
    >,
) {
    let g = &game.0;
    let Ok(mut dragon) = young.single_mut() else {
        return;
    };
    if !g.story.takes_off() || g.harvest.is_some() || g.battle.is_some() {
        return;
    }
    let sway = (time.elapsed_secs() * 1.6).sin() * 0.12;
    let up = origin(g) + Vec3::new(1.4, 0.75 + sway, 1.4);
    // Looking at everyone who stayed below, over the left shoulder.
    let turn = Quat::from_rotation_y(-0.5);
    dragon.translation = up;
    dragon.rotation = turn;
    hero.translation = up + turn * Vec3::new(0.0, 1.62, -0.25);
    hero.rotation = turn;
}

/// Puts the white shape together: dark lumps, and a large blank front.
pub fn stick_together(
    mut commands: Commands,
    game: Res<Game>,
    foes: Query<Entity, Added<EnemyMarker>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
) {
    if game.0.story.fight() != Some(Fight::Blank) {
        return;
    }
    for foe in &foes {
        let mut paint = |color: Color| {
            mats.add(StandardMaterial {
                base_color: color,
                perceptual_roughness: 0.8,
                ..default()
            })
        };
        let dark = paint(FORGOTTEN.0);
        let white = paint(Color::srgb(0.96, 0.96, 0.98));
        let gold = paint(Color::srgb(0.85, 0.68, 0.30));
        let red = paint(RED);
        let blue = paint(Color::srgb(0.38, 0.60, 0.82));
        let lump = meshes.add(Sphere::new(1.0).mesh().ico(1).unwrap());
        let button = meshes.add(Cylinder::new(0.17, 0.1).mesh().resolution(10));
        let bar = meshes.add(Cuboid::new(0.12, 0.62, 0.1));
        let bit = meshes.add(Cuboid::new(0.26, 0.12, 0.1));
        let ring = meshes.add(Torus::new(0.1, 0.2));
        let sock = meshes.add(Cuboid::new(0.26, 0.6, 0.2));
        let face = Quat::from_rotation_x(FRAC_PI_2);
        let mut parts = vec![];
        for (x, y, z, size) in [
            (0.0, 1.0, -0.2, 1.25),
            (0.75, 0.7, 0.0, 0.8),
            (-0.8, 0.75, 0.0, 0.85),
            (0.25, 2.1, -0.25, 1.0),
            (-0.55, 1.9, -0.2, 0.85),
            (0.75, 1.75, -0.2, 0.7),
            (-0.1, 2.95, -0.2, 0.72),
            (0.45, 0.35, 0.6, 0.5),
            (-0.5, 0.35, 0.6, 0.5),
        ] {
            let at = Transform::from_xyz(x, y, z).with_scale(Vec3::splat(size));
            parts.push((lump.clone(), dark.clone(), at));
        }
        // No eyes, no mouth, nothing.
        let front = Transform::from_xyz(0.0, 1.85, 0.55).with_scale(Vec3::new(0.92, 1.2, 0.42));
        parts.push((lump.clone(), white, front));
        for (x, y, z, paint) in [
            (1.05, 1.15, 0.78, &red),
            (-1.15, 1.2, 0.72, &blue),
            (0.62, 0.55, 1.08, &gold),
        ] {
            let at = Transform::from_xyz(x, y, z).with_rotation(face);
            parts.push((button.clone(), paint.clone(), at));
        }
        // A key, and one sock.
        parts.push((bar, gold.clone(), Transform::from_xyz(-0.62, 0.42, 1.12)));
        parts.push((bit, gold.clone(), Transform::from_xyz(-0.52, 0.2, 1.12)));
        let loops = Transform::from_xyz(-0.62, 0.84, 1.1).with_rotation(face);
        parts.push((ring, gold, loops));
        let hang = Transform::from_xyz(0.98, 2.1, 0.42).with_rotation(Quat::from_rotation_z(0.3));
        parts.push((sock, red, hang));
        commands.entity(foe).with_children(|f| {
            for (mesh, mat, at) in parts {
                // What is not there should be seen: half turned to the player.
                let turned = Transform::from_rotation(Quat::from_rotation_y(0.65));
                f.spawn((Mesh3d(mesh), MeshMaterial3d(mat), turned * at));
            }
        });
    }
}
