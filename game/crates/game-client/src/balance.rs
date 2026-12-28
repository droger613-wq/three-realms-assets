//! The great scale of the last chapter: leaning, on its knees, and what it is
//! turned into afterwards; the stamps before it, the last dinner, and a door
//! that is no larger than anyone needs.
use crate::{
    capital::light,
    fair::{block, child, root, BEAM, PLANK},
    lane::EnemyMarker,
    rain::CROSSING,
    scene::LANE_X,
    scene::{Kit, FLOWERS},
    summit::SUMMIT,
    temple::TEMPLE,
    Game,
};
use bevy::prelude::*;
use game_core::{
    story::{Fight, Ground, Scales, Story},
    world::Village,
};
use std::f32::consts::{FRAC_PI_4, TAU};

const GOLD: Color = Color::srgb(0.86, 0.68, 0.32);
const MARBLE: Color = Color::srgb(0.86, 0.86, 0.90);
const VIOLET: Color = Color::srgb(0.32, 0.20, 0.46);
const RED: Color = Color::srgb(0.80, 0.28, 0.24);
const PAPER: Color = Color::srgb(0.98, 0.95, 0.86);
const STEW: &str = "models/products/hot_stew_pot.glb";
const LANTERN: &str = "models/props/wooden_lantern.glb";
/// How far the beam goes down when only one colour hits it.
const STEEP: f32 = 0.5;
const ARM: f32 = 1.45;

/// The beam of the great scale on the lane, and the two bowls under it.
#[derive(Component)]
pub struct Beam;
#[derive(Component)]
pub struct Bowl(f32);

type Kind = fn(&Story) -> bool;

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
    let old: Kind = |s| s.ground() == Ground::Temple && s.great_scale().is_none();
    great(&mut kit, old, 6.2, 0.07, false);
    let leaning: Kind = |s| s.great_scale() == Some(Scales::Leaning);
    great(&mut kit, leaning, 6.2, 0.2, true);
    let resting: Kind = |s| s.great_scale() == Some(Scales::Resting);
    great(&mut kit, resting, 3.4, 0.0, true);
    great(&mut kit, |s| ending(s, 0), 6.2, 0.0, false);
    endings(&mut kit);
    let doors: [(Vec3, Kind); 5] = [
        (in_the_hall(2.1, -2.2), |s| door(s, Ground::Temple)),
        (SUMMIT + Vec3::new(-3.6, 0.0, -3.6), |s| {
            door(s, Ground::Summit)
        }),
        (home(Vec3::ZERO, Ground::Village), |s| {
            door(s, Ground::Village)
        }),
        (home(crate::den::DEN, Ground::Den), |s| door(s, Ground::Den)),
        (home(crate::shrine::HILL, Ground::Shrine), |s| {
            door(s, Ground::Shrine)
        }),
    ];
    for (at, when) in doors {
        little_door(&mut kit, at, when);
    }
    dinner(&mut kit);
    lane_in_the_rain(&mut kit);
    lane_in_the_hall(&mut kit);
    waiting_stamps(&mut kit);
}
fn door(s: &Story, on: Ground) -> bool {
    s.little_door() && s.ground() == on
}
fn home(base: Vec3, ground: Ground) -> Vec3 {
    let (x, z) = Village::little_door(ground).unwrap_or_default();
    base + Vec3::new(x, 0.0, z)
}
fn ending(s: &Story, which: u8) -> bool {
    s.great_scale() == Some(Scales::Ending(which))
}
/// The hall faces the camera: x to the right, z towards it.
fn in_the_hall(x: f32, z: f32) -> Vec3 {
    TEMPLE + Quat::from_rotation_y(FRAC_PI_4) * Vec3::new(x, 0.0, z)
}
fn hall(kit: &mut Kit, when: Kind) -> Entity {
    root(kit, TEMPLE, FRAC_PI_4, 1.0, when)
}
fn at(x: f32, y: f32, z: f32) -> Transform {
    Transform::from_xyz(x, y, z)
}
fn size(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}
fn put(kit: &mut Kit, of: Entity, mesh: Mesh, color: Color, at: Transform) {
    let mesh = kit.meshes.add(mesh);
    let mat = kit.mat(color);
    kit.commands
        .spawn((Mesh3d(mesh), MeshMaterial3d(mat), at, ChildOf(of)));
}
fn round(r: f32, h: f32) -> Mesh {
    Cylinder::new(r, h).mesh().resolution(12).build()
}

