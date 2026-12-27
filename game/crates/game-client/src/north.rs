//! What the third chapter puts into the world: the woods with the old tree,
//! the door in the north, and what stands around at home during the winter.
use crate::{
    den::DEN,
    fair::{block, child, root, BEAM, PLANK},
    scene::{Kit, TreeParts},
    shrine::HILL,
    town_view::TOWN,
    winter::SNOW,
};
use bevy::prelude::*;
use game_core::{
    story::{Feast, Ground, Side, Story, FROZEN},
    world::Village,
};
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4};

pub const WOODS: Vec3 = Vec3::new(400.0, 0.0, -400.0);
pub const RUINS: Vec3 = Vec3::new(800.0, 0.0, 0.0);
const DEAD_TREE: &str = "models/props/prop_dead_tree.glb";
const ROCKS: &str = "models/props/prop_rock_cluster.glb";
const LANTERN: &str = "models/props/wooden_lantern.glb";
const BLACK: &str = "models/props/black_crystal_node.glb";
const POT: &str = "models/products/hot_stew_pot.glb";
const HERBS: &str = "models/products/herb_bundle.glb";
const TIMBER: &str = "models/products/timber_bundle.glb";
const BARREL: &str = "models/dungeon/barrel_large.glb";
const CRATES: &str = "models/dungeon/crates_stacked.glb";
const STONE: Color = Color::srgb(0.47, 0.49, 0.55);
const SACK: Color = Color::srgb(0.80, 0.68, 0.48);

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
    woods(&mut kit);
    ruins(&mut kit);
    homes(&mut kit);
}

fn flat(x: f32, z: f32) -> Vec3 {
    Vec3::new(x, 0.0, z)
}
fn turned(x: f32, y: f32, z: f32, turn: f32, tilt: f32) -> Transform {
    Transform::from_xyz(x, y, z).with_rotation(Quat::from_euler(EulerRot::YXZ, turn, 0.0, tilt))
}
/// A round thing: `r` below, `top` above.
fn round(kit: &mut Kit, of: Entity, r: f32, top: f32, tall: f32, color: Color, at: Transform) {
    let shape = ConicalFrustum {
        radius_top: top,
        radius_bottom: r,
        height: tall,
    };
    let mesh = kit.meshes.add(shape.mesh().resolution(9));
    let mat = kit.mat(color);
    kit.commands
        .spawn((Mesh3d(mesh), MeshMaterial3d(mat), at, ChildOf(of)));
}
fn ball(kit: &mut Kit, of: Entity, r: f32, color: Color, at: Transform) {
    let mesh = kit
        .meshes
        .add(Sphere::new(r).mesh().ico(1).expect("few faces"));
    let mat = kit.mat(color);
    kit.commands
        .spawn((Mesh3d(mesh), MeshMaterial3d(mat), at, ChildOf(of)));
}

/// White ground with a trodden way from the front corner to the middle.
fn snowfield(kit: &mut Kit, base: Vec3) {
    let ground = kit.meshes.add(Plane3d::default().mesh().size(220.0, 220.0));
    let white = kit.mat(SNOW);
    kit.commands.spawn((
        Mesh3d(ground),
        MeshMaterial3d(white),
        Transform::from_translation(base),
    ));
    let trodden = kit.mat(Color::srgb(0.79, 0.84, 0.91));
    let patch = kit
        .meshes
        .add(Cylinder::new(1.25, 0.03).mesh().resolution(9));
    for i in 0..13 {
        let along = 11.5 - i as f32 * 1.15;
        let bend = (i as f32 * 0.8).sin() * 0.45;
        kit.commands.spawn((
            Mesh3d(patch.clone()),
            MeshMaterial3d(trodden.clone()),
            Transform::from_translation(base + Vec3::new(along + bend, 0.012, along - bend)),
        ));
    }
}
/// Trees all around, but never between the camera and the hero.
fn wood_around(kit: &mut Kit, base: Vec3, from: f32, count: usize) {
    let trees = TreeParts::new(kit);
    for i in 0..count {
        let a = i as f32 * 2.399;
        let r = from + i as f32 * 0.14;
        if (a.cos() + a.sin()) * r > 11.0 {
            continue;
        }
        let at = base + flat(a.cos() * r, a.sin() * r);
        let size = 1.15 + (i * 7 % 5) as f32 * 0.17;
        if i % 5 == 2 {
            kit.model(DEAD_TREE, at, size * 0.9, a);
        } else {
            trees.spawn(kit, at, size, i);
        }
    }
}

