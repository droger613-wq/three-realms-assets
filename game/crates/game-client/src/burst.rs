//! What a hit looks like on a harvest run: every element bursts in its own
//! shape, whatever is hit throws sparks, whatever is calmed goes up in a puff.
use crate::{
    film::{Film, Films},
    harvest_view::RunPiece,
    lane::{element_color, BoltArt},
    scene::Kit,
    trail::{way, Shape, Trail, TrailArt},
};
use bevy::{
    asset::RenderAssetUsages,
    light::NotShadowCaster,
    mesh::{MeshTag, PrimitiveTopology},
    prelude::*,
};
use game_core::orb::OrbColor;
use std::f32::consts::{FRAC_PI_2, TAU};

/// Phones stay smooth: beyond this many pieces only the big shapes appear.
const CROWD: usize = 260;
const PALE: usize = OrbColor::COUNT;
const SPARK: usize = PALE + 1;

#[derive(Resource)]
pub struct BurstArt {
    ball: Handle<Mesh>,
    spike: Handle<Mesh>,
    leaf: Handle<Mesh>,
    star: Handle<Mesh>,
    ring: Handle<Mesh>,
    beam: Handle<Mesh>,
    blade: Handle<Mesh>,
    /// One colour per element, then white and spark yellow.
    solid: [Handle<StandardMaterial>; SPARK + 1],
    light: [Handle<StandardMaterial>; SPARK + 1],
    /// Stone and thorns: shaded like everything else that stands around.
    stone: Handle<StandardMaterial>,
    thorn: Handle<StandardMaterial>,
}

/// A short-lived piece: waits, grows, moves, shrinks away.
#[derive(Component, Clone, Copy)]
pub struct Piece {
    /// Below zero while it waits for its turn.
    pub age: f32,
    pub life: f32,
    pub size: Vec3,
    pub fly: Vec3,
    pub fall: f32,
    /// Turns per second around its own upright axis.
    pub spin: f32,
    /// Point it circles, and turns per second.
    pub orbit: Option<(Vec3, f32)>,
    /// Drawn pictures played once from start to end.
    pub film: Option<Film>,
    /// Keeps growing from nothing instead of popping up and shrinking.
    pub swell: bool,
}
impl Default for Piece {
    fn default() -> Self {
        Self {
            age: 0.0,
            life: 0.4,
            size: Vec3::ONE,
            fly: Vec3::ZERO,
            fall: 0.0,
            spin: 0.0,
            orbit: None,
            film: None,
            swell: false,
        }
    }
}

