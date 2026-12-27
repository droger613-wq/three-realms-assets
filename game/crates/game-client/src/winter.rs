//! The winter of the third chapter: snow on every ground and tree, and flakes
//! that follow the camera wherever it looks.
use crate::{
    scene::{Kit, LaneSet},
    Game,
};
use bevy::prelude::*;

const FLAKES: usize = 110;
/// Size of the box in which it snows.
const SNOWFALL: Vec3 = Vec3::new(24.0, 13.0, 24.0);
pub const SNOW: Color = Color::srgb(0.95, 0.985, 1.03);

/// A colour that turns white in winter, and how far.
#[derive(Component)]
pub struct Frost {
    mat: Handle<StandardMaterial>,
    color: Color,
    much: f32,
}
#[derive(Component)]
pub struct Flake(usize);
/// Flowers, which are gone until spring.
#[derive(Component)]
pub struct Blossom;

impl Kit<'_, '_, '_> {
    /// Like `mat`, but snow covers it in winter.
    pub fn ground(&mut self, color: Color, much: f32) -> Handle<StandardMaterial> {
        let mat = self.mat(color);
        self.commands.spawn(Frost {
            mat: mat.clone(),
            color,
            much,
        });
        mat
    }
}

pub fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
) {
    let flake = meshes.add(Sphere::new(0.055).mesh().ico(0).expect("few faces"));
    let white = mats.add(StandardMaterial {
        base_color: Color::WHITE,
        unlit: true,
        ..default()
    });
    for i in 0..FLAKES {
        commands.spawn((
            Mesh3d(flake.clone()),
            MeshMaterial3d(white.clone()),
            Transform::default(),
            Visibility::Hidden,
            bevy::light::NotShadowCaster,
            Flake(i),
        ));
    }
}

/// `color` as it looks at the moment.
pub fn frosted(color: Color, much: f32, winter: bool) -> Color {
    if winter {
        color.mix(&SNOW, much)
    } else {
        color
    }
}

pub fn cover(
    game: Res<Game>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    frost: Query<&Frost>,
    mut flowers: Query<&mut Visibility, (With<Blossom>, Without<LaneSet>)>,
    mut last: Local<Option<bool>>,
) {
    let winter = game.0.story.winter();
    for mut v in &mut flowers {
        v.set_if_neq(if winter {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
    }
    if *last == Some(winter) || frost.is_empty() {
        return;
    }
    *last = Some(winter);
    for f in &frost {
        if let Some(mut m) = mats.get_mut(&f.mat) {
            m.base_color = frosted(f.color, f.much, winter);
        }
    }
}

pub fn let_it_snow(
    game: Res<Game>,
    time: Res<Time>,
    camera: Single<&GlobalTransform, With<Camera3d>>,
    mut flakes: Query<(&Flake, &mut Transform, &mut Visibility)>,
) {
    let snows = game.0.story.snowing() && game.0.dungeon.is_none();
    // The ground in the middle of the screen.
    let (from, way) = (camera.translation(), *camera.forward());
    let middle = from + way * (from.y / -way.y.min(-0.1));
    let now = time.elapsed_secs();
    for (f, mut t, mut visible) in &mut flakes {
        visible.set_if_neq(if snows {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        if snows {
            let part = |k: f32| (f.0 as f32 * k).fract();
            let fall = (now * (0.10 + part(0.31) * 0.05) + part(0.618)).fract();
            let sway = (now * 0.9 + f.0 as f32).sin() * 0.02;
            let spot = Vec3::new(part(0.754) - 0.5 + sway, 1.0 - fall, part(0.569) - 0.5);
            t.translation = middle.with_y(0.0) + spot * SNOWFALL;
        }
    }
}
