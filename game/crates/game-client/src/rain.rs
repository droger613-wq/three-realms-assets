//! What is behind the door: a level crossing on an evening that never ended,
//! rain that hangs in the air, a shop that mends umbrellas, and a cat.
use crate::{
    capital::light,
    fair::{block, child, root, BEAM, PLANK},
    scene::{in_village, Kit},
    Game,
};
use bevy::{light::NotShadowCaster, prelude::*};
use game_core::story::{Ground, Story};
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI};

pub const CROSSING: Vec3 = Vec3::new(1600.0, 0.0, 2000.0);
const UMBRELLA: &str = "models/props/prop_umbrella_old_closed.glb";
const ROAD: Color = Color::srgb(0.27, 0.29, 0.36);
const PAVED: Color = Color::srgb(0.46, 0.48, 0.55);
const GRAVEL: Color = Color::srgb(0.38, 0.36, 0.38);
const STEEL: Color = Color::srgb(0.66, 0.70, 0.76);
const YELLOW: Color = Color::srgb(0.96, 0.78, 0.22);
const BLACK: Color = Color::srgb(0.14, 0.14, 0.18);
const RED: Color = Color::srgb(0.80, 0.26, 0.22);
const WALL: Color = Color::srgb(0.88, 0.86, 0.80);
const BLUE: Color = Color::srgb(0.24, 0.46, 0.72);
const WET: Color = Color::srgb(0.70, 0.84, 1.0);
/// Drops, and the room they fill around the crossing.
const DROPS: usize = 300;
const ROOM: Vec3 = Vec3::new(20.0, 7.0, 18.0);

#[derive(Component)]
pub struct Raindrop(usize);

fn here(s: &Story) -> bool {
    s.ground() == Ground::Crossing
}
/// Everything is laid out facing the camera: x to the right, z towards it.
fn facing(kit: &mut Kit, when: fn(&Story) -> bool) -> Entity {
    root(kit, CROSSING, FRAC_PI_4, 1.0, when)
}
fn at(x: f32, y: f32, z: f32) -> Transform {
    Transform::from_xyz(x, y, z)
}
fn size(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}
/// A flat thing in a colour of its own, whatever the hour.
fn shining(kit: &mut Kit, of: Entity, mesh: Mesh, color: Color, at: Transform) {
    let mesh = kit.meshes.add(mesh);
    let mat = kit.mats.add(StandardMaterial {
        base_color: color,
        unlit: true,
        fog_enabled: false,
        ..default()
    });
    let what = (Mesh3d(mesh), MeshMaterial3d(mat), at, ChildOf(of));
    kit.commands.spawn((what, NotShadowCaster));
}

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
    street(&mut kit);
    barriers(&mut kit);
    always_open(&mut kit);
    umbrella_shop(&mut kit);
    houses(&mut kit);
    papers(&mut kit);
    let thin = kit.meshes.add(Cuboid::new(0.035, 0.3, 0.035));
    let wet = kit.mats.add(StandardMaterial {
        base_color: WET,
        unlit: true,
        ..default()
    });
    for i in 0..DROPS {
        kit.commands.spawn((
            Mesh3d(thin.clone()),
            MeshMaterial3d(wet.clone()),
            Transform::from_translation(CROSSING),
            Visibility::Hidden,
            NotShadowCaster,
            Raindrop(i),
        ));
    }
}