/// Flat shape around the origin, seen from +z.
fn flat(corners: &[Vec2]) -> Mesh {
    let mut at = vec![];
    for (i, a) in corners.iter().enumerate() {
        let b = corners[(i + 1) % corners.len()];
        at.extend([Vec3::ZERO, a.extend(0.0), b.extend(0.0)]);
    }
    let n = at.len();
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, at)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![Vec3::Z; n])
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, vec![Vec2::ZERO; n])
}
/// Sickle lying on the ground: thick in the middle, pointed at both ends.
/// Its middle points along -z, the radius is 1.
fn sickle(degrees: f32, thick: f32) -> Mesh {
    const STEPS: usize = 14;
    let rim = |i: usize| {
        let k = i as f32 / STEPS as f32;
        let a = (k - 0.5) * degrees.to_radians();
        let way = Vec3::new(a.sin(), 0.0, -a.cos());
        (way, way * (1.0 - thick * (k * std::f32::consts::PI).sin()))
    };
    let mut at = vec![];
    for i in 0..STEPS {
        let ((a, b), (c, d)) = (rim(i), rim(i + 1));
        at.extend([a, b, c, c, b, d]);
    }
    let n = at.len();
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, at)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![Vec3::Y; n])
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, vec![Vec2::ZERO; n])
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
    let colors: [Color; SPARK + 1] = std::array::from_fn(|i| match i {
        PALE => Color::srgb(1.0, 0.99, 0.94),
        SPARK => Color::srgb(1.0, 0.87, 0.36),
        _ => element_color(OrbColor::ALL[i]),
    });
    let mut paint = |alpha: f32| {
        let mut i = 0;
        colors.map(|c| {
            let boost = if i < PALE { 1.6 } else { 2.4 };
            i += 1;
            kit.mats.add(StandardMaterial {
                // Brighter than white: the camera's tone curve dulls plain colours.
                base_color: (c.to_linear() * boost).with_alpha(alpha).into(),
                alpha_mode: if alpha < 1.0 {
                    AlphaMode::Blend
                } else {
                    AlphaMode::Opaque
                },
                unlit: true,
                double_sided: true,
                cull_mode: None,
                ..default()
            })
        })
    };
    let (solid, light) = (paint(1.0), paint(0.42));
    let star: Vec<Vec2> = (0..16)
        .map(|i| {
            let long = [1.0, 0.3, 0.62, 0.3][i % 4];
            Vec2::from_angle(i as f32 * TAU / 16.0) * long
        })
        .collect();
    let leaf = [(0.0, 0.5), (0.2, 0.05), (0.0, -0.5), (-0.2, 0.05)].map(Vec2::from);
    let art = BurstArt {
        ball: kit
            .meshes
            .add(Sphere::new(0.5).mesh().ico(1).expect("few enough faces")),
        // Stands on its base, one unit tall.
        spike: kit.meshes.add(
            Cone::new(0.3, 1.0)
                .mesh()
                .resolution(5)
                .build()
                .translated_by(Vec3::Y * 0.5),
        ),
        leaf: kit.meshes.add(flat(&leaf)),
        star: kit.meshes.add(flat(&star)),
        ring: kit.meshes.add(
            Annulus::new(0.88, 1.0)
                .mesh()
                .build()
                .rotated_by(Quat::from_rotation_x(-FRAC_PI_2)),
        ),
        beam: kit.meshes.add(
            Cylinder::new(0.5, 1.0)
                .mesh()
                .resolution(8)
                .build()
                .translated_by(Vec3::Y * 0.5),
        ),
        blade: kit.meshes.add(sickle(150.0, 0.45)),
        solid,
        light,
        stone: kit.mat(Color::srgb(0.78, 0.55, 0.32)),
        thorn: kit.mat(Color::srgb(0.36, 0.70, 0.30)),
    };
    commands.insert_resource(art);
}

