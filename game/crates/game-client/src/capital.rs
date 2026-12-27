//! What the fifth chapter puts into the world: the river with its broken
//! bridge, the white square of the capital, the black hall of the demon
//! castle, and the great gate under both. Also the paint for those who are
//! not of flesh.
use crate::{
    fair::{block, child, root, BEAM, PLANK},
    scene::Kit,
};
use bevy::prelude::*;
use game_core::story::{Ground, Side, Story};
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, TAU};

pub const BRIDGE: Vec3 = Vec3::new(1600.0, 0.0, 0.0);
pub const CITY: Vec3 = Vec3::new(1600.0, 0.0, 400.0);
pub const CASTLE: Vec3 = Vec3::new(1600.0, 0.0, -400.0);
pub const GATE: Vec3 = Vec3::new(1600.0, 0.0, 800.0);
const WALL: &str = "models/dungeon/wall.glb";
const PILLAR: &str = "models/dungeon/pillar.glb";
const TORCH: &str = "models/dungeon/torch_mounted.glb";
const RUBBLE: &str = "models/dungeon/rubble_half.glb";
const BANNER: &str = "models/dungeon/banner_patternA_red.glb";
const BARREL: &str = "models/dungeon/barrel_large.glb";
const CRATES: &str = "models/dungeon/crates_stacked.glb";
const LANTERN: &str = "models/props/wooden_lantern.glb";
const BENCH: &str = "models/props/prop_stone_bench.glb";
const SHELF: &str = "models/props/prop_room_bookshelf.glb";
const STALL: &str = "models/buildings/market_stall.glb";
const STEW: &str = "models/products/hot_stew_pot.glb";
const BREAD: &str = "models/products/bread_loaf_basket.glb";
const WHITE_STONE: Color = Color::srgb(0.90, 0.88, 0.83);
const PAVING: Color = Color::srgb(0.74, 0.70, 0.62);
const BLACK_STONE: Color = Color::srgb(0.22, 0.20, 0.28);
const GLOW: Color = Color::srgb(1.0, 0.80, 0.42);
const WATER: Color = Color::srgb(0.35, 0.58, 0.78);
const GOLD: Color = Color::srgb(0.85, 0.68, 0.30);
const RED: Color = Color::srgb(0.72, 0.28, 0.26);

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
    bridge(&mut kit);
    city(&mut kit);
    castle(&mut kit);
    gate(&mut kit);
}

fn flat(x: f32, z: f32) -> Vec3 {
    Vec3::new(x, 0.0, z)
}
/// A flat sheet of one colour.
fn sheet(kit: &mut Kit, at: Vec3, x: f32, z: f32, color: Color) {
    let mesh = kit.meshes.add(Plane3d::default().mesh().size(x, z));
    let mat = kit.mat(color);
    kit.commands.spawn((
        Mesh3d(mesh),
        MeshMaterial3d(mat),
        Transform::from_translation(at),
    ));
}
/// Something that shines by itself.
pub fn light(kit: &mut Kit, of: Entity, mesh: Mesh, at: Transform) {
    let mesh = kit.meshes.add(mesh);
    let mat = kit.mats.add(StandardMaterial {
        base_color: GLOW,
        emissive: GLOW.to_linear() * 1.6,
        ..default()
    });
    kit.commands
        .spawn((Mesh3d(mesh), MeshMaterial3d(mat), at, ChildOf(of)));
}
/// A tower on the other bank.
fn tower(kit: &mut Kit, of: Entity, at: Vec3, tall: f32, stone: Color) {
    let body = Transform::from_translation(at + Vec3::Y * (tall / 2.0));
    block(kit, of, Vec3::new(2.6, tall, 2.6), stone, body);
    let cap = Transform::from_translation(at + Vec3::Y * (tall + 0.25));
    block(kit, of, Vec3::new(3.1, 0.5, 3.1), stone.darker(0.08), cap);
}
const TOWERS: [(f32, f32, f32); 3] = [(-26.0, -10.0, 7.0), (-25.0, -2.0, 9.5), (-27.0, 8.0, 6.0)];
/// A few windows in each of them: somebody is still up.
pub fn tower_lights(kit: &mut Kit, of: Entity) {
    for (x, z, tall) in TOWERS {
        for i in 0..3 {
            let y = tall * 0.35 + i as f32 * tall * 0.2;
            let at = flat(x, z) + Vec3::new(1.32, y, (i % 2) as f32 - 0.5);
            let window = Transform::from_translation(at);
            light(kit, of, Cuboid::new(0.06, 0.55, 0.35).into(), window);
        }
    }
}