/// A road that ends at two rails, and the lamp beside it.
fn street(kit: &mut Kit) {
    let r = facing(kit, here);
    block(kit, r, size(90.0, 0.1, 80.0), PAVED, at(0.0, -0.06, 0.0));
    block(kit, r, size(4.6, 0.1, 80.0), ROAD, at(0.0, -0.04, 0.0));
    for i in 0..6 {
        let z = 8.0 - i as f32 * 2.2;
        block(kit, r, size(0.2, 0.02, 1.1), WALL, at(0.0, 0.015, z));
    }
    // Puddles that have forgotten how to ripple.
    let puddle = Cylinder::new(1.0, 0.02).mesh().resolution(14).build();
    for (x, z, wide) in [(-3.4, 1.4, 1.0), (3.0, -0.6, 0.8), (-0.9, 5.0, 0.7)] {
        let flat = at(x, 0.02, z).with_scale(size(wide * 1.3, 1.0, wide * 0.8));
        shining(kit, r, puddle.clone(), Color::srgb(0.36, 0.44, 0.60), flat);
    }
    block(kit, r, size(90.0, 0.12, 3.0), GRAVEL, at(0.0, -0.02, -8.2));
    block(kit, r, size(4.6, 0.14, 3.0), ROAD, at(0.0, 0.0, -8.2));
    for i in 0..44 {
        let x = -23.0 + i as f32 * 1.07;
        if x.abs() > 2.5 {
            block(kit, r, size(0.36, 0.1, 2.3), BEAM, at(x, 0.08, -8.2));
        }
    }
    for z in [-8.9, -7.5] {
        block(kit, r, size(90.0, 0.12, 0.12), STEEL, at(0.0, 0.17, z));
    }
    // The street lamp lights whoever stands under it.
    block(kit, r, size(0.14, 4.0, 0.14), BLACK, at(-3.8, 2.0, 2.4));
    block(kit, r, size(1.1, 0.12, 0.14), BLACK, at(-3.3, 4.0, 2.4));
    light(kit, r, Sphere::new(0.24).mesh().into(), at(-2.8, 3.82, 2.4));
    for (x, y, z, far, power) in [
        (-2.6, 3.5, 2.8, 12.0, 700_000.0),
        (-6.0, 2.6, -2.6, 11.0, 900_000.0),
        (6.0, 2.6, -2.8, 11.0, 700_000.0),
        (0.0, 3.4, -4.0, 11.0, 420_000.0),
    ] {
        kit.commands.spawn((
            PointLight {
                color: Color::srgb(1.0, 0.86, 0.64),
                intensity: power,
                range: far,
                ..default()
            },
            at(x, y, z),
            ChildOf(r),
        ));
    }
    let post = Color::srgb(0.40, 0.38, 0.42);
    for (x, z) in [(-4.0, -10.6), (4.4, -10.6), (12.6, -10.6), (-12.2, -10.6)] {
        block(kit, r, size(0.22, 7.0, 0.22), post, at(x, 3.5, z));
        block(kit, r, size(1.8, 0.12, 0.12), post, at(x, 6.3, z));
    }
    for (dx, y) in [(-0.7, 6.4), (0.7, 6.4)] {
        block(kit, r, size(40.0, 0.03, 0.03), BLACK, at(dx, y, -10.6));
    }
}