/// Throws pieces into the world and looks after their number.
pub struct Thrower<'a, 'w, 's> {
    pub commands: &'a mut Commands<'w, 's>,
    pub art: &'a BurstArt,
    pub films: &'a Films,
    pub trails: &'a TrailArt,
    /// Turned like the camera, for flat shapes.
    pub facing: Quat,
    pub alive: usize,
    pub seed: u32,
}
impl Thrower<'_, '_, '_> {
    /// Unhurried chance: 0..1, good enough for sparks.
    fn chance(&mut self) -> f32 {
        self.seed = self
            .seed
            .wrapping_mul(1_664_525)
            .wrapping_add(1_013_904_223);
        (self.seed >> 8) as f32 / (1 << 24) as f32
    }
    fn around(&mut self) -> Vec3 {
        let a = self.chance() * TAU;
        Vec3::new(a.cos(), 0.0, a.sin())
    }
    fn full(&self) -> bool {
        self.alive >= CROWD
    }
    fn throw(
        &mut self,
        mesh: &Handle<Mesh>,
        paint: &Handle<StandardMaterial>,
        at: Vec3,
        turn: Quat,
        piece: Piece,
    ) {
        self.alive += 1;
        self.commands.spawn((
            Mesh3d(mesh.clone()),
            MeshMaterial3d(paint.clone()),
            Transform::from_translation(at)
                .with_rotation(turn)
                .with_scale(Vec3::splat(0.001)),
            NotShadowCaster,
            RunPiece,
            piece,
        ));
    }

    /// Plays drawn pictures here, `size` world units tall.
    fn film(&mut self, film: Film, at: Vec3, size: f32, wait: f32, turn: Quat) {
        let films = self.films;
        let reel = &films.0[film as usize];
        let piece = Piece {
            age: -wait,
            life: film.seconds(),
            size: Vec3::splat(size / reel.tall),
            film: Some(film),
            ..default()
        };
        self.throw(&reel.pictures[0], &reel.paint, at, turn, piece);
    }
    /// The same, standing on the ground and turned to the camera.
    fn stand(&mut self, film: Film, at: Vec3, size: f32, wait: f32) {
        // Nearer to the camera, or the ground would hide its foot.
        let at = at + self.facing * Vec3::Z * (0.4 + size * 0.28);
        self.film(film, at, size, wait, self.facing);
    }

    /// The element trails the blade, and bits fly off where it has just been.
    fn trail(&mut self, at: Vec3, turn: Quat, reach: f32, element: OrbColor) {
        let trails = self.trails;
        // From high on one side to low on the other, now this way, now that.
        let lean = if self.chance() < 0.5 { 0.24 } else { -0.24 };
        let turn = turn * Quat::from_rotation_z(lean);
        for shape in [Shape::Cut, Shape::Wall] {
            let trail = Trail {
                shape,
                seed: (self.chance() * 255.0) as u8,
                element,
            };
            self.alive += 1;
            self.commands.spawn((
                Mesh3d(trails.mesh(shape).clone()),
                MeshMaterial3d(trails.paint.clone()),
                MeshTag::new(trail.tag(0.0)),
                Transform::from_translation(at)
                    .with_rotation(turn)
                    .with_scale(Vec3::splat(0.001)),
                NotShadowCaster,
                RunPiece,
                trail,
                Piece {
                    life: 0.5,
                    size: Vec3::splat(reach),
                    ..default()
                },
            ));
        }
        if self.full() {
            return;
        }
        for i in 0..9 {
            let u = (i as f32 + self.chance()) / 9.0;
            let (out, luck) = (turn * way(u), self.chance());
            let on = at + out * reach * (0.85 + 0.3 * luck);
            self.bit(element, i, on, out, -0.17 * u);
        }
    }
    /// One of the bits that fly off a trail, `out` from the hero.
    fn bit(&mut self, element: OrbColor, i: usize, on: Vec3, out: Vec3, age: f32) {
        let art = self.art;
        let luck = self.chance();
        let own = &art.solid[element as usize];
        let pale = &art.solid[PALE];
        let mixed = if i % 3 == 0 { pale } else { own };
        let any = Quat::from_euler(EulerRot::YXZ, luck * TAU, luck * 9.0, 0.0);
        // Shape, paint, size, speed away and up, weight.
        let (mesh, paint, size, away, up, fall) = match element {
            OrbColor::Fire => {
                let paint = [&art.solid[SPARK], own, pale][i % 3];
                (&art.ball, paint, 0.09 + luck * 0.1, 1.6, 2.5, 3.0)
            }
            OrbColor::Water => (&art.ball, mixed, 0.1 + luck * 0.14, 2.6, 3.4, 15.0),
            OrbColor::Wood => (&art.leaf, own, 0.5 + luck * 0.35, 1.8, 1.8, 3.5),
            OrbColor::Earth => (&art.ball, &art.stone, 0.14 + luck * 0.2, 2.2, 4.0, 17.0),
            OrbColor::Light => (&art.star, mixed, 0.16 + luck * 0.2, 0.8, 1.0, 0.0),
            OrbColor::Dark => (&art.ball, own, 0.12 + luck * 0.16, -2.6, 0.9, 0.0),
            OrbColor::Wind => (&art.leaf, pale, 0.25 + luck * 0.2, 4.5, 0.8, 0.0),
        };
        let turn = if element == OrbColor::Light {
            self.facing
        } else {
            any
        };
        let piece = Piece {
            age,
            life: 0.3 + luck * 0.2,
            size: Vec3::splat(size),
            fly: out * away * (0.6 + luck * 0.8) + Vec3::Y * up * (0.6 + luck * 0.6),
            fall,
            spin: if element == OrbColor::Light { 0.0 } else { 2.0 },
            ..default()
        };
        self.throw(mesh, paint, on, turn, piece);
    }

    /// The weapon's own swing in front of the hero: bare steel, or what trails it.
    pub fn swing(&mut self, at: Vec3, turn: Quat, reach: f32, element: Option<OrbColor>) {
        if let Some(element) = element {
            self.trail(at, turn, reach, element);
            return;
        }
        let art = self.art;
        for (size, paint, life) in [(1.0, &art.light, 0.26), (0.93, &art.solid, 0.18)] {
            let piece = Piece {
                life,
                size: Vec3::splat(reach * size),
                ..default()
            };
            self.throw(&art.blade, &paint[PALE], at, turn, piece);
        }
        let up = at + Vec3::Y * 0.05;
        self.film(Film::Slash, up, reach * 1.5, 0.0, turn);
    }

    /// A skill strikes everything within `r` of this spot on the ground.
    pub fn element(&mut self, c: OrbColor, at: Vec3, r: f32, bolts: &BoltArt) {
        let art = self.art;
        let (solid, light) = (&art.solid[c as usize], &art.light[c as usize]);
        let pale = &art.solid[PALE];
        let flat = Quat::IDENTITY;
        let wave = Piece {
            life: 0.32,
            size: Vec3::splat(r),
            swell: true,
            ..default()
        };
        self.throw(&art.ring, light, at + Vec3::Y * 0.06, flat, wave);
        let echo = Piece {
            age: -0.09,
            size: Vec3::splat(r * 1.15),
            ..wave
        };
        self.throw(&art.ring, &art.light[PALE], at + Vec3::Y * 0.08, flat, echo);
        // The drawn effect; wide skills have smaller ones around the first.
        let drawn = match c {
            OrbColor::Fire => Some((Film::Fire, 6.4)),
            OrbColor::Water => Some((Film::Water, 5.0)),
            OrbColor::Light => Some((Film::Light, 5.2)),
            OrbColor::Dark => Some((Film::Dark, 4.8)),
            _ => None,
        };
        if let Some((film, tall)) = drawn {
            let tall = tall * (0.7 + r * 0.12).clamp(0.8, 1.25);
            self.stand(film, at, tall, 0.0);
            // One black hole is enough.
            let more = if c == OrbColor::Dark || r < 2.2 || self.full() {
                0
            } else {
                3
            };
            let first = self.chance();
            for i in 0..more {
                let a = (first + i as f32 / more as f32) * TAU;
                let on = at + Vec3::new(a.cos(), 0.0, a.sin()) * r * 0.68;
                self.stand(film, on, tall * 0.6, 0.07 * (i + 1) as f32);
            }
        }
        // The skill itself, large enough to be recognised.
        self.alive += 1;
        self.commands.spawn((
            WorldAssetRoot(bolts.0[c as usize].clone()),
            Transform::from_translation(at + Vec3::Y * 0.8).with_scale(Vec3::splat(0.001)),
            Visibility::default(),
            RunPiece,
            Piece {
                life: 0.42,
                size: Vec3::splat(1.7),
                fly: Vec3::Y * 1.6,
                spin: 1.5,
                ..default()
            },
        ));
        if self.full() {
            return;
        }
        // Those without drawn pictures are richer in pieces.
        let many = if drawn.is_some() { 1.0 } else { 1.7 };
        let count = ((6.0 + r * 3.0).min(14.0) * many) as usize;
        match c {
            OrbColor::Earth => self.quake(at, r),
            OrbColor::Wood => self.vines(at, r),
            OrbColor::Wind => self.whirl(at, r),
            _ => {}
        }
        for i in 0..count {
            let way = self.around();
            let (near, luck) = (self.chance().sqrt() * r, self.chance());
            let on = at + way * near;
            let paint = if i % 3 == 0 { pale } else { solid };
            match c {
                // Trails shoot up from the ground.
                OrbColor::Fire => {
                    let paint = [solid, &art.solid[SPARK], solid][i % 3];
                    let piece = Piece {
                        age: -0.12 * near / r,
                        life: 0.34 + luck * 0.2,
                        size: Vec3::new(1.2, 1.3 + luck * 1.3, 1.2),
                        fly: Vec3::Y * (1.2 + luck),
                        spin: 1.0,
                        ..default()
                    };
                    self.throw(&art.spike, paint, on, flat, piece);
                }
                // Drops splash outwards and rain down.
                OrbColor::Water => {
                    let piece = Piece {
                        life: 0.6,
                        size: Vec3::splat(0.28 + luck * 0.3),
                        fly: way * r * 1.5 + Vec3::Y * (4.5 + luck * 2.5),
                        fall: 16.0,
                        ..default()
                    };
                    self.throw(&art.ball, paint, at + way * r * 0.3, flat, piece);
                }
                // Leaves whirl around.
                OrbColor::Wood => {
                    let piece = Piece {
                        life: 0.5 + luck * 0.2,
                        size: Vec3::splat(1.3 + luck * 0.6),
                        fly: Vec3::Y * (1.4 + luck * 3.4),
                        spin: 1.6,
                        orbit: Some((at, 0.9)),
                        ..default()
                    };
                    let turn = Quat::from_rotation_y(luck * TAU) * Quat::from_rotation_x(-0.9);
                    self.throw(&art.leaf, paint, on + Vec3::Y * 0.4, turn, piece);
                }
                // Spikes break out of the ground.
                OrbColor::Earth => {
                    let piece = Piece {
                        age: -0.14 * near / r,
                        life: 0.5,
                        size: Vec3::new(2.3, 1.5 + luck * 1.4, 2.3),
                        ..default()
                    };
                    let lean = Quat::from_axis_angle(Vec3::Y.cross(way), 0.35 * near / r);
                    // Around the middle, where often the hero stands.
                    let on = at + way * (0.45 * r + 0.55 * near);
                    let mut piece = piece;
                    piece.size.y *= self.low_in_front(way);
                    self.throw(&art.spike, &art.stone, on, lean, piece);
                }
                // Beams come down, stars twinkle.
                OrbColor::Light => {
                    let (mesh, paint, on, turn, size) = if i % 3 == 0 {
                        let size = Vec3::new(0.7, 7.0, 0.7);
                        (&art.beam, light, on, flat, size)
                    } else {
                        let up = on + Vec3::Y * (0.4 + luck * 1.6);
                        let size = Vec3::splat(0.35 + luck * 0.35);
                        (&art.star, paint, up, self.facing, size)
                    };
                    let piece = Piece {
                        age: -0.2 * luck,
                        life: 0.38,
                        size,
                        ..default()
                    };
                    self.throw(mesh, paint, on, turn, piece);
                }
                // Everything is drawn into the middle.
                OrbColor::Dark => {
                    let from = at + way * r + Vec3::Y * (0.3 + luck);
                    let piece = Piece {
                        age: -0.1 * luck,
                        life: 0.4,
                        size: Vec3::splat(0.35 + luck * 0.3),
                        fly: (at + Vec3::Y * 0.8 - from) / 0.4,
                        orbit: Some((at, 0.5)),
                        ..default()
                    };
                    self.throw(&art.ball, paint, from, flat, piece);
                }
                // Blades of wind turn around the middle.
                OrbColor::Wind => {
                    if i % 2 == 0 {
                        let k = i as f32 / count as f32;
                        let piece = Piece {
                            age: -0.12 * k,
                            life: 0.42,
                            size: Vec3::splat(r * (0.45 + 0.6 * k)),
                            fly: Vec3::Y * 1.2,
                            spin: 2.4,
                            ..default()
                        };
                        let turn = Quat::from_rotation_y(k * TAU * 2.0);
                        let up = at + Vec3::Y * (0.25 + k * 1.3);
                        self.throw(&art.blade, light, up, turn, piece);
                    } else {
                        let piece = Piece {
                            life: 0.45,
                            size: Vec3::splat(0.2),
                            fly: Vec3::Y * 2.0,
                            orbit: Some((at, 1.6)),
                            ..default()
                        };
                        self.throw(&art.ball, pale, on + Vec3::Y * 0.3, flat, piece);
                    }
                }
            }
        }
    }

    /// Spikes on the camera's side stay low, or they hide who is hit.
    fn low_in_front(&self, way: Vec3) -> f32 {
        if way.dot(self.facing * Vec3::Z) > 0.1 {
            0.5
        } else {
            1.0
        }
    }
    /// A crown of great spikes, clods and dust.
    fn quake(&mut self, at: Vec3, r: f32) {
        let art = self.art;
        let solid = &art.solid[OrbColor::Earth as usize];
        let first = self.chance();
        for i in 0..7 {
            let a = (first + i as f32 / 7.0) * TAU;
            let way = Vec3::new(a.cos(), 0.0, a.sin());
            let lean = Quat::from_axis_angle(Vec3::Y.cross(way), 0.45);
            let high = (2.2 + self.chance()) * self.low_in_front(way);
            for (paint, high, wide, inwards) in [
                (&art.stone, high, 2.9, 0.0),
                // A glow at its foot.
                (&art.light[SPARK], high * 0.55, 3.8, 0.1),
            ] {
                let piece = Piece {
                    age: -0.02 * i as f32,
                    life: 0.62,
                    size: Vec3::new(wide, high, wide),
                    ..default()
                };
                let on = at + way * (r * 0.72 - inwards);
                self.throw(&art.spike, paint, on, lean, piece);
            }
        }
        for i in 0..14 {
            let (way, luck) = (self.around(), self.chance());
            let (paint, piece) = if i % 2 == 0 {
                let clod = Piece {
                    life: 0.65,
                    size: Vec3::splat(0.2 + luck * 0.35),
                    fly: way * r * (0.8 + luck) + Vec3::Y * (5.0 + luck * 3.5),
                    fall: 17.0,
                    spin: 1.4,
                    ..default()
                };
                (solid, clod)
            } else {
                let dust = Piece {
                    age: -0.08,
                    life: 0.55,
                    size: Vec3::splat(0.6 + luck * 0.7),
                    fly: way * r * 1.3 + Vec3::Y * 0.8,
                    ..default()
                };
                (&art.light[PALE], dust)
            };
            let from = at + way * r * 0.3 + Vec3::Y * 0.2;
            self.throw(&art.ball, paint, from, Quat::IDENTITY, piece);
        }
    }

    /// Thorns grow in a spiral, with a green light inside.
    fn vines(&mut self, at: Vec3, r: f32) {
        let art = self.art;
        let c = OrbColor::Wood as usize;
        for i in 0..10 {
            let k = i as f32 / 10.0;
            let a = k * TAU * 1.6;
            let way = Vec3::new(a.cos(), 0.0, a.sin());
            let piece = Piece {
                age: -0.16 * k,
                life: 0.5,
                size: Vec3::new(1.1, 1.4 + 1.4 * k, 1.1),
                ..default()
            };
            // Bent over in the direction of the spiral.
            let lean = Quat::from_axis_angle(way, 0.6);
            let paint = if i % 3 == 2 {
                &art.solid[c]
            } else {
                &art.thorn
            };
            self.throw(&art.spike, paint, at + way * r * k, lean, piece);
        }
        for (high, wait) in [(0.3, 0.0), (1.2, 0.07), (2.1, 0.14)] {
            let piece = Piece {
                age: -wait,
                life: 0.45,
                size: Vec3::splat(r * (0.95 - high * 0.15)),
                fly: Vec3::Y * 1.4,
                spin: 1.8,
                ..default()
            };
            let turn = Quat::from_rotation_y(high * 3.0);
            self.throw(&art.blade, &art.light[c], at + Vec3::Y * high, turn, piece);
        }
    }

    /// A whirlwind: blades above each other, wider towards the top.
    fn whirl(&mut self, at: Vec3, r: f32) {
        let art = self.art;
        for i in 0..12 {
            let k = i as f32 / 12.0;
            let piece = Piece {
                age: -0.1 * k,
                life: 0.55,
                size: Vec3::splat(r * (0.28 + 0.62 * k)),
                fly: Vec3::Y * 0.7,
                spin: 3.2 - 1.2 * k,
                ..default()
            };
            let paint = match i % 3 {
                0 => &art.solid[OrbColor::Wind as usize],
                1 => &art.light[OrbColor::Wind as usize],
                _ => &art.light[PALE],
            };
            let turn = Quat::from_rotation_y(i as f32 * 2.4) * Quat::from_rotation_x(0.12);
            let up = at + Vec3::Y * (0.15 + 3.0 * k);
            self.throw(&art.blade, paint, up, turn, piece);
        }
    }

    /// Something was hit here, about this tall.
    pub fn hit(&mut self, at: Vec3, tall: f32) {
        if self.full() {
            return;
        }
        let art = self.art;
        // In front of the body, towards the camera.
        let chest = at + Vec3::Y * tall * 0.6 + self.facing * Vec3::Z * 0.6;
        let tilt = Quat::from_rotation_z(self.chance() * TAU);
        let turn = self.facing * tilt;
        // Its middle is at chest height.
        self.film(Film::Crit, chest, 2.2, 0.0, self.facing);
        for (size, paint, life) in [(1.1, SPARK, 0.2), (0.7, PALE, 0.15)] {
            let piece = Piece {
                life,
                size: Vec3::splat(size),
                ..default()
            };
            let front = self.facing * Vec3::Z * (1.2 - size);
            self.throw(&art.star, &art.solid[paint], chest + front, turn, piece);
        }
        for _ in 0..3 {
            let way = self.around();
            let piece = Piece {
                life: 0.32,
                size: Vec3::splat(0.16),
                fly: way * 3.4 + Vec3::Y * 3.0,
                fall: 13.0,
                ..default()
            };
            let paint = &art.solid[SPARK];
            self.throw(&art.ball, paint, chest, Quat::IDENTITY, piece);
        }
    }

    /// Something was calmed and is gone.
    pub fn puff(&mut self, at: Vec3, tall: f32) {
        if self.full() {
            return;
        }
        let art = self.art;
        for i in 0..6 {
            let a = i as f32 * TAU / 6.0;
            let way = Vec3::new(a.cos(), 0.0, a.sin());
            let piece = Piece {
                life: 0.42,
                size: Vec3::splat(tall * (0.42 + 0.2 * self.chance())),
                fly: way * 1.9 + Vec3::Y * 1.3,
                ..default()
            };
            let on = at + way * tall * 0.25 + Vec3::Y * tall * 0.4;
            self.throw(&art.ball, &art.solid[PALE], on, Quat::IDENTITY, piece);
        }
    }
}