fn bridge(kit: &mut Kit) {
    sheet(kit, BRIDGE, 80.0, 80.0, Color::srgb(0.52, 0.66, 0.40));
    // The river runs along the far side, and the other bank lies beyond it.
    sheet(kit, BRIDGE + Vec3::new(-15.5, 0.02, 0.0), 13.0, 80.0, WATER);
    sheet(
        kit,
        BRIDGE + Vec3::new(-31.0, 0.03, 0.0),
        18.0,
        80.0,
        Color::srgb(0.25, 0.22, 0.30),
    );
    sheet(kit, BRIDGE + Vec3::new(2.0, 0.01, 0.0), 16.0, 3.4, PAVING);
    let r = root(kit, BRIDGE, 0.0, 1.0, |s| s.ground() == Ground::Bridge);
    // Half a bridge from either bank; nothing in the middle.
    for (from, way) in [(-9.0, -1.0), (-22.0, 1.0)] {
        for i in 0..3 {
            let x = from + way * i as f32 * 1.5;
            let deck = Transform::from_xyz(x, 0.75 + i as f32 * 0.12, -1.6);
            block(kit, r, Vec3::new(1.5, 0.35, 3.0), WHITE_STONE, deck);
            for z in [-3.0, -0.2] {
                let rail = Transform::from_xyz(x, 1.25 + i as f32 * 0.12, z);
                block(kit, r, Vec3::new(1.5, 0.5, 0.22), PAVING, rail);
            }
            let leg = Transform::from_xyz(x, 0.3, -1.6);
            block(kit, r, Vec3::new(0.6, 0.6, 2.2), PAVING.darker(0.1), leg);
        }
    }
    // The white wall of the capital on this side, black towers on the other.
    for i in 0..5 {
        let x = -5.0 + i as f32 * 3.2;
        let at = Transform::from_xyz(x, 1.6, -10.6);
        block(kit, r, Vec3::new(3.2, 3.2, 0.9), WHITE_STONE, at);
        let tooth = Transform::from_xyz(x, 3.45, -10.6);
        block(kit, r, Vec3::new(1.3, 0.6, 0.9), WHITE_STONE, tooth);
    }
    for (x, z, tall) in TOWERS {
        tower(kit, r, flat(x, z), tall, BLACK_STONE);
    }
    // A street of lamps and two stalls: the night market. In the sixth chapter
    // nobody dares to light a lamp.
    let night = root(kit, BRIDGE, 0.0, 1.0, |s| {
        s.ground() == Ground::Bridge && s.part != 6
    });
    tower_lights(kit, night);
    child(
        kit,
        night,
        STALL,
        flat(-5.8, -4.6),
        1.0,
        Quat::from_rotation_y(0.8),
    );
    child(
        kit,
        night,
        STALL,
        flat(4.6, -7.0),
        0.9,
        Quat::from_rotation_y(-0.2),
    );
    for i in 0..6 {
        let x = -7.0 + i as f32 * 2.6;
        let post = Transform::from_xyz(x, 1.3, -7.8);
        block(kit, r, Vec3::new(0.12, 2.6, 0.12), BEAM, post);
        let lamp = Transform::from_xyz(x, 2.6, -7.8);
        light(kit, night, Sphere::new(0.26).mesh().into(), lamp);
    }
    child(
        kit,
        r,
        CRATES,
        flat(6.8, 1.0),
        0.7,
        Quat::from_rotation_y(0.5),
    );
    child(kit, r, BARREL, flat(-7.4, 4.4), 0.8, Quat::IDENTITY);
}