/// Down since that evening; at the end of the rain they go up.
fn barriers(kit: &mut Kit) {
    let r = facing(kit, here);
    for side in [-1.0f32, 1.0] {
        let x = side * 3.0;
        block(kit, r, size(0.2, 3.3, 0.2), BLACK, at(x, 1.65, -6.4));
        for turn in [-0.6, 0.6] {
            let cross = at(x, 3.05, -6.26).with_rotation(Quat::from_rotation_z(turn));
            block(kit, r, size(1.3, 0.2, 0.06), YELLOW, cross);
        }
        block(kit, r, size(1.0, 0.42, 0.14), BLACK, at(x, 2.35, -6.3));
        block(kit, r, size(0.5, 0.9, 0.5), YELLOW, at(x, 0.45, -6.4));
    }
    let lamp = || Cylinder::new(0.15, 0.06).mesh().resolution(12).build();
    let facing_us = Quat::from_rotation_x(FRAC_PI_2);
    let closed = facing(kit, |s| here(s) && !s.one_star());
    let open = facing(kit, |s| s.one_star());
    for side in [-1.0f32, 1.0] {
        for dx in [-0.26, 0.26] {
            let spot = at(side * 3.0 + dx, 2.35, -6.2).with_rotation(facing_us);
            shining(kit, closed, lamp(), Color::srgb(1.0, 0.26, 0.20), spot);
            shining(kit, open, lamp(), Color::srgb(0.34, 0.12, 0.13), spot);
        }
        for i in 0..5 {
            let color = if i % 2 == 0 { YELLOW } else { BLACK };
            let out = 0.35 + i as f32 * 0.56;
            let down = at(side * (3.0 - out), 1.05, -6.35);
            block(kit, closed, size(0.56, 0.16, 0.1), color, down);
            let up = at(side * 3.0, 1.05 + out, -6.35);
            block(kit, open, size(0.16, 0.56, 0.1), color, up);
        }
    }
    // One star, for the first time.
    let sky = Quat::from_rotation_y(FRAC_PI_4) * size(0.12, 0.0, -1.0);
    let star = root(
        kit,
        CROSSING + sky * 16.0 + Vec3::Y * 7.3,
        FRAC_PI_4,
        1.0,
        |s| s.one_star(),
    );
    let glow = Color::srgb(1.0, 0.95, 0.72);
    for turn in [0.0, FRAC_PI_2, FRAC_PI_4, -FRAC_PI_4] {
        let long = if turn.abs() == FRAC_PI_4 { 0.7 } else { 1.5 };
        let ray = Transform::from_rotation(Quat::from_rotation_z(turn));
        shining(kit, star, Cuboid::new(long, 0.13, 0.05).into(), glow, ray);
    }
    let core = Sphere::new(0.26).mesh().ico(1).unwrap();
    shining(kit, star, core, glow, Transform::default());
}

/// The shop at the corner that is never closed.
fn always_open(kit: &mut Kit) {
    let r = facing(kit, here);
    let (x, z) = (-7.2, -5.6);
    block(kit, r, size(5.6, 3.0, 3.0), WALL, at(x, 1.5, z));
    block(kit, r, size(6.0, 0.25, 3.5), PAVED, at(x, 3.1, z));
    for (y, color) in [
        (2.82, Color::srgb(0.30, 0.66, 0.48)),
        (2.62, Color::srgb(0.98, 0.96, 0.90)),
        (2.42, Color::srgb(0.94, 0.54, 0.24)),
    ] {
        block(kit, r, size(5.7, 0.2, 0.3), color, at(x, y, z + 1.55));
    }
    let bright = Color::srgb(1.0, 0.95, 0.80);
    for (dx, wide) in [(-1.7, 1.9), (1.7, 1.9), (0.0, 1.2)] {
        let pane = Cuboid::new(wide, 1.9, 0.06).into();
        shining(kit, r, pane, bright, at(x + dx, 1.25, z + 1.53));
    }
    // Shelves behind the glass, and a pile of baskets.
    for (dx, y, color) in [
        (-2.1, 0.7, RED),
        (-1.5, 0.7, YELLOW),
        (-1.8, 1.5, BLUE),
        (1.4, 0.7, Color::srgb(0.42, 0.66, 0.36)),
        (2.0, 0.7, RED),
        (1.8, 1.5, YELLOW),
    ] {
        block(
            kit,
            r,
            size(0.42, 0.42, 0.08),
            color,
            at(x + dx, y, z + 1.6),
        );
    }
    block(kit, r, size(0.1, 1.9, 0.1), PAVED, at(x, 1.25, z + 1.58));
}

