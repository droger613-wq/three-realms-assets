//! What the fourth chapter puts into the world: the hall with its two rows of
//! chairs, the small room somebody lived in, the round door at the bottom, and
//! the two figures who are made of more than one model.
use crate::{
    capital::Paint,
    fair::{block, child, root, BEAM, PLANK},
    scene::Kit,
};
use bevy::prelude::*;
use game_core::{
    story::{Ground, NOTICES},
    world::Village,
};
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4};

pub const HALL: Vec3 = Vec3::new(1200.0, 0.0, 0.0);
pub const ROOM: Vec3 = Vec3::new(1200.0, 0.0, 400.0);
pub const DEEP: Vec3 = Vec3::new(1200.0, 0.0, -400.0);
const WALL: &str = "models/dungeon/wall.glb";
const PILLAR: &str = "models/dungeon/pillar.glb";
const TORCH: &str = "models/dungeon/torch_mounted.glb";
const RUBBLE: &str = "models/dungeon/rubble_half.glb";
const LANTERN: &str = "models/props/wooden_lantern.glb";
const BENCH: &str = "models/props/prop_stone_bench.glb";
const BED: &str = "models/props/prop_room_bed.glb";
const TABLE: &str = "models/props/prop_room_low_table.glb";
const SHELF: &str = "models/props/prop_room_bookshelf.glb";
const UMBRELLA_OPEN: &str = "models/props/prop_umbrella_old_open.glb";
const DARK: Color = Color::srgb(0.20, 0.19, 0.25);
const FLOOR: Color = Color::srgb(0.43, 0.41, 0.47);
const STONE: Color = Color::srgb(0.55, 0.54, 0.60);
const PAPER: Color = Color::srgb(0.93, 0.87, 0.62);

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
    hall(&mut kit);
    room(&mut kit);
    deep(&mut kit);
}

fn flat(x: f32, z: f32) -> Vec3 {
    Vec3::new(x, 0.0, z)
}
/// Dark all around, and a floor of its own in the middle.
fn floor(kit: &mut Kit, base: Vec3, half: f32, color: Color) {
    for (size, color, y) in [(220.0, DARK, -0.02), (half * 2.0, color, 0.0)] {
        let mesh = kit.meshes.add(Plane3d::default().mesh().size(size, size));
        let mat = kit.mat(color);
        kit.commands.spawn((
            Mesh3d(mesh),
            MeshMaterial3d(mat),
            Transform::from_translation(base + Vec3::Y * y),
        ));
    }
}
/// Walls on the two far sides only, so that the camera can see in.
fn walls(kit: &mut Kit, base: Vec3, at: f32, size: f32, count: i32) {
    for i in 0..count {
        let along = -at + (i as f32 * 4.0 + 2.0) * size;
        kit.model(WALL, base + flat(along, -at), size, 0.0);
        kit.model(WALL, base + flat(-at, along), size, FRAC_PI_2);
        if i % 2 == 0 {
            let high = Vec3::Y * 2.2 * size;
            let near = 0.5 * size;
            kit.model(TORCH, base + flat(along, near - at) + high, size, 0.0);
            kit.model(TORCH, base + flat(near - at, along) + high, size, FRAC_PI_2);
        }
    }
}