/// The great scale behind the old throne.
fn great(kit: &mut Kit, when: Kind, high: f32, lean: f32, cracked: bool) {
    let r = hall(kit, when);
    let z = -7.0;
    put(kit, r, round(1.3, 0.4), MARBLE, at(0.0, 0.2, z));
    put(kit, r, round(0.22, high), GOLD, at(0.0, high / 2.0, z));
    let beam = at(0.0, high, z).with_rotation(Quat::from_rotation_z(lean));
    block(kit, r, size(7.4, 0.26, 0.26), GOLD, beam);
    let ball = Sphere::new(0.42).mesh().ico(1).expect("few faces");
    put(kit, r, ball, GOLD, at(0.0, high + 0.1, z));
    for side in [-1.0f32, 1.0] {
        let (x, y) = (side * 3.6 * lean.cos(), high + side * 3.6 * lean.sin());
        let bowl = (y - 1.5).max(0.45);
        put(
            kit,
            r,
            round(0.04, y - bowl),
            GOLD,
            at(x, (y + bowl) / 2.0, z),
        );
        put(kit, r, round(1.1, 0.16), GOLD, at(x, bowl, z));
    }
    if cracked {
        // From the top to the foot, where nobody ever looked.
        for i in 0..5 {
            let turn = if i % 2 == 0 { 0.5 } else { -0.5 };
            let piece = at(0.0, high * (0.18 + i as f32 * 0.17), z + 0.21)
                .with_rotation(Quat::from_rotation_z(turn));
            block(kit, r, size(0.07, high * 0.19, 0.06), VIOLET, piece);
        }
    }
}

/// A chair in the middle, a book without a last page, or simply no scale.
fn endings(kit: &mut Kit) {
    let r = hall(kit, |s| ending(s, 0));
    let z = -1.5;
    for (x, dz) in [(-0.42, 0.36), (0.42, 0.36), (-0.42, -0.36), (0.42, -0.36)] {
        block(kit, r, size(0.13, 0.6, 0.13), BEAM, at(x, 0.3, z + dz));
    }
    block(kit, r, size(1.05, 0.13, 0.95), PLANK, at(0.0, 0.62, z));
    let cushion = size(0.86, 0.14, 0.76);
    block(kit, r, cushion, RED, at(0.0, 0.75, z + 0.03));
    for y in [1.15, 1.6] {
        block(kit, r, size(1.0, 0.24, 0.1), PLANK, at(0.0, y, z - 0.42));
    }
    for x in [-0.45, 0.45] {
        block(kit, r, size(0.12, 1.3, 0.12), BEAM, at(x, 1.2, z - 0.42));
    }

    let r = hall(kit, |s| ending(s, 1));
    // The new one: wood, two equal bowls, and nothing written on it.
    let back = -7.0;
    put(kit, r, round(1.3, 0.4), PLANK, at(0.0, 0.2, back));
    block(kit, r, size(0.4, 5.4, 0.4), BEAM, at(0.0, 2.7, back));
    block(kit, r, size(7.0, 0.34, 0.34), PLANK, at(0.0, 5.4, back));
    for x in [-3.3, 3.3] {
        put(kit, r, round(0.05, 1.5), BEAM, at(x, 4.7, back));
        let bowl = Sphere::new(1.1).mesh().ico(2).expect("few faces");
        let low = at(x, 3.95, back).with_scale(size(1.0, 0.3, 1.0));
        put(kit, r, bowl, PLANK, low);
    }
    block(kit, r, size(0.3, 1.0, 0.3), BEAM, at(0.0, 0.5, z));
    let tilt = Quat::from_rotation_x(0.55);
    let desk = at(0.0, 1.08, z).with_rotation(tilt);
    block(kit, r, size(1.7, 0.1, 1.1), PLANK, desk);
    for side in [-1.0, 1.0] {
        let page = desk.mul_transform(
            at(side * 0.38, 0.12, 0.0).with_rotation(Quat::from_rotation_z(side * 0.1)),
        );
        block(kit, r, size(0.74, 0.08, 0.92), PAPER, page);
        for i in 0..4 {
            // A few names, and a lot of room.
            if side < 0.0 || i == 0 {
                let ink = page.mul_transform(at(-0.05, 0.05, -0.3 + i as f32 * 0.17));
                block(kit, r, size(0.46, 0.02, 0.05), VIOLET, ink);
            }
        }
    }

    let r = hall(kit, |s| ending(s, 2));
    for i in 0..9 {
        let a = i as f32 * TAU / 9.0;
        let spot = size(a.cos() * 2.6, 0.0, a.sin() * 1.1 - 6.6);
        child(kit, r, FLOWERS, spot, 1.1, Quat::from_rotation_y(a));
    }
    put(kit, r, round(1.3, 0.4), MARBLE, at(0.0, 0.2, back));
    for x in [-1.3, 1.3] {
        child(kit, r, LANTERN, size(x, 0.0, -1.7), 1.3, Quat::IDENTITY);
    }
}