/// Coal that takes the warmth instead of giving it.
fn black_coal(kit: &mut Kit, of: Entity, at: Vec3) {
    let on = |y: f32| Transform::from_translation(at + Vec3::Y * y);
    round(
        kit,
        of,
        0.34,
        0.52,
        0.34,
        Color::srgb(0.32, 0.30, 0.36),
        on(0.17),
    );
    for i in 0..5 {
        let a = i as f32 * 1.257;
        let lump = on(0.38) * Transform::from_xyz(a.cos() * 0.24, 0.0, a.sin() * 0.24);
        ball(kit, of, 0.17, Color::srgb(0.12, 0.09, 0.17), lump);
    }
    child(kit, of, BLACK, at + Vec3::Y * 0.3, 0.28, Quat::IDENTITY);
}
/// A sledge loaded with sacks; with `stuck` it has sunk into the snow.
fn sledge(kit: &mut Kit, at: Vec3, turn: f32, stuck: bool, when: fn(&Story) -> bool) {
    let r = root(kit, at, turn, 1.0, when);
    let r = if stuck {
        let tilt = Transform::from_xyz(0.0, -0.28, 0.0).with_rotation(Quat::from_euler(
            EulerRot::XYZ,
            0.22,
            0.0,
            0.2,
        ));
        for (x, z, s) in [(-1.2, 0.8, 0.62), (1.1, 1.3, 0.75), (0.6, -1.5, 0.6)] {
            let heap =
                Transform::from_xyz(x, -0.12, z).with_scale(Vec3::new(1.5 * s, 0.7 * s, 1.2 * s));
            ball(kit, r, 1.0, SNOW, heap);
        }
        kit.commands
            .spawn((tilt, Visibility::Inherited, ChildOf(r)))
            .id()
    } else {
        r
    };
    for x in [-0.55, 0.55] {
        let runner = Transform::from_xyz(x, 0.1, 0.0);
        block(kit, r, Vec3::new(0.12, 0.12, 2.9), BEAM, runner);
        let nose = Transform::from_xyz(x, 0.34, 1.6).with_rotation(Quat::from_rotation_x(-1.0));
        block(kit, r, Vec3::new(0.12, 0.12, 0.7), BEAM, nose);
    }
    for i in 0..5 {
        let board = Transform::from_xyz(0.0, 0.3, i as f32 * 0.5 - 1.0);
        block(kit, r, Vec3::new(1.35, 0.1, 0.44), PLANK, board);
    }
    for (x, y, z) in [
        (-0.32, 0.62, -0.7),
        (0.34, 0.62, -0.5),
        (-0.3, 0.62, 0.3),
        (0.32, 0.62, 0.45),
        (0.0, 1.05, -0.1),
    ] {
        sack(kit, r, Vec3::new(x, y, z), 0.36);
    }
}
fn sack(kit: &mut Kit, of: Entity, at: Vec3, size: f32) {
    let shade = SACK.darker(((at.x * 7.0 + at.z * 3.0).sin() * 0.5 + 0.5) * 0.07);
    let body = Transform::from_translation(at).with_scale(Vec3::new(1.0, 0.86, 1.0));
    ball(kit, of, size, shade, body);
    let knot = Transform::from_translation(at + Vec3::Y * size * 0.95);
    round(
        kit,
        of,
        size * 0.22,
        size * 0.4,
        size * 0.4,
        shade.darker(0.12),
        knot,
    );
}

