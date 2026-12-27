//! What the second chapter puts into the world: the crossroads with the
//! caravan, the stage of the auction, the festival on the hill, the egg and
//! the young dragon.
use crate::{
    actors::{Actor, Clip},
    cast,
    scene::{origin, stage, Kit, PlayerMarker, Stage, TreeParts, FLOWERS, LANE_X},
    shrine::HILL,
    town_view::TOWN,
    Game,
};
use bevy::prelude::*;
use game_core::{
    story::{Ground, Side, Story, HILL_STAGE},
    world::FAIR_STAGE,
};
use std::f32::consts::{FRAC_PI_2, PI};

/// Where the two roads cross.
pub const FAIR: Vec3 = Vec3::new(400.0, 0.0, 400.0);
const CRATES: &str = "models/dungeon/crates_stacked.glb";
const BARREL: &str = "models/dungeon/barrel_large.glb";
const LANTERN: &str = "models/props/wooden_lantern.glb";

/// Part of the scenery that comes and goes with the story.
#[derive(Component)]
pub struct When(fn(&Story) -> bool);
#[derive(Component)]
pub struct EggModel;
/// The young dragon, with its colour.
#[derive(Component)]
pub struct Young(u8, bool);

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
    crossroads(&mut kit);
    let at = |(x, z): (f32, f32)| Vec3::new(x, 0.0, z);
    platform(&mut kit, FAIR + at(FAIR_STAGE), 1.0, |s| {
        s.stage() == Some(true) && s.ground() == Ground::Fair
    });
    wreck(&mut kit, FAIR + at(FAIR_STAGE), 1.0, |s| {
        s.stage() == Some(false) && s.ground() == Ground::Fair
    });
    platform(&mut kit, HILL + at(HILL_STAGE), 0.72, |s| {
        s.stage() == Some(true) && s.ground() == Ground::Shrine
    });
    wreck(&mut kit, HILL + at(HILL_STAGE), 0.72, |s| {
        s.stage() == Some(false) && s.ground() == Ground::Shrine
    });
    festival(&mut kit);
    let egg = kit.model("models/products/dragon_egg_nest.glb", FAIR, 1.25, 0.4);
    kit.commands
        .entity(egg)
        .insert((EggModel, Visibility::Hidden));
}

pub fn root(kit: &mut Kit, at: Vec3, turn: f32, size: f32, when: fn(&Story) -> bool) -> Entity {
    let place = Transform::from_translation(at)
        .with_rotation(Quat::from_rotation_y(turn))
        .with_scale(Vec3::splat(size));
    kit.commands
        .spawn((place, Visibility::Hidden, When(when)))
        .id()
}
pub fn child(kit: &mut Kit, of: Entity, model: &str, at: Vec3, size: f32, turn: Quat) {
    let scene = kit.assets.load(format!("{model}#Scene0"));
    let place = Transform::from_translation(at)
        .with_rotation(turn)
        .with_scale(Vec3::splat(size));
    kit.commands
        .spawn((WorldAssetRoot(scene), place, ChildOf(of)));
}
pub fn block(kit: &mut Kit, of: Entity, size: Vec3, color: Color, at: Transform) {
    let mesh = kit.meshes.add(Cuboid::from_size(size));
    let mat = kit.mat(color);
    kit.commands
        .spawn((Mesh3d(mesh), MeshMaterial3d(mat), at, ChildOf(of)));
}
pub const PLANK: Color = Color::srgb(0.72, 0.52, 0.33);
pub const BEAM: Color = Color::srgb(0.48, 0.32, 0.22);
const CANVAS: Color = Color::srgb(0.95, 0.90, 0.78);
const RED: Color = Color::srgb(0.80, 0.33, 0.26);