/// Wood, a round top, a knob, and light behind it.
fn little_door(kit: &mut Kit, place: Vec3, when: Kind) {
    let r = root(kit, place, FRAC_PI_4, 1.0, when);
    for x in [-0.72, 0.72] {
        block(kit, r, size(0.2, 2.1, 0.34), BEAM, at(x, 1.05, 0.0));
    }
    block(kit, r, size(1.8, 0.2, 0.42), BEAM, at(0.0, 2.2, 0.0));
    block(kit, r, size(1.2, 0.18, 0.38), BEAM, at(0.0, 2.38, 0.0));
    block(kit, r, size(1.9, 0.12, 0.9), MARBLE, at(0.0, 0.06, 0.2));
    // Somewhere it has just stopped raining.
    light(
        kit,
        r,
        Cuboid::new(1.24, 2.0, 0.04).into(),
        at(0.0, 1.1, -0.06),
    );
    let hinge = at(-0.62, 0.0, 0.08).with_rotation(Quat::from_rotation_y(-0.95));
    let blue = Color::srgb(0.30, 0.52, 0.76);
    let leaf = hinge.mul_transform(at(0.6, 1.1, 0.0));
    block(kit, r, size(1.2, 1.96, 0.1), blue, leaf);
    for y in [0.65, 1.55] {
        let panel = hinge.mul_transform(at(0.6, y, 0.06));
        block(kit, r, size(0.8, 0.62, 0.03), blue.darker(0.07), panel);
    }
    let knob = Sphere::new(0.08).mesh().ico(1).expect("few faces");
    put(kit, r, knob, GOLD, hinge.mul_transform(at(1.05, 1.05, 0.1)));
}

/// Two long tables, with the fire between them.
fn dinner(kit: &mut Kit) {
    let r = root(kit, SUMMIT, FRAC_PI_4, 1.0, |s| s.dinner());
    let cloth = Color::srgb(0.95, 0.92, 0.84);
    for side in [-1.0, 1.0] {
        let (x, z) = (side * 3.5, -0.58);
        block(kit, r, size(4.3, 0.12, 0.9), PLANK, at(x, 0.72, z));
        block(kit, r, size(4.32, 0.02, 0.4), cloth, at(x, 0.79, z));
        for dx in [-1.9, 1.9] {
            block(kit, r, size(0.16, 0.7, 0.7), BEAM, at(x + dx, 0.36, z));
        }
        for dx in [-1.0, 1.1] {
            child(kit, r, STEW, size(x + dx, 0.79, z), 0.45, Quat::IDENTITY);
        }
        for i in 0..5 {
            let bowl = at(x - 1.75 + i as f32 * 0.85, 0.84, z + 0.3);
            put(kit, r, round(0.13, 0.1), GOLD.lighter(0.1), bowl);
        }
        let lamp = Sphere::new(0.12).mesh().into();
        light(kit, r, lamp, at(x, 0.95, z));
    }
}