pub fn move_pieces(
    mut commands: Commands,
    time: Res<Time>,
    films: Res<Films>,
    mut pieces: Query<(
        Entity,
        &mut Piece,
        &mut Transform,
        Option<&mut Mesh3d>,
        Option<(&Trail, &mut MeshTag)>,
    )>,
) {
    let dt = time.delta_secs();
    for (e, mut p, mut t, mesh, trail) in &mut pieces {
        p.age += dt;
        if p.age >= p.life {
            commands.entity(e).despawn();
            continue;
        }
        if p.age < 0.0 {
            continue;
        }
        let k = p.age / p.life;
        if let Some((film, mut mesh)) = p.film.zip(mesh) {
            let pictures = &films.0[film as usize].pictures;
            let now = &pictures[((k * pictures.len() as f32) as usize).min(pictures.len() - 1)];
            if mesh.0 != *now {
                mesh.0 = now.clone();
            }
        }
        let drawn = p.film.is_some() || trail.is_some();
        if let Some((trail, mut tag)) = trail {
            tag.value = trail.tag(k);
        }
        let size = if drawn {
            1.0
        } else if p.swell {
            1.0 - 0.75 * (1.0 - k).powi(3)
        } else {
            // Up in a blink, a moment at full size, then gone.
            (k / 0.18).min(1.0) * (1.0 - ((k - 0.45) / 0.55).max(0.0).powi(2))
        };
        t.scale = p.size * size.max(0.001);
        t.translation += p.fly * dt;
        p.fly.y -= p.fall * dt;
        if let Some((mid, turns)) = p.orbit {
            let turn = Quat::from_rotation_y(turns * TAU * dt);
            t.translation = mid + turn * (t.translation - mid);
        }
        if p.spin != 0.0 {
            t.rotate_y(p.spin * TAU * dt);
        }
    }
}