/// Walls on the two far sides, with torches and cloth.
fn walls(kit: &mut Kit, base: Vec3) {
    for i in 0..5 {
        let along = -10.0 + i as f32 * 4.0 + 2.0;
        kit.model(WALL, base + flat(along, -11.0), 1.0, 0.0);
        kit.model(WALL, base + flat(-11.0, along), 1.0, FRAC_PI_2);
        if i % 2 == 0 {
            let high = Vec3::Y * 2.2;
            kit.model(TORCH, base + flat(along, -10.5) + high, 1.0, 0.0);
            kit.model(TORCH, base + flat(-10.5, along) + high, 1.0, FRAC_PI_2);
        } else {
            let high = Vec3::Y * 0.4;
            kit.model(BANNER, base + flat(along, -10.4) + high, 1.0, 0.0);
            kit.model(BANNER, base + flat(-10.4, along) + high, 1.0, FRAC_PI_2);
        }
    }
}
/// The seat at the head of the hall: tall, cold and on a step.
fn throne(kit: &mut Kit, of: Entity, at: Vec3, stone: Color, cloth: Color) {
    let turn = Transform::from_translation(at).with_rotation(Quat::from_rotation_y(FRAC_PI_4));
    let mut part = |size: Vec3, color, x: f32, y: f32, z: f32| {
        let at = turn.mul_transform(Transform::from_xyz(x, y, z));
        block(kit, of, size, color, at);
    };
    part(Vec3::new(2.8, 0.3, 2.4), stone.darker(0.1), 0.0, 0.15, -0.6);
    part(Vec3::new(1.5, 0.7, 1.1), stone, 0.0, 0.65, -0.9);
    part(Vec3::new(1.2, 0.12, 0.9), cloth, 0.0, 1.06, -0.85);
    part(Vec3::new(1.6, 2.6, 0.3), stone, 0.0, 1.8, -1.5);
    for x in [-0.8, 0.8] {
        part(Vec3::new(0.24, 0.55, 1.1), stone, x, 1.2, -0.9);
        part(Vec3::new(0.34, 0.34, 0.34), GOLD, x, 3.25, -1.5);
    }
}
/// A long table with a cloth, seen from the side.
fn table(kit: &mut Kit, of: Entity, at: Vec3, long: f32) {
    let top = Transform::from_translation(at + Vec3::Y * 0.85);
    block(kit, of, Vec3::new(long, 0.14, 1.2), PLANK, top);
    let cloth = Transform::from_translation(at + Vec3::Y * 0.94);
    block(kit, of, Vec3::new(long * 0.9, 0.04, 0.5), RED, cloth);
    for x in [-long / 2.0 + 0.2, long / 2.0 - 0.2] {
        let leg = Transform::from_translation(at + Vec3::new(x, 0.4, 0.0));
        block(kit, of, Vec3::new(0.18, 0.8, 1.0), BEAM, leg);
    }
}

fn city(kit: &mut Kit) {
    sheet(kit, CITY, 80.0, 80.0, PAVING);
    walls(kit, CITY);
    for (x, z) in [(-10.2, -10.2), (-10.2, 9.4), (9.4, -10.2)] {
        kit.model(PILLAR, CITY + flat(x, z), 1.1, 0.0);
    }
    let r = root(kit, CITY, 0.0, 1.0, |s| s.ground() == Ground::City);
    // A carpet from the gate to the throne.
    for i in 0..12 {
        let along = 7.0 - i as f32 * 0.95;
        let at =
            Transform::from_xyz(along, 0.01, along).with_rotation(Quat::from_rotation_y(FRAC_PI_4));
        block(
            kit,
            r,
            Vec3::new(1.8, 0.02, 1.4),
            RED.darker((i % 2) as f32 * 0.04),
            at,
        );
    }
    throne(kit, r, flat(-4.6, -4.6), WHITE_STONE, RED);
    // The academy and the long table, or the shelves and offerings of the temple.
    for (x, z, turn) in [
        (-9.6, -3.0, FRAC_PI_2),
        (-9.6, 0.4, FRAC_PI_2),
        (-3.0, -9.6, 0.0),
    ] {
        child(kit, r, SHELF, flat(x, z), 1.4, Quat::from_rotation_y(turn));
    }
    let human = root(kit, CITY, 0.0, 1.0, |s| in_city(s, Side::Human));
    table(kit, human, flat(2.0, -7.6), 9.0);
    child(
        kit,
        human,
        STEW,
        flat(2.0, -7.6) + Vec3::Y * 0.95,
        0.5,
        Quat::IDENTITY,
    );
    let god = root(kit, CITY, 0.0, 1.0, |s| in_city(s, Side::God));
    table(kit, god, flat(2.0, -7.6), 7.0);
    for i in 0..5 {
        for level in 0..2 - i % 2 {
            let at = flat(-0.5 + i as f32 * 1.3, -7.6) + Vec3::Y * (0.95 + level as f32 * 0.45);
            child(kit, god, BREAD, at, 0.6, Quat::from_rotation_y(i as f32));
        }
    }
    child(
        kit,
        r,
        BENCH,
        flat(-7.4, 5.0),
        1.0,
        Quat::from_rotation_y(FRAC_PI_4),
    );
    child(kit, r, LANTERN, flat(6.0, -8.6), 1.1, Quat::IDENTITY);
}
fn in_city(s: &Story, side: Side) -> bool {
    s.ground() == Ground::City && s.side() == side
}