fn hall(kit: &mut Kit) {
    floor(kit, HALL, 12.0, FLOOR);
    walls(kit, HALL, 12.0, 1.0, 6);
    for (x, z) in [(-11.2, -11.2), (-11.2, 11.2), (11.2, -11.2)] {
        kit.model(PILLAR, HALL + flat(x, z), 1.0, 0.0);
    }
    for (x, z, turn) in [(9.6, -6.0, 0.6), (-6.4, 9.4, 2.4)] {
        kit.model(RUBBLE, HALL + flat(x, z), 0.45, turn);
    }
    let r = root(kit, HALL, 0.0, 1.0, |s| s.ground() == Ground::Hall);
    // Tiles lead from where the stairs come down to the small door.
    for i in 0..14 {
        let along = 8.6 - i as f32 * 1.25;
        let shade = STONE.darker((i % 3) as f32 * 0.03);
        let at =
            Transform::from_xyz(along, 0.01, along).with_rotation(Quat::from_rotation_y(FRAC_PI_4));
        block(kit, r, Vec3::new(1.5, 0.02, 1.0), shade, at);
    }
    // Two rows of seats that face each other: one for people, and one for
    // those who are not.
    let (sx, sz) = Village::SEAT;
    for (side, tall) in [(1.0, 1.0), (-1.0, 1.0)] {
        for (i, along) in [-3.4f32, -1.1, 1.2].into_iter().enumerate() {
            let x = sx + side * 3.2 + along * 0.72;
            let z = sz - side * 3.2 + along * 0.72;
            let size = if side < 0.0 {
                [1.25, 0.8, 1.05][i]
            } else {
                tall
            };
            child(
                kit,
                r,
                BENCH,
                flat(x, z),
                size,
                Quat::from_rotation_y(-FRAC_PI_4),
            );
            if side < 0.0 && i == 1 {
                let soft = Transform::from_xyz(x, 0.62, z)
                    .with_rotation(Quat::from_rotation_y(-FRAC_PI_4));
                block(
                    kit,
                    r,
                    Vec3::new(1.0, 0.14, 0.45),
                    Color::srgb(0.72, 0.30, 0.32),
                    soft,
                );
            }
        }
    }
    // The small chair between them, and the blank plate on it.
    let chair = |x: f32, y: f32, z: f32| {
        Transform::from_xyz(sx, 0.0, sz)
            .with_rotation(Quat::from_rotation_y(FRAC_PI_4))
            .mul_transform(Transform::from_xyz(x, y, z))
    };
    block(
        kit,
        r,
        Vec3::new(0.8, 0.12, 0.7),
        PLANK,
        chair(0.0, 0.5, 0.0),
    );
    block(
        kit,
        r,
        Vec3::new(0.8, 0.9, 0.1),
        PLANK,
        chair(0.0, 0.95, -0.33),
    );
    for (x, z) in [(-0.33, -0.28), (0.33, -0.28), (-0.33, 0.28), (0.33, 0.28)] {
        block(kit, r, Vec3::new(0.1, 0.5, 0.1), BEAM, chair(x, 0.25, z));
    }
    let brass = Color::srgb(0.82, 0.66, 0.32);
    block(
        kit,
        r,
        Vec3::new(0.45, 0.05, 0.28),
        brass,
        chair(0.0, 0.59, 0.04),
    );
    // Carved on the walls: both sides pull one great pair of scales.
    mural(kit, r, Transform::from_xyz(-3.0, 2.0, -11.45));
    mural(
        kit,
        r,
        Transform::from_xyz(-11.45, 2.0, -3.0).with_rotation(Quat::from_rotation_y(FRAC_PI_2)),
    );
    // The small door at the back.
    let door = Transform::from_xyz(-9.2, 0.0, -9.2).with_rotation(Quat::from_rotation_y(FRAC_PI_4));
    let mut part = |size: Vec3, color, x: f32, y: f32, z: f32| {
        let at = door.mul_transform(Transform::from_xyz(x, y, z));
        block(kit, r, size, color, at);
    };
    part(Vec3::new(2.0, 2.7, 0.3), STONE, 0.0, 1.35, -0.1);
    part(Vec3::new(1.4, 2.3, 0.14), BEAM, 0.0, 1.15, 0.1);
    part(Vec3::new(0.14, 0.14, 0.14), brass, 0.45, 1.1, 0.22);
    part(Vec3::new(0.6, 0.4, 0.02), PAPER, -0.1, 1.6, 0.19);

    // Yellowed notices along the way down.
    for (x, z) in NOTICES {
        let post = Transform::from_xyz(x - 0.5, 0.0, z - 0.5)
            .with_rotation(Quat::from_rotation_y(FRAC_PI_4));
        let mut part = |size: Vec3, color, y: f32, z: f32| {
            let at = post.mul_transform(Transform::from_xyz(0.0, y, z));
            block(kit, r, size, color, at);
        };
        part(Vec3::new(1.15, 1.7, 0.24), STONE, 0.85, 0.0);
        part(Vec3::new(0.85, 0.65, 0.02), PAPER, 1.15, 0.14);
        for line in 0..3 {
            let y = 1.3 - line as f32 * 0.15;
            part(Vec3::new(0.6, 0.04, 0.01), BEAM, y, 0.156);
        }
    }
}
/// A carving in three colours: a beam, two pans, and those who hold them.
fn mural(kit: &mut Kit, of: Entity, at: Transform) {
    let mut put = |size: Vec3, color, x: f32, y: f32, z: f32| {
        block(
            kit,
            of,
            size,
            color,
            at.mul_transform(Transform::from_xyz(x, y, z)),
        );
    };
    put(Vec3::new(6.4, 3.0, 0.08), STONE.darker(0.08), 0.0, 0.0, 0.0);
    let line = Color::srgb(0.90, 0.80, 0.55);
    put(Vec3::new(3.6, 0.12, 0.06), line, 0.0, 0.8, 0.07);
    put(Vec3::new(0.12, 1.7, 0.06), line, 0.0, 0.0, 0.07);
    put(Vec3::new(1.1, 0.5, 0.06), BEAM, 0.0, -1.05, 0.07);
    for (side, color) in [
        (-1.0, Color::srgb(0.38, 0.58, 0.85)),
        (1.0, Color::srgb(0.60, 0.76, 0.40)),
    ] {
        put(Vec3::new(0.06, 0.7, 0.05), line, side * 1.8, 0.45, 0.07);
        put(Vec3::new(1.0, 0.14, 0.06), line, side * 1.8, 0.08, 0.07);
        put(Vec3::new(0.4, 0.7, 0.06), color, side * 2.7, -0.75, 0.07);
        put(Vec3::new(0.34, 0.34, 0.06), color, side * 2.7, -0.18, 0.07);
        put(Vec3::new(0.9, 0.08, 0.05), color, side * 2.2, -0.5, 0.07);
    }
}