fn woods(kit: &mut Kit) {
    snowfield(kit, WOODS);
    wood_around(kit, WOODS, 11.6, 150);
    let (x, z) = Village::TREE;
    for (model, x, z, size, turn) in [
        (DEAD_TREE, 6.4, -4.4, 1.1, 0.4),
        (DEAD_TREE, -3.0, 6.6, 1.0, 2.1),
        (ROCKS, 0.4, 5.2, 0.8, 0.9),
        (ROCKS, 6.0, 0.4, 0.7, 2.6),
        (ROCKS, -9.2, -1.6, 0.9, 0.2),
    ] {
        kit.model(model, WOODS + flat(x, z), size, turn);
    }
    let always = |s: &Story| s.ground() == Ground::Woods;
    // Badly cut: chips, and branches that nobody took along.
    let r = root(kit, WOODS, 0.0, 1.0, always);
    for i in 0..26 {
        let k = i as f32;
        let (a, far) = (k * 2.4, 2.5 + (k * 0.37).fract() * 1.9);
        let at = turned(x + a.cos() * far, 0.05, z + a.sin() * far, k, 0.1);
        let chip = Vec3::new(0.34, 0.06, 0.14);
        block(kit, r, chip, PLANK.darker((k * 0.31).fract() * 0.1), at);
    }
    for (dx, dz, turn, long) in [(3.3, -0.9, 0.5, 2.4), (-0.6, 3.5, -0.8, 2.0)] {
        let fallen = turned(x + dx, 0.2, z + dz, turn, FRAC_PI_2);
        round(kit, r, 0.22, 0.13, long, BEAM, fallen);
    }
    // Wheel tracks to the north.
    for side in [-0.45, 0.45] {
        let way = turned(0.6 + side, 0.03, -7.6, -0.5, 0.0);
        block(
            kit,
            r,
            Vec3::new(0.2, 0.02, 9.0),
            Color::srgb(0.66, 0.72, 0.82),
            way,
        );
    }
    let embers = root(kit, WOODS, 0.0, 1.0, |s| {
        s.ground() == Ground::Woods && s.side() == Side::God
    });
    black_coal(kit, embers, flat(3.4, 1.4));
    sledge(kit, WOODS + flat(3.4, 0.9), 0.5, true, |s| {
        s.ground() == Ground::Woods && s.side() == Side::Beast
    });
}