/// Crates with planks on top and a cloth in front.
fn platform(kit: &mut Kit, at: Vec3, size: f32, when: fn(&Story) -> bool) {
    let r = root(kit, at, 0.6, size, when);
    let mut put = |size, color, x, y, z| block(kit, r, size, color, Transform::from_xyz(x, y, z));
    for i in 0..6 {
        let z = i as f32 * 0.46 - 1.15;
        let shade = PLANK.darker((i % 3) as f32 * 0.035);
        put(Vec3::new(3.7, 0.12, 0.43), shade, 0.0, 0.92, z);
    }
    for (x, z) in [(-1.6, -1.1), (1.6, -1.1), (-1.6, 1.1), (1.6, 1.1)] {
        put(Vec3::new(0.24, 0.9, 0.24), BEAM, x, 0.45, z);
    }
    put(Vec3::new(3.4, 0.62, 0.06), RED, 0.0, 0.58, 1.26);
    for x in [-1.75, 1.75] {
        put(Vec3::new(0.12, 3.0, 0.12), BEAM, x, 1.5, -1.25);
    }
    put(Vec3::new(3.7, 0.7, 0.07), CANVAS, 0.0, 2.75, -1.25);
    put(Vec3::new(3.7, 0.12, 0.09), RED, 0.0, 2.42, -1.24);
    child(
        kit,
        r,
        CRATES,
        Vec3::new(2.7, 0.0, -0.4),
        0.5,
        Quat::from_rotation_y(0.5),
    );
}
/// What Mochi leaves of it.
fn wreck(kit: &mut Kit, at: Vec3, size: f32, when: fn(&Story) -> bool) {
    let r = root(kit, at, 0.6, size, when);
    for i in 0..7 {
        let k = i as f32;
        let place = Transform::from_xyz(
            (k * 2.4).sin() * 1.1,
            0.12 + (i % 3) as f32 * 0.16,
            (k * 1.7).cos() * 0.9,
        )
        .with_rotation(Quat::from_euler(
            EulerRot::YXZ,
            k * 1.3,
            0.1 * (k - 3.0),
            0.06 * k,
        ));
        block(
            kit,
            r,
            Vec3::new(2.5, 0.12, 0.43),
            PLANK.darker((i % 3) as f32 * 0.035),
            place,
        );
    }
    let cloth = Transform::from_xyz(-0.6, 0.62, 0.3).with_rotation(Quat::from_euler(
        EulerRot::YXZ,
        0.7,
        0.2,
        0.1,
    ));
    block(kit, r, Vec3::new(2.2, 0.05, 0.9), CANVAS, cloth);
}

/// A covered wagon; `down` = lying on its side.
fn wagon(kit: &mut Kit, at: Vec3, turn: f32, cloth: Color, down: bool, when: fn(&Story) -> bool) {
    let r = root(kit, at, turn, 1.0, when);
    let r = if down {
        let tilt = Transform::from_xyz(0.0, 0.75, 0.0).with_rotation(Quat::from_rotation_z(1.35));
        kit.commands
            .spawn((tilt, Visibility::Inherited, ChildOf(r)))
            .id()
    } else {
        r
    };
    let bed = |x, y, z| Transform::from_xyz(x, y, z);
    block(
        kit,
        r,
        Vec3::new(1.5, 0.18, 2.7),
        PLANK,
        bed(0.0, 0.72, 0.0),
    );
    for x in [-0.75, 0.75] {
        block(
            kit,
            r,
            Vec3::new(0.1, 0.5, 2.7),
            PLANK.darker(0.06),
            bed(x, 1.0, 0.0),
        );
    }
    let wheel = kit
        .meshes
        .add(Cylinder::new(0.5, 0.14).mesh().resolution(12));
    let hub = kit
        .meshes
        .add(Cylinder::new(0.15, 0.2).mesh().resolution(8));
    let (dark, light) = (kit.mat(BEAM), kit.mat(PLANK));
    for (x, z) in [(-0.86, -0.85), (0.86, -0.85), (-0.86, 0.85), (0.86, 0.85)] {
        for (mesh, mat) in [(&wheel, &dark), (&hub, &light)] {
            let place = bed(x, 0.5, z).with_rotation(Quat::from_rotation_z(FRAC_PI_2));
            kit.commands.spawn((
                Mesh3d(mesh.clone()),
                MeshMaterial3d(mat.clone()),
                place,
                ChildOf(r),
            ));
        }
    }
    // Half a barrel of cloth over the goods.
    let roof = kit
        .meshes
        .add(Cylinder::new(0.86, 2.5).mesh().resolution(14));
    let mat = kit.mat(cloth);
    let place = bed(0.0, 1.32, 0.0).with_rotation(Quat::from_rotation_x(FRAC_PI_2));
    kit.commands
        .spawn((Mesh3d(roof), MeshMaterial3d(mat), place, ChildOf(r)));
}

