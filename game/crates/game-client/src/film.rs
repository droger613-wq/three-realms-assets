//! Drawn effects (pixel art from pixelfx, made by `tools/build_effects.mjs`),
//! and what makes a hit felt: a shake of the camera and a blink of stillness.
use crate::{
    burst::{BurstArt, Piece, Thrower},
    flame::FlameArt,
    lane::{element_color, BoltArt},
};
use bevy::{asset::RenderAssetUsages, mesh::PrimitiveTopology, prelude::*};
use game_core::orb::OrbColor;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Film {
    Fire,
    Water,
    Light,
    Dark,
    Crit,
    Slash,
}
/// In the order of `Film`.
pub const FILMS: [(Film, &str); 6] = [
    (Film::Fire, "fire"),
    (Film::Water, "water"),
    (Film::Light, "light"),
    (Film::Dark, "dark"),
    (Film::Crit, "crit"),
    (Film::Slash, "slash"),
];
impl Film {
    pub fn seconds(self) -> f32 {
        match self {
            Film::Fire => 0.75,
            Film::Water | Film::Light => 0.7,
            Film::Dark => 0.85,
            Film::Crit => 0.34,
            Film::Slash => 0.36,
        }
    }
}

pub struct Reel {
    /// One rectangle for each picture; they share the material.
    pub pictures: Vec<Handle<Mesh>>,
    /// The slash has one for each element and a white one, the others only one.
    pub paint: Vec<Handle<StandardMaterial>>,
    /// Height of a picture in pixels.
    pub tall: f32,
}
#[derive(Resource)]
pub struct Films(pub Vec<Reel>);

/// Where the pictures are on a sheet, in pixels.
struct Sheet {
    frames: usize,
    cols: usize,
    rows: usize,
    size: Vec2,
    pivot: Vec2,
}
fn sheet(name: &str) -> Sheet {
    let all: serde_json::Value =
        serde_json::from_str(include_str!("../assets/effects/effects.json")).expect("valid list");
    let s = &all[name];
    let count = |key: &str| s[key].as_u64().expect("a number") as usize;
    let pair = |key: &str| {
        let at = |i: usize| s[key][i].as_f64().expect("a number") as f32;
        Vec2::new(at(0), at(1))
    };
    Sheet {
        frames: count("frames"),
        cols: count("cols"),
        rows: count("rows"),
        size: pair("size"),
        pivot: pair("pivot"),
    }
}
/// Picture `n`, one unit for each pixel, with its pivot at the origin: upright
/// and seen from +z, or lying down with its lower edge towards -z.
fn picture(s: &Sheet, n: usize, lying: bool) -> Mesh {
    let (col, row) = ((n % s.cols) as f32, (n / s.cols) as f32);
    let corner = |x: f32, y: f32| {
        let p = Vec2::new(x, y) * s.size - s.pivot;
        // The drawing shows its circle at a slant; on the ground it is round again.
        let at = if lying {
            Vec3::new(p.x, 0.0, -p.y * 1.35)
        } else {
            Vec3::new(p.x, -p.y, 0.0)
        };
        let uv = Vec2::new((col + x) / s.cols as f32, (row + y) / s.rows as f32);
        (at, uv)
    };
    let c = [(0.0, 0.0), (0.0, 1.0), (1.0, 1.0), (1.0, 0.0)].map(|(x, y)| corner(x, y));
    let order = [0, 1, 2, 0, 2, 3];
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, order.map(|i| c[i].0).to_vec())
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![Vec3::Y; 6])
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, order.map(|i| c[i].1).to_vec())
}

pub fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    assets: Res<AssetServer>,
) {
    let reels = FILMS.map(|(film, name)| {
        let s = sheet(name);
        let image = assets.load(format!("effects/{name}.png"));
        let tints: Vec<Color> = if film == Film::Slash {
            let elements = OrbColor::ALL.map(element_color);
            // Bare steel shines a little blue.
            let steel = Color::srgb(0.80, 0.94, 1.0);
            elements.into_iter().chain([steel]).collect()
        } else {
            vec![Color::WHITE]
        };
        let paint = tints.into_iter().map(|c| {
            mats.add(StandardMaterial {
                // Brighter than white, as in `burst`.
                base_color: (c.to_linear() * 2.8).with_alpha(1.0).into(),
                base_color_texture: Some(image.clone()),
                alpha_mode: AlphaMode::Premultiplied,
                unlit: true,
                double_sided: true,
                cull_mode: None,
                ..default()
            })
        });
        Reel {
            paint: paint.collect(),
            pictures: (0..s.frames)
                .map(|n| meshes.add(picture(&s, n, film == Film::Slash)))
                .collect(),
            tall: s.size.y,
        }
    });
    commands.insert_resource(Films(reels.into()));
}