fn room(kit: &mut Kit) {
    floor(kit, ROOM, 6.0, PLANK.darker(0.05));
    walls(kit, ROOM, 6.0, 0.75, 4);
    let r = root(kit, ROOM, 0.0, 1.0, |s| s.ground() == Ground::Room);
    for i in 0..11 {
        let at = Transform::from_xyz(0.0, 0.006, i as f32 * 1.1 - 5.5);
        block(kit, r, Vec3::new(12.0, 0.004, 0.04), BEAM, at);
    }
    let still = Quat::IDENTITY;
    child(kit, r, BED, flat(-4.4, -0.8), 1.2, still);
    child(kit, r, TABLE, flat(-2.2, -2.4), 1.2, still);
    child(kit, r, SHELF, flat(-2.6, -5.1), 1.15, still);
    child(kit, r, LANTERN, flat(-5.0, -4.9), 0.9, still);
    // A scrap of paper on the table, touched until it nearly tore.
    let note = Transform::from_xyz(-2.1, 0.73, -2.3).with_rotation(Quat::from_rotation_y(0.4));
    block(kit, r, Vec3::new(0.3, 0.02, 0.45), Color::WHITE, note);
    // Stars on the wall, every one crossed out but the last, half drawn.
    let chalk = Color::srgb(0.96, 0.93, 0.78);
    for i in 0..11 {
        let k = i as f32;
        let at = Vec3::new(
            0.0 + (i % 4) as f32 * 1.0,
            2.4 - (i / 4) as f32 * 0.55,
            -5.6,
        );
        let turns: &[f32] = if i == 10 { &[0.0] } else { &[0.0, 1.05, 2.1] };
        for turn in turns {
            let ray = Transform::from_translation(at)
                .with_rotation(Quat::from_rotation_z(turn + k * 0.1));
            block(kit, r, Vec3::new(0.32, 0.05, 0.03), chalk, ray);
        }
    }
    // The stand by the door is empty; wet steps lead out.
    let ring = kit
        .meshes
        .add(Cylinder::new(0.3, 0.45).mesh().resolution(9));
    let iron = kit.mat(Color::srgb(0.30, 0.30, 0.36));
    kit.commands.spawn((
        Mesh3d(ring),
        MeshMaterial3d(iron),
        Transform::from_xyz(2.6, 0.22, -5.1),
        ChildOf(r),
    ));
    for i in 0..6 {
        let k = i as f32;
        let at = Transform::from_xyz(2.6 + k * 0.45, 0.012, -4.5 + k * 0.55 + (k % 2.0) * 0.3)
            .with_rotation(Quat::from_rotation_y(0.7));
        block(
            kit,
            r,
            Vec3::new(0.18, 0.004, 0.32),
            Color::srgb(0.38, 0.30, 0.25),
            at,
        );
    }
}