fn crossroads(kit: &mut Kit) {
    let trees = TreeParts::new(kit);
    let at = |x: f32, z: f32| FAIR + Vec3::new(x, 0.0, z);
    let ground = kit.meshes.add(Plane3d::default().mesh().size(220.0, 220.0));
    let grass = kit.ground(Color::srgb(0.55, 0.71, 0.40), 0.95);
    let earth = kit.ground(Color::srgb(0.80, 0.69, 0.50), 0.6);
    kit.commands.spawn((
        Mesh3d(ground),
        MeshMaterial3d(grass),
        Transform::from_translation(FAIR),
    ));
    for (i, turn) in [0.35, 0.35 + FRAC_PI_2].into_iter().enumerate() {
        let road = kit.meshes.add(Cuboid::new(3.4, 0.03, 120.0));
        kit.commands.spawn((
            Mesh3d(road),
            MeshMaterial3d(earth.clone()),
            Transform::from_translation(at(0.0, 0.8) + Vec3::Y * (0.012 + i as f32 * 0.004))
                .with_rotation(Quat::from_rotation_y(turn)),
        ));
    }
    let square = kit
        .meshes
        .add(Cylinder::new(5.6, 0.04).mesh().resolution(16));
    kit.commands.spawn((
        Mesh3d(square),
        MeshMaterial3d(earth),
        Transform::from_translation(at(0.4, 0.8) + Vec3::Y * 0.02),
    ));
    let always = |s: &Story| s.ground() == Ground::Fair;
    let caravan =
        |s: &Story| s.ground() == Ground::Fair && (s.side() == Side::Human || s.since("market"));
    wagon(kit, at(-7.6, 0.2), 0.5, CANVAS, false, caravan);
    wagon(
        kit,
        at(-7.0, 5.0),
        0.9,
        Color::srgb(0.62, 0.74, 0.80),
        false,
        caravan,
    );
    wagon(
        kit,
        at(7.6, 5.2),
        -0.7,
        Color::srgb(0.87, 0.66, 0.42),
        false,
        caravan,
    );
    wagon(kit, at(-1.4, -2.0), 1.0, CANVAS, true, |s| {
        s.side() == Side::Beast && !s.since("market")
    });
    let spilled = root(kit, at(-3.2, -1.4), 0.4, 1.0, |s| {
        s.side() == Side::Beast && !s.since("market")
    });
    child(
        kit,
        spilled,
        CRATES,
        Vec3::new(0.0, 0.0, -0.8),
        0.45,
        Quat::from_rotation_y(1.0),
    );
    let rolled = Quat::from_rotation_z(FRAC_PI_2) * Quat::from_rotation_x(0.4);
    child(kit, spilled, BARREL, Vec3::new(1.1, 0.35, 1.8), 0.4, rolled);
    child(
        kit,
        spilled,
        "models/products/potion_heal.glb",
        Vec3::new(2.4, 0.1, 1.2),
        0.9,
        Quat::IDENTITY,
    );
    child(
        kit,
        spilled,
        "models/products/herb_bundle.glb",
        Vec3::new(2.9, 0.15, 2.2),
        1.0,
        Quat::IDENTITY,
    );
    // Baru's corner: the travelling furnace.
    let smithy = root(kit, at(8.2, -1.2), -0.5, 1.0, |s| {
        s.ground() == Ground::Fair && s.side() == Side::Human
    });
    child(
        kit,
        smithy,
        "models/scenes/scene_forge_furnace.glb",
        Vec3::ZERO,
        0.62,
        Quat::IDENTITY,
    );
    child(
        kit,
        smithy,
        "models/products/ore_ingot_stack.glb",
        Vec3::new(-1.6, 0.1, 1.4),
        0.9,
        Quat::IDENTITY,
    );
    let stalls = root(kit, at(0.0, 0.0), 0.0, 1.0, caravan);
    let stall = "models/buildings/market_stall.glb";
    child(
        kit,
        stalls,
        stall,
        Vec3::new(4.6, 1.05, -5.6),
        1.0,
        Quat::from_rotation_y(-0.1),
    );
    child(
        kit,
        stalls,
        "models/products/crop_pumpkin_crate.glb",
        Vec3::new(4.0, 0.2, -4.6),
        0.9,
        Quat::IDENTITY,
    );
    child(
        kit,
        stalls,
        CRATES,
        Vec3::new(-5.4, 0.0, -3.4),
        0.55,
        Quat::from_rotation_y(0.4),
    );
    child(
        kit,
        stalls,
        BARREL,
        Vec3::new(-4.6, 0.0, 7.4),
        0.5,
        Quat::IDENTITY,
    );
    child(
        kit,
        stalls,
        LANTERN,
        Vec3::new(1.9, 0.0, -4.2),
        1.0,
        Quat::IDENTITY,
    );
    child(
        kit,
        stalls,
        LANTERN,
        Vec3::new(-4.2, 0.0, 3.6),
        1.0,
        Quat::IDENTITY,
    );
    child(
        kit,
        stalls,
        LANTERN,
        Vec3::new(6.0, 0.0, 3.8),
        1.0,
        Quat::IDENTITY,
    );
    let post = root(kit, at(3.6, 6.8), 0.4, 1.0, always);
    child(
        kit,
        post,
        "models/props/prop_signpost.glb",
        Vec3::ZERO,
        1.0,
        Quat::IDENTITY,
    );
    for (i, (x, z)) in [
        (6.6, 8.4),
        (-3.6, 9.0),
        (9.4, 2.0),
        (-9.6, -2.6),
        (7.2, -7.4),
        (-6.4, -7.0),
    ]
    .iter()
    .enumerate()
    {
        kit.model(FLOWERS, at(*x, *z), 0.8, i as f32);
    }
    for i in 0..140 {
        let a = i as f32 * 2.399;
        let r = 15.0 + i as f32 * 0.16;
        let (x, z) = (a.cos() * r, a.sin() * r);
        // Keep the roads and the view from the camera's side clear.
        let road = [0.35f32, 0.35 + FRAC_PI_2]
            .iter()
            .any(|t| (x * t.cos() - (z - 0.8) * t.sin()).abs() < 3.4);
        if road || (a.cos() + a.sin()) * r > 14.0 {
            continue;
        }
        trees.spawn(kit, at(x, z), 1.0 + (i * 7 % 5) as f32 * 0.17, i);
    }
}