/// How hard the last hit was.
#[derive(Resource, Default)]
pub struct Punch {
    shake: f32,
    still: f32,
    /// Until time may stop again.
    rest: f32,
    moved: Vec3,
}
impl Punch {
    pub fn shake(&mut self, much: f32) {
        self.shake = self.shake.max(much.min(0.22));
    }
    /// The run holds its breath, but not all the time.
    pub fn hold(&mut self) {
        if self.rest <= 0.0 {
            self.still = 0.06;
            self.rest = 0.9;
        }
    }
    /// Whether the world stands still in this frame.
    pub fn holding(&mut self, dt: f32) -> bool {
        self.rest -= dt;
        self.still -= dt;
        self.still > 0.0
    }
}
/// Before the camera is placed: back to where it was without the shake.
pub fn calm_camera(mut punch: ResMut<Punch>, camera: Single<&mut Transform, With<Camera3d>>) {
    let moved = std::mem::take(&mut punch.moved);
    if moved != Vec3::ZERO {
        camera.into_inner().translation -= moved;
    }
}
pub fn shake_camera(
    time: Res<Time>,
    mut punch: ResMut<Punch>,
    camera: Single<&mut Transform, With<Camera3d>>,
) {
    punch.shake *= (-time.delta_secs() * 11.0).exp();
    if punch.shake < 0.01 {
        return;
    }
    let mut t = camera.into_inner();
    let k = time.elapsed_secs();
    punch.moved = (t.right() * (k * 71.0).sin() + t.up() * (k * 93.0).cos()) * punch.shake;
    t.translation += punch.moved;
}

/// What happens on the lane in front of the orbs.
pub enum Blow {
    Skill(OrbColor, Vec3),
    Hit(Vec3, f32),
    Swing(Vec3),
}
#[derive(Resource, Default)]
pub struct LaneBlows(pub Vec<Blow>);

pub fn show_lane_blows(
    mut commands: Commands,
    mut blows: ResMut<LaneBlows>,
    art: Res<BurstArt>,
    (films, flames): (Res<Films>, Res<FlameArt>),
    bolts: Res<BoltArt>,
    time: Res<Time>,
    mut punch: ResMut<Punch>,
    camera: Single<&GlobalTransform, With<Camera3d>>,
    pieces: Query<(), With<Piece>>,
) {
    if blows.0.is_empty() {
        return;
    }
    let mut thrower = Thrower {
        commands: &mut commands,
        art: &art,
        films: &films,
        flames: &flames,
        facing: camera.rotation(),
        alive: pieces.iter().len(),
        seed: time.elapsed().as_millis() as u32,
    };
    for blow in blows.0.drain(..) {
        match blow {
            Blow::Skill(c, at) => {
                thrower.element(c, at, 1.7, &bolts);
                punch.shake(0.12);
            }
            Blow::Hit(at, tall) => thrower.hit(at, tall),
            Blow::Swing(at) => {
                let turn = Quat::from_rotation_y(-std::f32::consts::FRAC_PI_2);
                thrower.swing(at, turn, 2.0, None);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_film_has_its_pictures() {
        for (i, (film, name)) in FILMS.into_iter().enumerate() {
            assert_eq!(film as usize, i);
            let s = sheet(name);
            assert!(s.frames > 5 && s.frames <= s.cols * s.rows, "{name}");
            let file = format!("{}/assets/effects/{name}.png", env!("CARGO_MANIFEST_DIR"));
            let png = std::fs::read(file).unwrap();
            let side = |at: usize| u32::from_be_bytes(png[at..at + 4].try_into().unwrap());
            assert_eq!(side(16), (s.size.x * s.cols as f32) as u32, "{name}");
            assert_eq!(side(20), (s.size.y * s.rows as f32) as u32, "{name}");
            // Old phones cannot take larger pictures.
            assert!(side(16) <= 2048 && side(20) <= 2048, "{name}");
            assert!(film.seconds() < 1.0);
        }
    }

    #[test]
    fn time_does_not_stop_twice_in_a_row() {
        let mut p = Punch::default();
        p.hold();
        assert!(p.holding(0.016));
        assert!(!p.holding(0.05));
        p.hold();
        assert!(!p.holding(0.016));
        assert!(!p.holding(1.0));
        p.hold();
        assert!(p.holding(0.016));
    }
}
