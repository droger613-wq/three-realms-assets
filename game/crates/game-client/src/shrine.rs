//! Home of the god's story: a hill with an old shrine between the village and
//! the woods, its lanterns, the rain of the first night, and the small light
//! that is all the hero has of a body.
use crate::{
    scene::{in_village, Kit, PlayerMarker, TreeParts, FLOWERS},
    Game,
};
use bevy::prelude::*;
use game_core::{
    story::{Ground, Side},
    world::{Village, SPRING},
};

/// Centre of the hill in the world.
pub const HILL: Vec3 = Vec3::new(-400.0, 0.0, -400.0);
/// Stone lanterns in the order in which they are lit.
const LANTERNS: [(f32, f32); 10] = [
    (-0.4, -5.4),
    (-4.6, -7.6),
    (3.6, -0.9),
    (-5.6, 5.0),
    (2.8, 3.2),
    (5.6, -3.4),
    (-7.4, -2.4),
    (6.4, 4.6),
    (0.2, 7.6),
    (-5.4, 8.8),
];
const DROPS: usize = 90;
/// Size of the box around the hero in which it rains.
const RAIN: Vec3 = Vec3::new(22.0, 13.0, 22.0);

/// Flame of a stone lantern.
#[derive(Component)]
pub struct Flame(usize);
#[derive(Component)]
pub struct Drop(usize);
/// The god, seen from outside.
#[derive(Component)]
pub struct Spirit;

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
    hill(&mut kit);
    lanterns(&mut kit);
    let glow = |color, alpha_mode| StandardMaterial {
        base_color: color,
        unlit: true,
        alpha_mode,
        ..default()
    };
    // The spirit: a paper lantern without anyone to carry it.
    let warm = kit
        .mats
        .add(glow(Color::srgb(2.2, 1.7, 0.8), AlphaMode::Opaque));
    let halo = Color::srgba(1.0, 0.85, 0.45, 0.22);
    let halo = kit.mats.add(glow(halo, AlphaMode::Blend));
    let wood = kit.mat(Color::srgb(0.36, 0.24, 0.17));
    let ball = |kit: &mut Kit, r: f32| kit.meshes.add(Sphere::new(r).mesh().uv(14, 10));
    let (body, shine) = (ball(&mut kit, 0.24), ball(&mut kit, 0.42));
    let cap = kit
        .meshes
        .add(Cylinder::new(0.13, 0.07).mesh().resolution(10));
    kit.commands
        .spawn((Transform::default(), Visibility::Hidden, Spirit))
        .with_children(|s| {
            s.spawn((Mesh3d(body), MeshMaterial3d(warm)));
            s.spawn((Mesh3d(shine), MeshMaterial3d(halo)));
            for y in [-0.23, 0.23] {
                let place = Transform::from_xyz(0.0, y, 0.0);
                s.spawn((Mesh3d(cap.clone()), MeshMaterial3d(wood.clone()), place));
            }
        });
    let streak = kit.meshes.add(Cuboid::new(0.025, 0.7, 0.025));
    let water = Color::srgba(0.72, 0.82, 1.0, 0.45);
    let water = kit.mats.add(glow(water, AlphaMode::Blend));
    for i in 0..DROPS {
        kit.commands.spawn((
            Mesh3d(streak.clone()),
            MeshMaterial3d(water.clone()),
            Transform::default(),
            Visibility::Hidden,
            Drop(i),
        ));
    }
}