/// Paper lanterns on strings between poles, and two stalls.
fn festival(kit: &mut Kit) {
    let r = root(kit, HILL, 0.0, 1.0, Story::festive);
    let poles = [
        (-2.6, 3.9),
        (4.6, 1.3),
        (4.2, -3.6),
        (-3.4, -3.9),
        (-2.6, 3.9),
    ];
    let (high, sag) = (3.3, 0.55);
    let paper = [(2.3, 1.1, 0.7), (2.4, 1.9, 1.0), (2.2, 1.5, 0.8)].map(|(r, g, b)| {
        kit.mats.add(StandardMaterial {
            base_color: Color::srgb(r, g, b),
            unlit: true,
            ..default()
        })
    });
    let ball = kit.meshes.add(Sphere::new(0.2).mesh().uv(10, 7));
    for pair in poles.windows(2) {
        let [a, b] = [pair[0], pair[1]].map(|(x, z)| Vec3::new(x, high, z));
        block(
            kit,
            r,
            Vec3::new(0.12, high, 0.12),
            BEAM,
            Transform::from_xyz(a.x, high / 2.0, a.z),
        );
        let n = (a.distance(b) / 1.1) as usize;
        let hang = |k: f32| a.lerp(b, k) - Vec3::Y * (4.0 * k * (1.0 - k) * sag);
        for i in 0..n {
            let (p, q) = (hang(i as f32 / n as f32), hang((i + 1) as f32 / n as f32));
            let line = Transform::from_translation((p + q) / 2.0).looking_to(q - p, Vec3::Y);
            block(kit, r, Vec3::new(0.025, 0.025, p.distance(q)), BEAM, line);
            if i > 0 {
                let place = Transform::from_translation(p - Vec3::Y * 0.24)
                    .with_scale(Vec3::new(1.0, 1.2, 1.0));
                kit.commands.spawn((
                    Mesh3d(ball.clone()),
                    MeshMaterial3d(paper[i % 3].clone()),
                    place,
                    ChildOf(r),
                ));
            }
        }
    }
    let stall = "models/buildings/market_stall.glb";
    child(
        kit,
        r,
        stall,
        Vec3::new(5.6, 1.0, 7.4),
        0.95,
        Quat::from_rotation_y(0.8),
    );
    child(
        kit,
        r,
        "models/products/hot_stew_pot.glb",
        Vec3::new(4.9, 0.1, 6.2),
        1.0,
        Quat::IDENTITY,
    );
}