pub fn lane_floor(fight: Fight) -> Color {
    if fight == Fight::Scale {
        Color::srgb(0.55, 0.56, 0.70)
    } else {
        Color::srgb(0.40, 0.42, 0.50)
    }
}
/// The street of the crossing, seen from the side.
fn lane_in_the_rain(kit: &mut Kit) {
    let base = Vec3::X * LANE_X;
    let r = root(kit, base, 0.0, 1.0, |s| s.fight() == Some(Fight::Stamps));
    let road = Color::srgb(0.27, 0.29, 0.36);
    block(kit, r, size(70.0, 0.05, 3.4), road, at(12.0, 0.02, 0.0));
    for i in 0..14 {
        let line = at(-8.0 + i as f32 * 2.4, 0.05, 1.45);
        block(kit, r, size(1.2, 0.02, 0.12), PAPER, line);
    }
    let dark = Color::srgb(0.22, 0.24, 0.32);
    for i in 0..8 {
        let (x, tall) = (-8.0 + i as f32 * 4.2, 2.6 + (i * 5 % 3) as f32 * 0.7);
        let wall = dark.lighter(0.06 + (i % 2) as f32 * 0.03);
        block(kit, r, size(3.6, tall, 2.4), wall, at(x, tall / 2.0, -5.4));
        block(kit, r, size(4.0, 0.25, 2.8), dark, at(x, tall + 0.1, -5.4));
        for dx in [-0.8, 0.8] {
            if (i + (dx > 0.0) as usize) % 3 != 0 {
                let pane = Cuboid::new(0.8, 0.8, 0.06).into();
                light(kit, r, pane, at(x + dx, tall * 0.55, -4.17));
            }
        }
    }
    for x in [1.6, 8.8] {
        block(kit, r, size(0.12, 3.4, 0.12), dark, at(x, 1.7, -2.4));
        block(kit, r, size(0.12, 0.12, 0.9), dark, at(x, 3.4, -2.0));
        light(kit, r, Sphere::new(0.2).mesh().into(), at(x, 3.25, -1.6));
        let glow = PointLight {
            color: Color::srgb(1.0, 0.86, 0.64),
            intensity: 900_000.0,
            range: 12.0,
            ..default()
        };
        kit.commands.spawn((glow, at(x, 3.0, -0.4), ChildOf(r)));
    }
    for i in 0..90 {
        let part = |k: f32| (i as f32 * k).fract();
        let drop = at(
            part(0.754) * 20.0 - 4.0,
            part(0.618) * 5.0 + 0.3,
            part(0.569) * 6.0 - 3.6,
        );
        block(
            kit,
            r,
            size(0.03, 0.24, 0.03),
            Color::srgb(0.78, 0.90, 1.0),
            drop,
        );
    }
}
/// Between the pillars of the hall.
fn lane_in_the_hall(kit: &mut Kit) {
    let base = Vec3::X * LANE_X;
    let r = root(kit, base, 0.0, 1.0, |s| s.fight() == Some(Fight::Scale));
    let slab = MARBLE.darker(0.06);
    block(kit, r, size(70.0, 0.05, 3.6), slab, at(12.0, 0.02, 0.0));
    for z in [-1.85, 1.85] {
        block(kit, r, size(70.0, 0.07, 0.14), GOLD, at(12.0, 0.03, z));
    }
    let far = Color::srgb(0.34, 0.34, 0.52);
    block(kit, r, size(70.0, 0.5, 2.0), far, at(12.0, 0.25, -5.6));
    for i in 0..9 {
        let x = -7.0 + i as f32 * 3.6;
        put(kit, r, round(0.45, 6.0), MARBLE, at(x, 3.0, -3.8));
        for y in [0.16, 5.4] {
            block(kit, r, size(1.25, 0.32, 1.25), MARBLE, at(x, y, -3.8));
        }
        if i % 2 == 0 {
            let lamp = Sphere::new(0.17).mesh().into();
            light(kit, r, lamp, at(x + 1.8, 2.5, -3.8));
        }
    }
}

/// Three of them in a row, before they have made up their minds.
fn waiting_stamps(kit: &mut Kit) {
    for (i, (x, z)) in [(-1.9, -6.3), (0.0, -6.9), (1.9, -6.3)]
        .into_iter()
        .enumerate()
    {
        let place = CROSSING + Quat::from_rotation_y(FRAC_PI_4) * size(x, 0.0, z);
        let turn = FRAC_PI_4 + (i as f32 - 1.0) * -0.15;
        let when: Kind = |s| s.ground() == Ground::Crossing && s.step == "stamp8";
        let r = root(kit, place, turn, 1.0, when);
        for (mesh, color, at) in stamp() {
            put(kit, r, mesh, color, at);
        }
    }
}
/// A wooden grip, a red foot, and two small eyes: it only does its job.
fn stamp() -> Vec<(Mesh, Color, Transform)> {
    let wood = Color::srgb(0.66, 0.44, 0.28);
    let ball = |r: f32| Sphere::new(r).mesh().ico(2).expect("few faces");
    let mut parts = vec![
        (Cuboid::new(1.3, 0.2, 1.1).into(), RED, at(0.0, 0.18, 0.0)),
        (Cuboid::new(1.4, 0.55, 1.2).into(), wood, at(0.0, 0.54, 0.0)),
        (round(0.24, 0.7), wood.darker(0.06), at(0.0, 1.1, 0.0)),
        (ball(0.42), wood, at(0.0, 1.6, 0.0)),
        (
            Cuboid::new(0.9, 0.3, 0.04).into(),
            PAPER,
            at(0.0, 0.54, 0.61),
        ),
    ];
    for x in [-0.22, 0.22] {
        let eye = at(x, 0.55, 0.63).with_scale(size(1.0, 1.3, 0.5));
        parts.push((ball(0.07), VIOLET.darker(0.12), eye));
        let foot = at(x * 1.7, 0.06, 0.12);
        parts.push((Cuboid::new(0.3, 0.14, 0.5).into(), wood.darker(0.14), foot));
    }
    parts
}