fn hill(kit: &mut Kit) {
    let trees = TreeParts::new(kit);
    let at = |x: f32, z: f32| HILL + Vec3::new(x, 0.0, z);
    let ground = kit.meshes.add(Plane3d::default().mesh().size(220.0, 220.0));
    let grass = kit.ground(Color::srgb(0.44, 0.62, 0.40), 0.95);
    let paving = kit.ground(Color::srgb(0.66, 0.65, 0.62), 0.35);
    kit.commands.spawn((
        Mesh3d(ground),
        MeshMaterial3d(grass),
        Transform::from_translation(HILL),
    ));
    // Old slabs lead from the middle to every place.
    let slab = kit.meshes.add(Cuboid::new(1.25, 0.05, 0.85));
    let middle = Vec2::new(1.2, 0.6);
    let round = kit
        .meshes
        .add(Cylinder::new(1.7, 0.06).mesh().resolution(9));
    kit.commands.spawn((
        Mesh3d(round),
        MeshMaterial3d(paving.clone()),
        Transform::from_translation(at(middle.x, middle.y) + Vec3::Y * 0.03),
    ));
    let places = Village::hill().places;
    for (p, place) in places.iter().enumerate() {
        let way = Vec2::new(place.x, place.z) - middle;
        for i in 0..((way.length() - 2.2) / 1.1) as usize {
            let spot = middle + way.normalize() * (i as f32 * 1.1 + 2.3);
            // Here and there one is missing.
            if (i * 5 + p * 3) % 11 == 7 {
                continue;
            }
            let lean = ((i * 7 + p * 5) % 9) as f32 * 0.03 - 0.12;
            kit.commands.spawn((
                Mesh3d(slab.clone()),
                MeshMaterial3d(paving.clone()),
                Transform::from_translation(at(spot.x, spot.y) + Vec3::Y * 0.02)
                    .with_rotation(Quat::from_rotation_y(way.x.atan2(way.y) + lean)),
            ));
        }
        let (size, turn) = match place.id.as_str() {
            "shrine" => (1.35, 0.78),
            "guild" => (0.52, 0.3),
            "shop" => (1.0, -0.2),
            "tavern" => (0.8, -0.9),
            "bamboo" => (0.95, 0.4),
            "farm" => (1.0, 0.4),
            _ => (0.86, 0.5),
        };
        kit.model(&place.model, at(place.x, place.z), size, turn);
    }
    // The spring: a ring of stones around clear water, and a bamboo pipe.
    let (x, z) = SPRING;
    let water = kit.mats.add(StandardMaterial {
        base_color: Color::srgb(0.42, 0.78, 0.95),
        unlit: true,
        ..default()
    });
    let pool = kit
        .meshes
        .add(Cylinder::new(1.25, 0.1).mesh().resolution(14));
    kit.commands.spawn((
        Mesh3d(pool),
        MeshMaterial3d(water),
        Transform::from_translation(at(x, z) + Vec3::Y * 0.12),
    ));
    let stone = kit.mat(Color::srgb(0.58, 0.58, 0.60));
    let pebble = kit
        .meshes
        .add(Sphere::new(0.34).mesh().ico(0).expect("few faces"));
    for i in 0..12 {
        let a = i as f32 * std::f32::consts::TAU / 12.0;
        kit.commands.spawn((
            Mesh3d(pebble.clone()),
            MeshMaterial3d(stone.clone()),
            Transform::from_translation(at(x + a.cos() * 1.35, z + a.sin() * 1.35) + Vec3::Y * 0.1)
                .with_rotation(Quat::from_rotation_y(a * 3.0)),
        ));
    }
    let green = kit.mat(Color::srgb(0.46, 0.66, 0.30));
    let pipe = kit
        .meshes
        .add(Cylinder::new(0.11, 2.2).mesh().resolution(8));
    kit.commands.spawn((
        Mesh3d(pipe),
        MeshMaterial3d(green),
        Transform::from_translation(at(x - 1.3, z - 0.6) + Vec3::Y * 0.72)
            .with_rotation(Quat::from_rotation_y(-0.4) * Quat::from_rotation_z(1.35)),
    ));

    let (rock, dead) = (
        "models/props/prop_rock_cluster.glb",
        "models/props/prop_dead_tree.glb",
    );
    let bamboo = "models/scenes/scene_bamboo_grove.glb";
    for (model, x, z, size, turn) in [
        (rock, -5.8, 3.0, 0.8, 0.3),
        (rock, -3.6, 1.6, 0.5, 1.6),
        (dead, 6.4, -8.8, 0.8, 0.9),
        (bamboo, -11.6, -6.4, 1.0, 0.8),
        (bamboo, -5.6, -11.8, 1.0, 0.2),
        (bamboo, 0.0, -12.4, 0.9, 1.4),
        ("models/products/timber_bundle.glb", 6.6, 6.8, 1.0, 0.7),
        ("models/props/bath_bucket_towel.glb", -1.6, 4.6, 0.8, 0.2),
        (FLOWERS, 4.0, 7.0, 0.8, 0.4),
        (FLOWERS, -6.6, 7.4, 0.8, 1.4),
        (FLOWERS, 4.2, -2.4, 0.8, 2.4),
    ] {
        kit.model(model, at(x, z), size, turn);
    }
    for i in 0..130 {
        let a = i as f32 * 2.399;
        let r = 15.0 + i as f32 * 0.16;
        // Keep the view from the camera's side clear.
        if (a.cos() + a.sin()) * r > 14.0 {
            continue;
        }
        let size = 1.0 + (i * 7 % 5) as f32 * 0.17;
        trees.spawn(kit, at(a.cos() * r, a.sin() * r), size, i);
    }
}