pub fn sync_scenery(game: Res<Game>, mut parts: Query<(&When, &mut Visibility)>) {
    let story = &game.0.story;
    for (when, mut visible) in &mut parts {
        visible.set_if_neq(if (when.0)(story) {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}

/// The egg lies on its cushion, later in the grass; it rocks when it is close.
pub fn sync_egg(
    game: Res<Game>,
    time: Res<Time>,
    egg: Single<(&mut Transform, &mut Visibility), With<EggModel>>,
) {
    let (mut t, mut visible) = egg.into_inner();
    let Some(egg) = game.0.story.egg() else {
        visible.set_if_neq(Visibility::Hidden);
        return;
    };
    visible.set_if_neq(Visibility::Inherited);
    let near = (egg.y < 0.5) as u8 as f32;
    let now = time.elapsed_secs();
    let rock = (now * 9.0).sin() * (now * 0.9).sin().max(0.0) * 0.12 * near;
    t.translation = origin(&game.0) + Vec3::new(egg.x, egg.y, egg.z);
    t.rotation = Quat::from_rotation_y(0.4) * Quat::from_rotation_z(rock);
}

/// Where it waits: a big one would hide the hero.
fn beside(grown: bool) -> Vec3 {
    if grown {
        Vec3::new(2.6, 0.0, -0.4)
    } else {
        Vec3::new(1.0, 0.0, 1.0)
    }
}
/// The young dragon runs after the hero, everywhere.
pub fn follow_hero(
    mut commands: Commands,
    game: Res<Game>,
    assets: Res<AssetServer>,
    time: Res<Time>,
    hero: Single<&Transform, (With<PlayerMarker>, Without<Young>)>,
    mut young: Query<(Entity, &Young, &mut Transform, &mut Actor)>,
) {
    let g = &game.0;
    let grown = g.story.dragon_grown();
    let color = g.story.young_dragon().map(|c| (c, grown));
    let there = young.iter().next().map(|y| (y.1 .0, y.1 .1));
    if color != there {
        for (e, ..) in &young {
            commands.entity(e).despawn();
        }
        if let Some((c, grown)) = color {
            let look = cast::young_dragon(c, grown);
            commands.spawn((
                Actor::new(&assets, look.model),
                Transform::from_translation(hero.translation + beside(grown))
                    .with_scale(Vec3::splat(look.size)),
                Visibility::default(),
                Young(c, grown),
            ));
        }
        return;
    }
    let Ok((_, _, mut t, mut actor)) = young.single_mut() else {
        return;
    };
    let fixed = match stage(g) {
        // Behind everybody on the lane, beside the flag at home.
        Stage::Lane if grown => Some((Vec3::new(LANE_X - 1.6, 0.0, -3.0), FRAC_PI_2)),
        Stage::Lane => Some((Vec3::new(LANE_X - 1.9, 0.0, 0.5), FRAC_PI_2)),
        Stage::Town if grown => Some((TOWN + Vec3::new(2.3, 0.04, 2.9), 0.5)),
        Stage::Town => Some((TOWN + Vec3::new(1.5, 0.04, 2.6), 0.2)),
        _ => None,
    };
    if let Some((at, turn)) = fixed {
        t.translation = at;
        t.rotation = Quat::from_rotation_y(turn);
        actor.base = Clip::Idle;
        return;
    }
    // The small one runs up from behind, the big one walks beside the hero.
    let aim = if grown { beside(true) } else { Vec3::ZERO };
    let way = (hero.translation + aim - t.translation).with_y(0.0);
    let far = way.length();
    if far > 9.0 {
        // Another part of the world.
        t.translation = hero.translation + beside(grown);
        t.rotation = Quat::from_rotation_y(PI * 0.25);
        return;
    }
    let near = if grown { 0.2 } else { 1.3 };
    let walks = actor.base == Clip::Walk;
    let runs = far > near + if walks { 0.05 } else { 0.5 };
    let pace = if runs { Clip::Walk } else { Clip::Idle };
    if actor.base != pace {
        actor.base = pace;
    }
    if runs {
        let step = (far - near).min(time.delta_secs() * (3.0 + far * 1.6));
        t.translation += way / far * step;
        let turn = Quat::from_rotation_y(way.x.atan2(way.z));
        t.rotation = t.rotation.slerp(turn, (time.delta_secs() * 10.0).min(1.0));
    }
}