fn ruins(kit: &mut Kit) {
    snowfield(kit, RUINS);
    wood_around(kit, RUINS, 14.6, 120);
    let (x, z) = Village::DOOR;
    // The front looks at the camera.
    let gate = kit
        .commands
        .spawn((
            Transform::from_translation(RUINS + flat(x, z))
                .with_rotation(Quat::from_rotation_y(FRAC_PI_4)),
            Visibility::Inherited,
        ))
        .id();
    let old = |i: usize| STONE.darker((i * 5 % 4) as f32 * 0.02);
    let mut put = |size: Vec3, color, at| block(kit, gate, size, color, at);
    for i in 0..5 {
        for side in [-1.0, 1.0] {
            let wide = 1.25 - i as f32 * 0.05;
            let at = turned(
                side * 2.75,
                0.5 + i as f32,
                0.0,
                0.03 * i as f32 * side,
                0.0,
            );
            put(Vec3::new(wide, 0.98, wide + 0.2), old(i), at);
        }
    }
    put(
        Vec3::new(7.4, 1.05, 1.5),
        old(2),
        turned(0.0, 5.5, 0.0, 0.0, 0.0),
    );
    put(SNOW_CAP, SNOW, turned(0.0, 6.12, 0.0, 0.0, 0.0));
    put(
        Vec3::new(7.0, 0.3, 3.0),
        old(3),
        turned(0.0, 0.12, 0.6, 0.0, 0.0),
    );
    // Two leaves, a hand apart; violet light between them.
    for (side, turn) in [(-1.0, 0.07), (1.0, -0.07)] {
        let leaf = turned(side * 1.17, 2.6, 0.1, turn, 0.0);
        put(Vec3::new(2.0, 4.9, 0.42), old(1).lighter(0.05), leaf);
        for y in [1.1, 4.2] {
            let band = turned(side * 1.17, y, 0.34, turn, 0.0);
            put(Vec3::new(2.0, 0.2, 0.08), old(3).darker(0.06), band);
        }
    }
    let violet = Color::srgb(0.72, 0.38, 1.0);
    let light = kit.mats.add(StandardMaterial {
        base_color: violet,
        emissive: violet.to_linear() * 3.0,
        ..default()
    });
    let gap = kit.meshes.add(Cuboid::new(0.36, 4.8, 0.1));
    kit.commands.spawn((
        Mesh3d(gap),
        MeshMaterial3d(light),
        Transform::from_xyz(0.0, 2.6, 0.05),
        ChildOf(gate),
    ));
    // Cut deep and crooked, in letters nobody here can read.
    let plate = kit.meshes.add(Rectangle::new(4.8, 0.96));
    let letters = kit.mats.add(StandardMaterial {
        base_color_texture: Some(kit.assets.load("ui/carving.png")),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });
    kit.commands.spawn((
        Mesh3d(plate),
        MeshMaterial3d(letters),
        Transform::from_xyz(0.0, 5.5, 0.77),
        ChildOf(gate),
    ));
    for (model, x, z, size, turn) in [
        ("models/dungeon/pillar.glb", -1.4, -8.6, 0.8, 0.0),
        ("models/dungeon/pillar.glb", 3.4, -6.4, 0.55, 0.4),
        ("models/dungeon/rubble_half.glb", 6.2, -4.8, 0.55, 0.7),
        ("models/dungeon/rubble_half.glb", -2.8, 6.8, 0.5, 2.2),
        (ROCKS, 1.8, 5.6, 0.8, 0.5),
        (ROCKS, -9.8, 3.6, 1.0, 1.5),
        (DEAD_TREE, 7.4, -0.6, 1.0, 0.8),
    ] {
        kit.model(model, RUINS + flat(x, z), size, turn);
    }
    // All the grain of the border, neatly tied up, until it is carried home.
    let r = root(kit, RUINS + flat(-8.0, 0.4), 0.5, 1.0, |s| {
        s.during("northward", "halfway")
    });
    for (layer, n) in [4, 3, 2, 1].into_iter().enumerate() {
        for i in 0..n * 2 {
            let across = (i % n) as f32 - (n as f32 - 1.0) / 2.0;
            let row = (i / n) as f32 - 0.5;
            let y = 0.42 + layer as f32 * 0.68;
            sack(kit, r, Vec3::new(across * 0.92, y, row * 0.92), 0.5);
        }
    }
    let coal = root(kit, RUINS, 0.0, 1.0, |s| s.during("northward", "whither"));
    black_coal(kit, coal, flat(FROZEN.0 - 0.9, FROZEN.1 - 1.5));
}
const SNOW_CAP: Vec3 = Vec3::new(7.6, 0.22, 1.7);

