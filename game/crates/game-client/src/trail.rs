//! What follows an enchanted blade through the air: fire, a wave, leaves, rocks,
//! rays, shadow or wind. The graphics card draws it from
//! two bent strips, so it moves smoothly and stands in the world like the hero.
use bevy::{
    asset::{embedded_asset, RenderAssetUsages},
    mesh::{MeshVertexBufferLayoutRef, PrimitiveTopology},
    pbr::{MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::render_resource::{
        AsBindGroup, RenderPipelineDescriptor, SpecializedMeshPipelineError,
    },
    shader::ShaderRef,
};
use game_core::orb::OrbColor;

/// All of them share this: what differs comes with the `MeshTag`.
#[derive(Asset, AsBindGroup, TypePath, Clone, Default)]
pub struct TrailMaterial {}
impl Material for TrailMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://game_client/trail.wesl".into()
    }
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Premultiplied
    }
    fn specialize(
        _: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        _: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        // Seen from above, from below and through the hero's legs.
        descriptor.primitive.cull_mode = None;
        Ok(())
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Shape {
    /// Lies in the plane of the cut.
    Cut,
    /// Stands on it.
    Wall,
}
#[derive(Component, Clone, Copy)]
pub struct Trail {
    pub shape: Shape,
    /// Two of them never look the same.
    pub seed: u8,
    pub element: OrbColor,
}
impl Trail {
    /// What the shader has to know, `k` of the way through its life.
    pub fn tag(self, k: f32) -> u32 {
        let k = (k.clamp(0.0, 1.0) * 4095.0) as u32;
        k | (self.seed as u32) << 12 | (self.shape as u32) << 20 | (self.element as u32) << 21
    }
}

#[derive(Resource)]
pub struct TrailArt {
    pub cut: Handle<Mesh>,
    pub wall: Handle<Mesh>,
    pub paint: Handle<TrailMaterial>,
}
impl TrailArt {
    pub fn mesh(&self, shape: Shape) -> &Handle<Mesh> {
        match shape {
            Shape::Cut => &self.cut,
            Shape::Wall => &self.wall,
        }
    }
}

/// How far around the hero the cut goes.
pub const SWEEP: f32 = 3.5;
/// Direction at `u` of the way along the cut; its middle is -z.
pub fn way(u: f32) -> Vec3 {
    let a = (0.5 - u) * SWEEP;
    Vec3::new(-a.sin(), 0.0, -a.cos())
}
/// Both sides of the strip at `u`: near the hero or low, then far or high.
fn rims(shape: Shape, u: f32) -> [Vec3; 2] {
    let way = way(u);
    match shape {
        Shape::Cut => [way * 0.30, way * 1.42],
        Shape::Wall => [way * 0.92, way * 1.12 + Vec3::Y * 0.62],
    }
}
fn strip(shape: Shape) -> Mesh {
    const STEPS: usize = 28;
    let (mut at, mut uv) = (vec![], vec![]);
    for i in 0..STEPS {
        let [u, w] = [i, i + 1].map(|i| i as f32 / STEPS as f32);
        let ([a, b], [c, d]) = (rims(shape, u), rims(shape, w));
        at.extend([a, b, c, c, b, d]);
        uv.extend([[u, 0.0], [u, 1.0], [w, 0.0], [w, 0.0], [u, 1.0], [w, 1.0]]);
    }
    let n = at.len();
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, at)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![Vec3::Y; n])
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
}

pub struct TrailPlugin;
impl Plugin for TrailPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "trail.wesl");
        app.add_plugins(MaterialPlugin::<TrailMaterial>::default())
            .add_systems(Startup, setup);
    }
}
fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut paints: ResMut<Assets<TrailMaterial>>,
) {
    commands.insert_resource(TrailArt {
        cut: meshes.add(strip(Shape::Cut)),
        wall: meshes.add(strip(Shape::Wall)),
        paint: paints.add(TrailMaterial {}),
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tag_keeps_time_seed_and_shape_apart() {
        let f = |shape, seed| Trail {
            shape,
            seed,
            element: OrbColor::Fire,
        };
        let wind = Trail {
            element: OrbColor::Wind,
            ..f(Shape::Cut, 0)
        };
        assert_eq!(wind.tag(0.0), 6 << 21);
        assert_eq!(f(Shape::Cut, 0).tag(-1.0), 0);
        assert_eq!(f(Shape::Cut, 0).tag(2.0), 0xfff);
        assert_eq!(f(Shape::Cut, 255).tag(0.0), 0xff000);
        assert_eq!(f(Shape::Wall, 0).tag(0.0), 0x100000);
    }

    #[test]
    fn the_cut_goes_around_the_front() {
        assert!(way(0.5).abs_diff_eq(Vec3::NEG_Z, 1e-6));
        assert!(way(0.0).x * way(1.0).x < 0.0);
        for shape in [Shape::Cut, Shape::Wall] {
            let [low, high] = rims(shape, 0.3);
            assert!(low.length() < high.length());
            assert_eq!(strip(shape).count_vertices(), 28 * 6);
        }
    }
}