fn castle(kit: &mut Kit) {
    sheet(kit, CASTLE, 80.0, 80.0, BLACK_STONE.lighter(0.06));
    walls(kit, CASTLE);
    for (x, z) in [(-10.2, -10.2), (-10.2, 9.4), (9.4, -10.2)] {
        kit.model(PILLAR, CASTLE + flat(x, z), 1.1, 0.0);
    }
    let r = root(kit, CASTLE, 0.0, 1.0, |s| s.ground() == Ground::Castle);
    throne(
        kit,
        r,
        flat(-4.6, -4.6),
        BLACK_STONE,
        Color::srgb(0.46, 0.30, 0.55),
    );
    // The kitchen corner: tables, pots and barrels.
    table(kit, r, flat(-7.0, 4.4), 4.0);
    table(kit, r, flat(1.6, -8.0), 6.0);
    for (x, z) in [(-7.8, 4.4), (-6.2, 4.4), (0.0, -8.0), (2.8, -8.0)] {
        child(
            kit,
            r,
            STEW,
            flat(x, z) + Vec3::Y * 0.95,
            0.55,
            Quat::IDENTITY,
        );
    }
    for (x, z) in [(-9.4, 6.6), (-9.4, 7.8), (6.4, -9.4)] {
        child(kit, r, BARREL, flat(x, z), 0.8, Quat::IDENTITY);
    }
    child(
        kit,
        r,
        CRATES,
        flat(-8.6, -1.0),
        0.8,
        Quat::from_rotation_y(0.4),
    );
    // The small wooden chair of the contest.
    let chair = |x: f32, y: f32, z: f32| Transform::from_xyz(3.6 + x, y, -1.8 + z);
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
}