/// The second on the left behind the crossing, here right beside it.
fn umbrella_shop(kit: &mut Kit) {
    let r = facing(kit, here);
    let (x, z) = (6.6, -5.9);
    block(
        kit,
        r,
        size(5.0, 2.7, 2.8),
        PLANK.darker(0.06),
        at(x, 1.35, z),
    );
    let slope =
        |side: f32| at(x, 3.2, z + side * 0.85).with_rotation(Quat::from_rotation_x(side * 0.55));
    for side in [-1.0, 1.0] {
        block(kit, r, size(5.6, 0.18, 2.3), BLUE.darker(0.12), slope(side));
    }
    let pane = Cuboid::new(1.5, 1.2, 0.06).into();
    let lamp = Color::srgb(1.0, 0.84, 0.56);
    shining(kit, r, pane, lamp, at(x + 1.2, 1.35, z + 1.42));
    block(
        kit,
        r,
        size(1.2, 2.0, 0.08),
        BEAM,
        at(x - 1.0, 1.0, z + 1.42),
    );
    block(
        kit,
        r,
        size(1.6, 0.1, 0.1),
        BEAM,
        at(x + 1.2, 1.35, z + 1.47),
    );
    // Half of what was written on the sign has been washed away.
    let sign = at(x - 0.2, 2.45, z + 1.6);
    block(
        kit,
        r,
        size(2.6, 0.62, 0.1),
        Color::srgb(0.93, 0.88, 0.74),
        sign,
    );
    for (dx, wide) in [(-0.95, 0.42), (-0.4, 0.34)] {
        let ink = sign.mul_transform(at(dx, 0.0, 0.07));
        block(kit, r, size(wide, 0.36, 0.02), BLUE, ink);
    }
    // The stand: clean and empty, until he is home.
    let (sx, sz) = (x - 2.1, z + 1.9);
    for y in [0.2, 0.85] {
        for (dx, dz, w, d) in [
            (0.0, 0.3, 1.5, 0.08),
            (0.0, -0.3, 1.5, 0.08),
            (0.71, 0.0, 0.08, 0.66),
            (-0.71, 0.0, 0.08, 0.66),
        ] {
            block(kit, r, size(w, 0.08, d), STEEL, at(sx + dx, y, sz + dz));
        }
    }
    for (dx, dz) in [(-0.71, 0.3), (0.71, 0.3), (-0.71, -0.3), (0.71, -0.3)] {
        block(
            kit,
            r,
            size(0.08, 0.9, 0.08),
            STEEL,
            at(sx + dx, 0.45, sz + dz),
        );
    }
    let after = facing(kit, |s| s.one_star());
    let lean = Quat::from_rotation_z(0.12);
    child(kit, after, UMBRELLA, size(sx - 0.42, 0.1, sz), 1.0, lean);
    cat(kit, after, at(sx + 0.25, 0.9, sz));
}

/// Orange, round, and very pleased with itself.
fn cat(kit: &mut Kit, of: Entity, place: Transform) {
    let fur = Color::srgb(0.95, 0.60, 0.26);
    let pale = Color::srgb(0.99, 0.92, 0.82);
    let ball = kit.meshes.add(Sphere::new(0.5).mesh().ico(2).unwrap());
    let ear = kit.meshes.add(Cone::new(0.1, 0.18).mesh().resolution(4));
    let mut put = |mesh: &Handle<Mesh>, color: Color, x: f32, y: f32, z: f32, s: Vec3| {
        let mat = kit.mat(color);
        kit.commands.spawn((
            Mesh3d(mesh.clone()),
            MeshMaterial3d(mat),
            place * at(x, y, z).with_scale(s),
            ChildOf(of),
        ));
    };
    put(&ball, fur, 0.0, 0.24, 0.0, size(0.56, 0.54, 0.60));
    put(&ball, pale, 0.0, 0.20, 0.16, size(0.36, 0.40, 0.34));
    put(&ball, fur, 0.0, 0.60, 0.08, size(0.46, 0.40, 0.42));
    put(&ball, pale, 0.0, 0.54, 0.24, size(0.20, 0.14, 0.14));
    for side in [-1.0, 1.0] {
        put(&ear, fur, side * 0.13, 0.83, 0.06, Vec3::ONE);
        put(&ball, BLACK, side * 0.09, 0.63, 0.27, Vec3::splat(0.055));
        put(&ball, pale, side * 0.1, 0.04, 0.26, size(0.14, 0.1, 0.18));
    }
    put(&ball, fur, 0.30, 0.08, 0.12, size(0.16, 0.14, 0.5));
}