fn lanterns(kit: &mut Kit) {
    let stone = kit.mat(Color::srgb(0.62, 0.62, 0.64));
    let mossy = kit.mat(Color::srgb(0.48, 0.54, 0.46));
    let light = kit.mats.add(StandardMaterial {
        base_color: Color::srgb(2.4, 1.8, 0.8),
        unlit: true,
        ..default()
    });
    let mut block = |x, y, z| kit.meshes.add(Cuboid::new(x, y, z));
    let parts = [
        (block(0.62, 0.16, 0.62), 0.08, &mossy),
        (block(0.24, 0.74, 0.24), 0.53, &stone),
        (block(0.60, 0.12, 0.60), 0.95, &stone),
        (block(0.60, 0.10, 0.60), 1.40, &stone),
    ];
    let (post, flame) = (block(0.09, 0.36, 0.09), block(0.38, 0.32, 0.38));
    let roof = kit.meshes.add(Cone::new(0.56, 0.36).mesh().resolution(4));
    for (i, (x, z)) in LANTERNS.into_iter().enumerate() {
        let place = Transform::from_translation(HILL + Vec3::new(x, 0.0, z))
            .with_rotation(Quat::from_rotation_y(i as f32 * 0.7))
            .with_scale(Vec3::splat(1.15));
        kit.commands
            .spawn((place, Visibility::default()))
            .with_children(|l| {
                for (mesh, y, mat) in &parts {
                    let at = Transform::from_xyz(0.0, *y, 0.0);
                    l.spawn((Mesh3d(mesh.clone()), MeshMaterial3d((*mat).clone()), at));
                }
                for (x, z) in [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
                    let at = Transform::from_xyz(x * 0.23, 1.18, z * 0.23);
                    l.spawn((Mesh3d(post.clone()), MeshMaterial3d(stone.clone()), at));
                }
                let top = Transform::from_xyz(0.0, 1.62, 0.0)
                    .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_4));
                l.spawn((Mesh3d(roof.clone()), MeshMaterial3d(mossy.clone()), top));
                l.spawn((
                    Mesh3d(flame.clone()),
                    MeshMaterial3d(light.clone()),
                    Transform::from_xyz(0.0, 1.18, 0.0),
                    Visibility::Hidden,
                    Flame(i),
                ));
            });
    }
}

fn show(yes: bool) -> Visibility {
    if yes {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    }
}

/// The more people believe, the more lanterns burn.
pub fn light_lanterns(game: Res<Game>, mut flames: Query<(&Flame, &mut Visibility)>) {
    let story = &game.0.story;
    let lit = if story.ground() == Ground::Shrine {
        story.lanterns()
    } else {
        0
    };
    let dark = story.dark_lantern();
    for (flame, mut visible) in &mut flames {
        visible.set_if_neq(show(flame.0 < lit && dark != Some(flame.0)));
    }
}

pub fn let_it_rain(
    game: Res<Game>,
    time: Res<Time>,
    mut drops: Query<(&Drop, &mut Transform, &mut Visibility)>,
) {
    let g = &game.0;
    let rains = g.story.raining() && in_village(g);
    let hero = HILL + Vec3::new(g.village.player_x, 0.0, g.village.player_z);
    let now = time.elapsed_secs();
    for (d, mut t, mut visible) in &mut drops {
        visible.set_if_neq(show(rains));
        if rains {
            let part = |k: f32| (d.0 as f32 * k).fract();
            let fall = (now * (1.1 + part(0.31) * 0.3) + part(0.618)).fract();
            let spot = Vec3::new(part(0.754) - 0.5, 1.0 - fall, part(0.569) - 0.5);
            t.translation = hero + spot * RAIN;
        }
    }
}

/// The light floats where the hero is, and beside whoever lends a body.
pub fn float_spirit(
    game: Res<Game>,
    time: Res<Time>,
    hero: Single<&Transform, (With<PlayerMarker>, Without<Spirit>)>,
    spirit: Single<(&mut Transform, &mut Visibility), With<Spirit>>,
) {
    let (mut t, mut visible) = spirit.into_inner();
    let story = &game.0.story;
    let here = story.side() == Side::God && !story.in_temple() && !story.own_body();
    let news = *visible == Visibility::Hidden;
    visible.set_if_neq(show(here));
    if !here {
        return;
    }
    let now = time.elapsed_secs();
    let alone = !story.form().is_some_and(|f| f.has_hands());
    let (beside, size) = if alone {
        (Vec3::Y * 1.1, 1.35)
    } else {
        (Vec3::new(-0.75, 1.75, -0.35), 0.8)
    };
    let goal = hero.translation + beside + Vec3::Y * (now * 2.1).sin() * 0.12;
    // Far away means another part of the world.
    let k = if news || goal.distance(t.translation) > 8.0 {
        1.0
    } else {
        1.0 - (-time.delta_secs() * 7.0).exp()
    };
    t.translation = t.translation.lerp(goal, k);
    t.rotation = Quat::from_rotation_z((now * 1.6).sin() * 0.1);
    t.scale = Vec3::splat(size * (1.0 + (now * 3.3).sin() * 0.03));
}