fn deep(kit: &mut Kit) {
    floor(kit, DEEP, 10.0, FLOOR.darker(0.1));
    for (x, z) in [(-9.0, -2.0), (-2.0, -9.0), (-8.0, 5.0), (5.0, -8.0)] {
        kit.model(PILLAR, DEEP + flat(x, z), 0.9, x * 0.3);
    }
    for (x, z) in [(-6.6, 1.0), (1.0, -6.6)] {
        kit.model(LANTERN, DEEP + flat(x, z), 1.3, 0.0);
    }
    for (x, z, turn) in [(-8.4, -8.4, 0.9), (7.4, -4.0, 2.2), (-3.6, 7.8, 0.2)] {
        kit.model(RUBBLE, DEEP + flat(x, z), 0.55, turn);
    }
    let r = root(kit, DEEP, 0.0, 1.0, |s| s.ground() == Ground::Deep);
    let (x, z) = Village::WELL_DOOR;
    // A round door in a ring of stone, with a kitchen light behind it.
    let face = Transform::from_xyz(x, 0.0, z).with_rotation(Quat::from_rotation_y(FRAC_PI_4));
    for i in 0..16 {
        let a = i as f32 * std::f32::consts::TAU / 16.0;
        let at = face.mul_transform(
            Transform::from_xyz(a.cos() * 2.6, 2.8 + a.sin() * 2.6, 0.0)
                .with_rotation(Quat::from_rotation_z(a)),
        );
        block(
            kit,
            r,
            Vec3::new(0.6, 1.1, 0.8),
            STONE.darker((i % 3) as f32 * 0.04),
            at,
        );
    }
    let lamp = Color::srgb(1.0, 0.80, 0.42);
    let glow = kit.mats.add(StandardMaterial {
        base_color: lamp,
        emissive: lamp.to_linear() * 1.6,
        ..default()
    });
    let round = kit.meshes.add(Circle::new(2.35));
    let middle = face.mul_transform(Transform::from_xyz(0.0, 2.8, -0.2));
    kit.commands
        .spawn((Mesh3d(round), MeshMaterial3d(glow), middle, ChildOf(r)));
    // The two halves stand a finger apart: only a crack of light at first.
    let half = kit.meshes.add(CircularSegment::new(2.34, FRAC_PI_2));
    let slate = kit.mats.add(StandardMaterial {
        base_color: STONE.darker(0.14),
        perceptual_roughness: 0.95,
        ..default()
    });
    for side in [-1.0, 1.0] {
        let turn = Quat::from_rotation_z(-side * FRAC_PI_2);
        let leaf =
            face.mul_transform(Transform::from_xyz(side * 0.09, 2.8, -0.1).with_rotation(turn));
        kit.commands.spawn((
            Mesh3d(half.clone()),
            MeshMaterial3d(slate.clone()),
            leaf,
            ChildOf(r),
        ));
        let knob = face.mul_transform(Transform::from_xyz(side * 0.45, 2.6, 0.0));
        block(kit, r, Vec3::splat(0.22), PAPER, knob);
    }
}

/// Wears the shape of the hero, without the colours.
#[derive(Component)]
pub struct Shade;
/// Darkens whatever turns up under a [`Shade`], once its model has loaded.
pub fn darken(
    mut fresh: Query<(Entity, &mut MeshMaterial3d<StandardMaterial>), Added<Mesh3d>>,
    parents: Query<&ChildOf>,
    shades: Query<(), With<Shade>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
) {
    for (e, mut material) in &mut fresh {
        if !parents.iter_ancestors(e).any(|a| shades.contains(a)) {
            continue;
        }
        let Some(mut own) = mats.get(&material.0).cloned() else {
            continue;
        };
        let c = own.base_color.to_srgba();
        own.base_color = Color::srgb(c.red * 0.30, c.green * 0.22, c.blue * 0.50);
        own.emissive = LinearRgba::rgb(0.03, 0.01, 0.08);
        material.0 = mats.add(own);
    }
}
/// The umbrella that is carried by the one who has no name.
pub fn hold_umbrella(who: &mut EntityCommands, assets: &AssetServer, paint: Option<Paint>) {
    let scene = assets.load(format!("{UMBRELLA_OPEN}#Scene0"));
    who.with_children(|w| {
        let mut umbrella = w.spawn((
            WorldAssetRoot(scene),
            Transform::from_xyz(0.45, 1.5, 0.15).with_scale(Vec3::splat(1.5)),
        ));
        if let Some(paint) = paint {
            umbrella.insert(paint);
        }
    });
}
/// As blue as on the day it was made.
pub const MENDED: Paint = Paint(Color::srgb(0.30, 0.68, 1.0));