/// Other people's windows, on the far side of the rails.
fn houses(kit: &mut Kit) {
    let r = facing(kit, here);
    let warm = Color::srgb(0.98, 0.80, 0.50);
    for (i, (x, tall)) in [
        (-14.5, 4.2),
        (-10.2, 3.2),
        (-6.4, 4.6),
        (6.2, 3.4),
        (10.4, 4.8),
        (15.0, 3.6),
    ]
    .into_iter()
    .enumerate()
    {
        let z = -14.0 - (i % 2) as f32;
        let wall = Color::srgb(0.40, 0.42, 0.52).darker((i % 3) as f32 * 0.04);
        block(kit, r, size(3.6, tall, 3.0), wall, at(x, tall / 2.0, z));
        let top = at(x, tall + 0.15, z);
        block(kit, r, size(4.0, 0.3, 3.4), BLUE.darker(0.26), top);
        for dx in [-0.9, 0.8] {
            let pane = Cuboid::new(0.7, 0.7, 0.05).into();
            if (i + (dx > 0.0) as usize) % 3 != 0 {
                shining(kit, r, pane, warm, at(x + dx, tall * 0.62, z + 1.53));
            }
        }
    }
    let hedge = Color::srgb(0.20, 0.34, 0.30);
    for i in 0..18 {
        let x = -26.0 + i as f32 * 3.0;
        if x.abs() > 3.0 {
            block(kit, r, size(2.8, 1.0, 0.8), hedge, at(x, 0.5, -11.6));
        }
    }
}

/// Everything that was ever sent back, on the ground.
fn papers(kit: &mut Kit) {
    let r = facing(kit, |s| here(s) && s.during("papers8", "clear8"));
    for i in 0..46 {
        let k = i as f32;
        let (a, far) = (k * 2.4, 1.4 + (k * 0.37).fract() * 5.2);
        let (x, z) = (a.cos() * far, a.sin() * far * 0.7 - 1.6);
        let turn = Quat::from_rotation_y(k * 1.3) * Quat::from_rotation_x(0.12 * k.sin());
        let color = Color::srgb(0.97, 0.95, 0.88).darker((i % 3) as f32 * 0.04);
        let sheet = at(x, 0.05 + (i % 4) as f32 * 0.02, z).with_rotation(turn);
        block(kit, r, size(0.42, 0.02, 0.56), color, sheet);
        let mark = sheet.mul_transform(at(0.08, 0.015, 0.14));
        block(kit, r, size(0.15, 0.01, 0.15), RED, mark);
    }
}

/// The drops stand still, wherever the hero goes, and at last they fall.
pub fn hold_the_rain(
    game: Res<Game>,
    time: Res<Time>,
    mut drops: Query<(&Raindrop, &mut Transform, &mut Visibility)>,
    mut fallen: Local<f32>,
) {
    let g = &game.0;
    let rain = g.story.rain_behind_the_door().filter(|_| in_village(g));
    match rain {
        Some(true) => *fallen += time.delta_secs() * 1.2,
        Some(false) => *fallen = 0.0,
        None => {}
    }
    let turn = Quat::from_rotation_y(FRAC_PI_4);
    for (d, mut t, mut visible) in &mut drops {
        visible.set_if_neq(if rain.is_some() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        if rain.is_none() {
            continue;
        }
        let part = |k: f32| (d.0 as f32 * k).fract();
        let high = 1.0 - (part(0.618) + *fallen).fract();
        let spot = Vec3::new(part(0.754) - 0.5, high, part(0.569) - 0.6);
        t.translation = CROSSING + turn * (spot * ROOM);
        // Each of them trembles a little: it would like to fall.
        let still = (time.elapsed_secs() * 1.4 + d.0 as f32).sin() * 0.03;
        t.translation.y += if *fallen == 0.0 { still } else { 0.0 };
        t.rotation = Quat::from_rotation_y(part(0.31) * PI);
    }
}