/// Puts the stamps and the great scale together on the lane.
pub fn put_together(
    mut commands: Commands,
    game: Res<Game>,
    foes: Query<Entity, Added<EnemyMarker>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
) {
    let fight = game.0.story.fight();
    for foe in &foes {
        let mut paint = |mesh: Mesh, color: Color| {
            let mat = mats.add(StandardMaterial {
                base_color: color,
                perceptual_roughness: 0.6,
                ..default()
            });
            (Mesh3d(meshes.add(mesh)), MeshMaterial3d(mat))
        };
        if fight == Some(Fight::Stamps) {
            let parts = stamp().into_iter().map(|(m, c, at)| (paint(m, c), at));
            let parts = Vec::from_iter(parts);
            commands.entity(foe).with_children(|f| {
                for part in parts {
                    f.spawn(part);
                }
            });
        }
        if fight != Some(Fight::Scale) {
            continue;
        }
        let ball = |r: f32| Sphere::new(r).mesh().ico(2).expect("few faces");
        // Its side is what matters: turned all the way to the player.
        let turned = Transform::from_rotation(Quat::from_rotation_y(1.12));
        let mut still = vec![
            (paint(round(0.95, 0.3), MARBLE), at(0.0, 0.15, 0.0)),
            (paint(round(0.6, 0.3), GOLD), at(0.0, 0.42, 0.0)),
            (paint(round(0.17, 2.7), GOLD), at(0.0, 1.7, 0.0)),
        ];
        for i in 0..4 {
            let bend = if i % 2 == 0 { 0.5 } else { -0.5 };
            let piece =
                at(0.0, 0.95 + i as f32 * 0.5, 0.16).with_rotation(Quat::from_rotation_z(bend));
            still.push((paint(Cuboid::new(0.06, 0.58, 0.06).into(), VIOLET), piece));
        }
        let beam = paint(Cuboid::new(ARM * 2.0 + 0.2, 0.17, 0.17).into(), GOLD);
        let head = paint(ball(0.34), GOLD);
        let eyes = [-0.13, 0.13].map(|x| {
            let eye = at(x, 0.06, 0.29).with_scale(size(1.0, 1.4, 0.6));
            (paint(ball(0.055), VIOLET.darker(0.12)), eye)
        });
        let bowls = [-1.0f32, 1.0].map(|side| {
            let dish = Transform::from_scale(size(1.0, 0.34, 1.0));
            (
                side,
                (paint(round(0.03, 0.95), GOLD), at(0.0, 0.5, 0.0)),
                (paint(ball(0.62), GOLD), dish),
            )
        });
        commands.entity(foe).with_children(|f| {
            f.spawn((turned, Visibility::default())).with_children(|s| {
                for part in still {
                    s.spawn(part);
                }
                s.spawn((at(0.0, PIVOT, 0.0), Visibility::default(), Beam))
                    .with_children(|b| {
                        b.spawn(beam);
                        b.spawn((head, at(0.0, 0.12, 0.0)));
                        for eye in eyes {
                            b.spawn(eye);
                        }
                    });
                for (side, line, dish) in bowls {
                    s.spawn((Transform::default(), Visibility::default(), Bowl(side)))
                        .with_children(|b| {
                            b.spawn(line);
                            b.spawn(dish);
                        });
                }
            });
        });
    }
}
const PIVOT: f32 = 3.0;

/// The beam goes down on the side that is hit, the bowls hang from its ends.
pub fn lean_over(
    game: Res<Game>,
    time: Res<Time>,
    mut beam: Query<&mut Transform, (With<Beam>, Without<Bowl>)>,
    mut bowls: Query<(&Bowl, &mut Transform)>,
    mut angle: Local<f32>,
) {
    let Some(tilt) = game.0.battle.as_ref().and_then(|b| b.tilt) else {
        *angle = 0.0;
        return;
    };
    let goal = -tilt.side() * STEEP;
    *angle += (goal - *angle) * (time.delta_secs() * 5.0).min(1.0);
    let now = *angle + (time.elapsed_secs() * 1.3).sin() * 0.035;
    for mut t in &mut beam {
        t.rotation = Quat::from_rotation_z(now);
    }
    for (b, mut t) in &mut bowls {
        let end = Vec2::from_angle(now) * ARM * b.0;
        t.translation = Vec3::new(end.x, PIVOT + end.y - 0.98, 0.0);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bowls_stay_above_the_ground() {
        assert!(PIVOT - ARM * STEEP.sin() - 0.98 - 0.62 * 0.34 > 0.5);
    }
}