/// Things at home that come with the winter.
fn homes(kit: &mut Kit) {
    // Where the coal stands that somebody gave away.
    let r = root(kit, Vec3::ZERO, 0.0, 1.0, |s| {
        s.black_coal() && s.side() == Side::Human
    });
    for (x, z) in [(-5.2, 0.9), (8.6, 7.4), (1.6, 7.0)] {
        black_coal(kit, r, flat(x, z));
    }
    let r = root(kit, DEN, 0.0, 1.0, |s| {
        s.black_coal() && s.side() == Side::Beast
    });
    for (x, z) in [(-6.3, -0.2), (8.0, 4.8), (-1.9, -3.9)] {
        black_coal(kit, r, flat(x, z));
    }
    let r = root(kit, HILL, 0.0, 1.0, |s| {
        s.black_coal() && s.side() == Side::God
    });
    black_coal(kit, r, flat(4.6, -1.6));
    sledge(kit, flat(4.6, 2.3), 0.9, false, |s| {
        s.side() == Side::Human && s.during("sled", "tracks")
    });

    type On = fn(&Story) -> bool;
    let feasts: [(Vec3, [On; 3]); 3] = [
        (
            flat(0.4, 4.6),
            [
                |s| feast(s, Ground::Village, Feast::Lanterns),
                |s| feast(s, Ground::Village, Feast::Pot),
                |s| feast(s, Ground::Village, Feast::Snowmen),
            ],
        ),
        (
            DEN + flat(2.0, 5.4),
            [
                |s| feast(s, Ground::Den, Feast::Lanterns),
                |s| feast(s, Ground::Den, Feast::Pot),
                |s| feast(s, Ground::Den, Feast::Snowmen),
            ],
        ),
        (
            HILL + flat(-2.4, 3.6),
            [
                |s| feast(s, Ground::Shrine, Feast::Lanterns),
                |s| feast(s, Ground::Shrine, Feast::Pot),
                |s| feast(s, Ground::Shrine, Feast::Snowmen),
            ],
        ),
    ];
    for (at, [lanterns, pot, snowmen]) in feasts {
        hang_lanterns(kit, at, lanterns);
        let r = root(kit, at, 0.4, 1.0, pot);
        child(kit, r, POT, Vec3::Y * 0.1, 3.0, Quat::IDENTITY);
        let r = root(kit, at, 0.8, 1.0, snowmen);
        for (i, (x, z)) in [(-1.7, 0.3), (0.0, -0.5), (1.5, 0.4), (2.9, -0.4)]
            .into_iter()
            .enumerate()
        {
            snowman(kit, r, flat(x, z), [1.0, 1.25, 0.8, 0.95][i], i);
        }
    }

    // The first idea for the winter, beside the flag.
    let r = root(kit, TOWN + flat(-8.6, 5.6), 0.0, 1.0, |s| helps(s, 0));
    let glass = kit.mats.add(StandardMaterial {
        base_color: Color::srgba(0.75, 0.93, 1.0, 0.38),
        alpha_mode: AlphaMode::Blend,
        perceptual_roughness: 0.2,
        ..default()
    });
    let hall = kit
        .meshes
        .add(Cylinder::new(1.0, 2.5).mesh().resolution(16));
    let lying = Transform::from_xyz(0.0, 0.1, 0.0)
        .with_rotation(Quat::from_rotation_z(FRAC_PI_2))
        .with_scale(Vec3::new(1.15, 1.0, 1.0));
    kit.commands
        .spawn((Mesh3d(hall), MeshMaterial3d(glass), lying, ChildOf(r)));
    for x in [-1.25, 0.0, 1.25] {
        for (y, z) in [(0.6, 0.93), (0.6, -0.93)] {
            let post = Transform::from_xyz(x, y * 0.5, z);
            block(kit, r, Vec3::new(0.08, 0.7, 0.08), BEAM, post);
        }
    }
    for x in [-0.8, 0.0, 0.8] {
        child(kit, r, HERBS, Vec3::new(x, 0.05, 0.0), 0.9, Quat::IDENTITY);
    }
    let r = root(kit, TOWN + flat(-8.6, 5.6), 0.0, 1.0, |s| helps(s, 1));
    for (x, z) in [(-0.8, 0.0), (0.4, -0.3), (1.5, 0.3)] {
        child(kit, r, BARREL, flat(x, z), 0.42, Quat::IDENTITY);
        let lid = Transform::from_xyz(x, 1.0, z);
        ball(kit, r, 0.2, STONE, lid.with_scale(Vec3::new(1.2, 0.8, 1.2)));
    }
    let r = root(kit, TOWN + flat(-8.6, 5.6), 0.0, 1.0, |s| helps(s, 2));
    let clay = Color::srgb(0.72, 0.47, 0.35);
    block(
        kit,
        r,
        Vec3::new(1.5, 0.9, 1.1),
        clay,
        Transform::from_xyz(0.0, 0.45, 0.0),
    );
    let mouth = Transform::from_xyz(0.0, 0.35, 0.53);
    block(
        kit,
        r,
        Vec3::new(0.6, 0.45, 0.1),
        Color::srgb(1.0, 0.55, 0.2),
        mouth,
    );
    let chimney = Transform::from_xyz(-0.5, 1.4, -0.25);
    round(kit, r, 0.2, 0.16, 1.2, clay.darker(0.08), chimney);
    child(kit, r, POT, Vec3::new(0.25, 0.9, 0.0), 0.7, Quat::IDENTITY);
    child(kit, r, TIMBER, flat(1.6, 0.2), 0.8, Quat::IDENTITY);

    // Grain that found its way home.
    let r = root(kit, flat(5.6, 3.0), 0.3, 1.0, |s| {
        s.side() == Side::Human && s.during("halfway", "chapter3")
    });
    for (x, y, z) in [
        (-0.5, 0.4, 0.0),
        (0.45, 0.4, 0.0),
        (0.0, 0.4, 0.8),
        (0.0, 1.05, 0.3),
    ] {
        sack(kit, r, Vec3::new(x, y, z), 0.48);
    }
    child(kit, r, CRATES, flat(1.7, -0.4), 0.42, Quat::IDENTITY);
}
fn helps(s: &Story, n: u8) -> bool {
    s.winter_help() == Some(n) && s.side() != Side::God
}
fn feast(s: &Story, ground: Ground, what: Feast) -> bool {
    s.ground() == ground && s.feast() == Some(what)
}

