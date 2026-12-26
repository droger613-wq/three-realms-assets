//! The hall between two lives: two doors, an empty throne and the great scale.
use crate::scene::Kit;
use bevy::prelude::*;
use std::f32::consts::FRAC_PI_4;

/// Centre of the hall in the world.
pub const TEMPLE: Vec3 = Vec3::new(-400.0, 0.0, 400.0);
/// Where the camera looks: between the doors.
pub const DOORS: Vec3 = Vec3::new(-2.6, 1.6, -2.6);
pub const DARK: Color = Color::srgb(0.16, 0.16, 0.30);
const DOOR: Vec2 = Vec2::new(1.9, 3.3);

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
    let marble = kit.mat(Color::srgb(0.86, 0.86, 0.90));
    let floor = kit.mat(Color::srgb(0.62, 0.63, 0.74));
    let slate = kit.mat(Color::srgb(0.30, 0.27, 0.38));
    let worn = kit.mat(Color::srgb(0.52, 0.48, 0.46));
    let gold = kit.mat(Color::srgb(0.86, 0.68, 0.32));
    let glow = |color| StandardMaterial {
        base_color: color,
        unlit: true,
        ..default()
    };
    let light = kit.mats.add(glow(Color::srgb(3.2, 2.9, 1.9)));
    let dark = kit.mats.add(glow(Color::srgb(0.10, 0.05, 0.17)));
    let violet = kit.mats.add(glow(Color::srgb(1.3, 0.7, 2.2)));

    // Everything is laid out facing the camera: x to the right, z towards it.
    let hall = Transform::from_translation(TEMPLE).with_rotation(Quat::from_rotation_y(FRAC_PI_4));
    let mut put = |mesh: Mesh, mat: &Handle<StandardMaterial>, at: Vec3, tilt: f32| {
        let place = Transform::from_translation(at).with_rotation(Quat::from_rotation_z(tilt));
        kit.commands.spawn((
            Mesh3d(kit.meshes.add(mesh)),
            MeshMaterial3d(mat.clone()),
            hall * place,
        ));
    };
    let block = |x: f32, y: f32, z: f32| Mesh::from(Cuboid::new(x, y, z));
    let round = |r: f32, h: f32| Cylinder::new(r, h).mesh().resolution(12).build();
    let at = Vec3::new;

    put(
        Cylinder::new(9.5, 0.4).mesh().resolution(10).build(),
        &floor,
        at(0.0, -0.2, -2.0),
        0.0,
    );
    put(
        Cylinder::new(3.0, 0.04).mesh().resolution(24).build(),
        &marble,
        at(0.0, 0.02, 1.7),
        0.0,
    );
    for (x, frame, inside, edge) in [
        (-3.9, &marble, &light, &gold),
        (3.9, &slate, &dark, &violet),
    ] {
        let z = -3.4;
        put(
            block(DOOR.x, DOOR.y, 0.1),
            inside,
            at(x, DOOR.y / 2.0, z),
            0.0,
        );
        for side in [-1.0, 1.0] {
            let post = x + side * (DOOR.x / 2.0 + 0.2);
            put(
                block(0.4, DOOR.y, 0.6),
                frame,
                at(post, DOOR.y / 2.0, z),
                0.0,
            );
            let line = x + side * (DOOR.x / 2.0 - 0.04);
            put(
                block(0.08, DOOR.y, 0.2),
                edge,
                at(line, DOOR.y / 2.0, z + 0.06),
                0.0,
            );
        }
        put(
            block(DOOR.x + 1.2, 0.45, 0.8),
            frame,
            at(x, DOOR.y + 0.22, z),
            0.0,
        );
        put(
            block(DOOR.x + 0.4, 0.3, 0.7),
            frame,
            at(x, DOOR.y + 0.58, z),
            0.0,
        );
        put(
            block(DOOR.x + 0.9, 0.16, 1.0),
            frame,
            at(x, 0.08, z + 0.6),
            0.0,
        );
    }
    // The throne nobody has sat on for a long time.
    let z = -3.6;
    put(block(2.7, 0.3, 2.0), &worn, at(0.0, 0.15, z), 0.0);
    put(block(1.4, 0.5, 1.0), &worn, at(0.0, 0.55, z), 0.0);
    put(block(1.4, 1.7, 0.28), &worn, at(-0.04, 1.6, z - 0.4), 0.05);
    put(block(0.26, 0.4, 1.0), &worn, at(-0.7, 1.0, z), 0.0);
    // One arm has fallen off.
    put(block(0.26, 0.4, 0.8), &worn, at(1.25, 0.45, z + 0.5), 0.5);
    put(block(0.5, 0.12, 0.1), &gold, at(-0.1, 2.3, z - 0.24), 0.05);

    // The great scale behind it all, leaning a little.
    let (z, high, lean) = (-7.0, 6.2, 0.07);
    put(round(1.3, 0.4), &marble, at(0.0, 0.2, z), 0.0);
    put(round(0.22, high), &gold, at(0.0, high / 2.0, z), 0.0);
    put(block(7.4, 0.26, 0.26), &gold, at(0.0, high, z), lean);
    put(
        Sphere::new(0.42).mesh().ico(1).expect("few faces"),
        &gold,
        at(0.0, high + 0.1, z),
        0.0,
    );
    for side in [-1.0f32, 1.0] {
        let end = at(side * 3.6 * lean.cos(), high + side * 3.6 * lean.sin(), z);
        put(round(0.04, 1.5), &gold, end - Vec3::Y * 0.75, 0.0);
        put(round(1.1, 0.16), &gold, end - Vec3::Y * 1.5, 0.0);
    }
    for (x, z) in [(-7.4, -4.4), (7.4, -4.4), (-7.8, 0.4), (7.8, 0.4)] {
        put(round(0.55, 5.2), &marble, at(x, 2.6, z), 0.0);
        put(block(1.5, 0.35, 1.5), &marble, at(x, 0.17, z), 0.0);
        put(block(1.5, 0.35, 1.5), &marble, at(x, 5.3, z), 0.0);
    }
}