fn gate(kit: &mut Kit) {
    sheet(kit, GATE, 80.0, 80.0, BLACK_STONE);
    sheet(
        kit,
        GATE + Vec3::Y * 0.01,
        19.0,
        19.0,
        Color::srgb(0.42, 0.40, 0.46),
    );
    for (x, z) in [(-9.0, 2.0), (2.0, -9.0), (-8.0, 7.0), (7.0, -8.0)] {
        kit.model(PILLAR, GATE + flat(x, z), 1.0, x * 0.3);
    }
    for (x, z, turn) in [(-9.4, -9.4, 0.9), (7.6, -4.4, 2.2), (-4.4, 8.0, 0.2)] {
        kit.model(RUBBLE, GATE + flat(x, z), 0.55, turn);
    }
    let r = root(kit, GATE, 0.0, 1.0, |s| s.ground() == Ground::Gate);
    // Half of a huge round door; the wall beside it hides the other half.
    let face = Transform::from_xyz(-5.0, 0.0, -5.0).with_rotation(Quat::from_rotation_y(FRAC_PI_4));
    for i in 0..=12 {
        let a = FRAC_PI_2 + i as f32 * (TAU / 2.0) / 12.0;
        let at = face.mul_transform(
            Transform::from_xyz(a.cos() * 3.1, 3.1 + a.sin() * 3.1, 0.0)
                .with_rotation(Quat::from_rotation_z(a)),
        );
        let shade = WHITE_STONE.darker(0.3 + (i % 3) as f32 * 0.04);
        block(kit, r, Vec3::new(0.7, 1.0, 0.7), shade, at);
    }
    let leaf = face.mul_transform(
        Transform::from_xyz(-0.1, 3.1, -0.25).with_rotation(Quat::from_rotation_z(FRAC_PI_2)),
    );
    let half = kit.meshes.add(CircularSegment::new(2.9, FRAC_PI_2));
    let slate = kit.mats.add(StandardMaterial {
        base_color: Color::srgb(0.38, 0.37, 0.45),
        perceptual_roughness: 0.95,
        ..default()
    });
    kit.commands
        .spawn((Mesh3d(half), MeshMaterial3d(slate), leaf, ChildOf(r)));
    let crack = face.mul_transform(Transform::from_xyz(0.0, 3.1, -0.2));
    light(kit, r, Cuboid::new(0.1, 5.8, 0.05).into(), crack);
    let wall = face.mul_transform(Transform::from_xyz(2.0, 3.1, 0.2));
    block(
        kit,
        r,
        Vec3::new(3.9, 6.4, 1.0),
        BLACK_STONE.lighter(0.1),
        wall,
    );
    // The circle that called somebody, still warm on the floor.
    for i in 0..24 {
        let a = i as f32 * TAU / 24.0;
        let at = Transform::from_xyz(-1.4 + a.cos() * 2.0, 0.03, -1.4 + a.sin() * 2.0)
            .with_rotation(Quat::from_rotation_y(-a));
        light(kit, r, Cuboid::new(0.12, 0.02, 0.4).into(), at);
    }
}

/// A crown, as none of the models brought one.
pub fn crown(
    who: &mut EntityCommands,
    meshes: &mut Assets<Mesh>,
    mats: &mut Assets<StandardMaterial>,
) {
    let gold = mats.add(StandardMaterial {
        base_color: GOLD,
        metallic: 0.3,
        perceptual_roughness: 0.4,
        ..default()
    });
    let band = meshes.add(Cylinder::new(0.38, 0.2).mesh().resolution(12));
    let spike = meshes.add(Cone::new(0.1, 0.24).mesh().resolution(6));
    who.with_children(|head| {
        head.spawn((
            Mesh3d(band),
            MeshMaterial3d(gold.clone()),
            Transform::from_xyz(0.0, CROWN_AT, 0.0),
        ));
        for i in 0..5 {
            let a = i as f32 * TAU / 5.0;
            head.spawn((
                Mesh3d(spike.clone()),
                MeshMaterial3d(gold.clone()),
                Transform::from_xyz(a.cos() * 0.31, CROWN_AT + 0.2, a.sin() * 0.31),
            ));
        }
    });
}
const CROWN_AT: f32 = 2.2;

/// Wears one plain colour in place of its own: stone, or empty steel.
#[derive(Component, Clone, Copy)]
pub struct Paint(pub Color);
pub const EMPTY_STEEL: Paint = Paint(Color::srgb(0.93, 0.95, 1.0));
/// Drafts from the gate.
pub const COLD: Paint = Paint(Color::srgb(0.80, 0.92, 1.0));
pub const OLD_STONE: Paint = Paint(Color::srgb(0.58, 0.57, 0.55));
/// Paints whatever turns up under a [`Paint`], once its model has loaded.
pub fn repaint(
    mut fresh: Query<(Entity, &mut MeshMaterial3d<StandardMaterial>), Added<Mesh3d>>,
    parents: Query<&ChildOf>,
    painted: Query<&Paint>,
    mut mats: ResMut<Assets<StandardMaterial>>,
) {
    for (e, mut material) in &mut fresh {
        let Some(paint) = parents.iter_ancestors(e).find_map(|a| painted.get(a).ok()) else {
            continue;
        };
        let Some(mut own) = mats.get(&material.0).cloned() else {
            continue;
        };
        own.base_color = paint.0;
        own.base_color_texture = None;
        material.0 = mats.add(own);
    }
}