/// Four posts with paper lanterns on the lines between them.
fn hang_lanterns(kit: &mut Kit, at: Vec3, when: fn(&Story) -> bool) {
    let r = root(kit, at, 0.0, 1.0, when);
    let posts = [(-4.2, 1.6), (-1.2, -1.6), (2.2, -1.4), (4.6, 1.4)];
    for (x, z) in posts {
        child(kit, r, LANTERN, flat(x, z), 1.0, Quat::IDENTITY);
        let post = Transform::from_xyz(x, 1.55, z);
        block(kit, r, Vec3::new(0.1, 3.1, 0.1), BEAM, post);
    }
    let paper = kit
        .meshes
        .add(Sphere::new(0.2).mesh().ico(1).expect("few faces"));
    let glow = [(1.0, 0.62, 0.30), (1.0, 0.82, 0.42), (0.98, 0.48, 0.40)].map(|(r, g, b)| {
        kit.mats.add(StandardMaterial {
            base_color: Color::srgb(r, g, b),
            emissive: LinearRgba::rgb(r, g, b) * 0.5,
            ..default()
        })
    });
    for (n, ends) in posts.windows(2).enumerate() {
        let ((ax, az), (bx, bz)) = (ends[0], ends[1]);
        for i in 0..5 {
            let t = (i as f32 + 0.5) / 5.0;
            let sag = 4.0 * t * (1.0 - t) * 0.55;
            let spot = Vec3::new(ax + (bx - ax) * t, 2.95 - sag, az + (bz - az) * t);
            kit.commands.spawn((
                Mesh3d(paper.clone()),
                MeshMaterial3d(glow[(i + n) % 3].clone()),
                Transform::from_translation(spot).with_scale(Vec3::new(1.0, 1.2, 1.0)),
                ChildOf(r),
            ));
        }
    }
}

fn snowman(kit: &mut Kit, of: Entity, at: Vec3, size: f32, i: usize) {
    let place = Transform::from_translation(at).with_scale(Vec3::splat(size));
    let r = kit
        .commands
        .spawn((place, Visibility::Inherited, ChildOf(of)))
        .id();
    for (y, s) in [(0.42, 0.55), (1.12, 0.4), (1.66, 0.29)] {
        ball(
            kit,
            r,
            s,
            Color::srgb(0.97, 0.98, 1.0),
            Transform::from_xyz(0.0, y, 0.0),
        );
    }
    let dark = Color::srgb(0.18, 0.16, 0.20);
    for x in [-0.1, 0.1] {
        ball(kit, r, 0.04, dark, Transform::from_xyz(x, 1.74, 0.26));
    }
    let nose = Transform::from_xyz(0.0, 1.64, 0.42).with_rotation(Quat::from_rotation_x(FRAC_PI_2));
    round(
        kit,
        r,
        0.06,
        0.01,
        0.34,
        Color::srgb(0.95, 0.52, 0.18),
        nose,
    );
    let wool = [
        Color::srgb(0.83, 0.33, 0.28),
        Color::srgb(0.30, 0.52, 0.78),
        Color::srgb(0.95, 0.72, 0.28),
        Color::srgb(0.45, 0.66, 0.38),
    ][i % 4];
    round(
        kit,
        r,
        0.34,
        0.30,
        0.14,
        wool,
        Transform::from_xyz(0.0, 1.42, 0.0),
    );
    round(
        kit,
        r,
        0.27,
        0.12,
        0.26,
        wool,
        Transform::from_xyz(0.0, 1.96, 0.0),
    );
    for side in [-1.0, 1.0] {
        let arm = turned(side * 0.55, 1.2, 0.0, 0.0, side * -0.9);
        round(kit, r, 0.035, 0.02, 0.6, BEAM, arm);
    }
}
