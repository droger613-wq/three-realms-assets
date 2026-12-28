//! 3D world: Miru Village and the battle lane (kept far apart in one scene).
use crate::{
    act::{visit, Press},
    actors::{Actor, Clip},
    cast,
    den::{DEN, POOL},
    harvest_view::FIELD,
    input::Pointer,
    shrine::HILL,
    story_view::{sky_color, FOREST},
    temple::{DOORS, TEMPLE},
    town_view::{TOWN, TOWN_DEPTH, TOWN_WIDTH},
    ui::UiState,
    winter::{frosted, Blossom},
    Game, UiLocale,
};
use bevy::{light::CascadeShadowConfigBuilder, prelude::*};
use game_core::{
    form::Form,
    gather::NodeKind,
    state::GameState,
    story::{Fight, Goal, Ground},
    world::{Place, INTERACT_RANGE, WELL},
};

/// World x of the battle lane's base line.
pub const LANE_X: f32 = 300.0;
const GRASS: Color = Color::srgb(0.545, 0.722, 0.408);
const EARTH: Color = Color::srgb(0.820, 0.706, 0.522);
pub const SKY: Color = Color::srgb(0.690, 0.835, 0.878);
const CAVE: Color = Color::srgb(0.255, 0.243, 0.322);

#[derive(Component)]
pub struct PlayerMarker;
#[derive(Component)]
pub struct NodeMarker {
    index: usize,
    size: Option<f32>,
}
/// Lane scenery: shown for (true) dungeon fights or (false) village fights.
#[derive(Component)]
pub struct LaneSet {
    cave: bool,
}
#[derive(Component)]
pub struct LaneGround;
/// Name tag floating over something in the village.
#[derive(Component)]
pub struct WorldLabel(pub Vec3);
/// The name of the little door at home.
#[derive(Component)]
pub struct DoorLabel;

#[derive(Clone, Copy, PartialEq)]
pub enum Spot {
    Place(usize),
    Npc(usize),
}
#[derive(Resource, Default)]
pub struct Walk {
    target: Option<Vec3>,
    spot: Option<Spot>,
}

/// Which part of the world is on screen.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Stage {
    Village,
    /// Battle or dungeon.
    Lane,
    Harvest,
    Town,
}
pub fn stage(g: &GameState) -> Stage {
    if g.battle.is_some() || g.dungeon.is_some() {
        Stage::Lane
    } else if g.harvest.is_some() {
        Stage::Harvest
    } else if g.in_town {
        Stage::Town
    } else {
        Stage::Village
    }
}
pub fn in_village(g: &GameState) -> bool {
    stage(g) == Stage::Village
}

/// Where the coordinates of `GameState::village` start in the world.
pub fn origin(g: &GameState) -> Vec3 {
    match g.story.ground() {
        Ground::Temple => TEMPLE,
        Ground::Pool => POOL,
        Ground::Forest => FOREST,
        Ground::Village => Vec3::ZERO,
        Ground::Den => DEN,
        Ground::Shrine => HILL,
        Ground::Fair => crate::fair::FAIR,
        Ground::Woods => crate::north::WOODS,
        Ground::Ruins => crate::north::RUINS,
        Ground::Hall => crate::vault::HALL,
        Ground::Room => crate::vault::ROOM,
        Ground::Deep => crate::vault::DEEP,
        Ground::Bridge => crate::capital::BRIDGE,
        Ground::City => crate::capital::CITY,
        Ground::Castle => crate::capital::CASTLE,
        Ground::Gate => crate::capital::GATE,
        Ground::Candles => crate::crossing::CANDLES,
        Ground::Summit => crate::summit::SUMMIT,
        Ground::Crossing => crate::rain::CROSSING,
    }
}

/// Shared low-poly building blocks.
pub struct Kit<'a, 'w, 's> {
    pub commands: &'a mut Commands<'w, 's>,
    pub meshes: &'a mut Assets<Mesh>,
    pub mats: &'a mut Assets<StandardMaterial>,
    pub assets: &'a AssetServer,
}
impl Kit<'_, '_, '_> {
    pub fn mat(&mut self, color: Color) -> Handle<StandardMaterial> {
        self.mats.add(StandardMaterial {
            base_color: color,
            perceptual_roughness: 0.95,
            reflectance: 0.1,
            ..default()
        })
    }
    pub fn model(&mut self, path: &str, pos: Vec3, scale: f32, turn: f32) -> Entity {
        let e = self
            .commands
            .spawn((
                WorldAssetRoot(self.assets.load(format!("{path}#Scene0"))),
                Transform::from_translation(pos)
                    .with_scale(Vec3::splat(scale))
                    .with_rotation(Quat::from_rotation_y(turn)),
            ))
            .id();
        if path == FLOWERS {
            self.commands.entity(e).insert(Blossom);
        }
        e
    }
}

const GREENS: [Color; 3] = [
    Color::srgb(0.42, 0.64, 0.33),
    Color::srgb(0.50, 0.70, 0.35),
    Color::srgb(0.36, 0.57, 0.34),
];
pub struct TreeParts {
    trunk: (Handle<Mesh>, Handle<StandardMaterial>),
    crown: Handle<Mesh>,
    greens: [[Handle<StandardMaterial>; 2]; 3],
}
impl TreeParts {
    pub fn new(kit: &mut Kit) -> Self {
        let faceted = |m: Mesh| m.with_duplicated_vertices().with_computed_flat_normals();
        Self {
            trunk: (
                kit.meshes
                    .add(Cylinder::new(0.18, 1.2).mesh().resolution(6)),
                kit.mat(Color::srgb(0.47, 0.32, 0.22)),
            ),
            crown: kit
                .meshes
                .add(faceted(Sphere::new(1.0).mesh().ico(1).unwrap())),
            // Snow lies on top, less of it further down.
            greens: GREENS.map(|c| [kit.ground(c, 0.45), kit.ground(c, 0.88)]),
        }
    }
    pub fn spawn(&self, kit: &mut Kit, pos: Vec3, size: f32, tone: usize) -> Entity {
        kit.commands
            .spawn((
                Transform::from_translation(pos).with_scale(Vec3::splat(size)),
                Visibility::default(),
            ))
            .with_children(|t| {
                t.spawn((
                    Mesh3d(self.trunk.0.clone()),
                    MeshMaterial3d(self.trunk.1.clone()),
                    Transform::from_xyz(0.0, 0.6, 0.0),
                ));
                for (i, (y, r, dx)) in [(1.7, 1.0, 0.0), (2.5, 0.7, 0.2)].into_iter().enumerate() {
                    t.spawn((
                        Mesh3d(self.crown.clone()),
                        MeshMaterial3d(self.greens[tone % 3][i].clone()),
                        Transform::from_xyz(dx, y, 0.0)
                            .with_scale(Vec3::new(r, r * 0.9, r))
                            .with_rotation(Quat::from_rotation_y(tone as f32)),
                    ));
                }
            })
            .id()
    }
}

pub fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    assets: Res<AssetServer>,
    game: Res<Game>,
) {
    commands.insert_resource(ClearColor(SKY));
    commands.insert_resource(GlobalAmbientLight {
        color: Color::srgb(1.0, 0.96, 0.90),
        brightness: 750.0,
        ..default()
    });
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(16.0, 18.0, 16.0).looking_at(Vec3::ZERO, Vec3::Y),
        DistanceFog {
            color: SKY,
            falloff: FogFalloff::Linear {
                start: 45.0,
                end: 85.0,
            },
            ..default()
        },
    ));
    commands.spawn((
        DirectionalLight {
            illuminance: 11_500.0,
            color: Color::srgb(1.0, 0.95, 0.85),
            shadow_maps_enabled: true,
            ..default()
        },
        // One cascade keeps phones fast.
        CascadeShadowConfigBuilder {
            num_cascades: 1,
            maximum_distance: 60.0,
            ..default()
        }
        .build(),
        Transform::from_rotation(Quat::from_euler(EulerRot::YXZ, 0.35, -0.95, 0.0)),
    ));
    let mut kit = Kit {
        commands: &mut commands,
        meshes: &mut meshes,
        mats: &mut mats,
        assets: &assets,
    };
    let trees = TreeParts::new(&mut kit);
    setup_village(&mut kit, &trees, &game.0);
    setup_lane(&mut kit, &trees);
}

pub const FLOWERS: &str = "models/props/prop_flower_patch.glb";

fn setup_village(kit: &mut Kit, trees: &TreeParts, g: &GameState) {
    let ground = kit.meshes.add(Plane3d::default().mesh().size(220.0, 220.0));
    let grass = kit.ground(GRASS, 0.95);
    kit.commands
        .spawn((Mesh3d(ground), MeshMaterial3d(grass), Transform::IDENTITY));
    // A small square with paths to every door.
    let earth = kit.ground(EARTH, 0.6);
    let square = kit
        .meshes
        .add(Cylinder::new(3.6, 0.04).mesh().resolution(14));
    kit.commands.spawn((
        Mesh3d(square),
        MeshMaterial3d(earth.clone()),
        Transform::from_xyz(0.0, 0.02, 0.0),
    ));
    for p in &g.village.places {
        let to = Vec3::new(p.x, 0.0, p.z);
        let path = kit.meshes.add(Cuboid::new(1.3, 0.03, to.length()));
        kit.commands.spawn((
            Mesh3d(path),
            MeshMaterial3d(earth.clone()),
            Transform::from_translation(to / 2.0 + Vec3::Y * 0.015).looking_to(to, Vec3::Y),
        ));
        kit.model(&p.model, to, 0.82, 0.0);
        if p.id == "hotspring" {
            let bucket = to + Vec3::new(5.4, 0.12, 2.6);
            kit.model(
                "models/props/hotspring_pool.glb",
                to + Vec3::new(4.4, 0.0, 0.4),
                0.9,
                0.0,
            );
            kit.model("models/props/bath_bucket_towel.glb", bucket, 1.0, 0.0);
        }
    }
    for (x, z) in [(-1.2, 3.4), (3.0, -2.2), (3.4, 3.2), (-3.4, -1.6)] {
        kit.model(
            "models/props/wooden_lantern.glb",
            Vec3::new(x, 0.1, z),
            0.9,
            0.0,
        );
    }
    let well = Vec3::new(WELL.0, 0.0, WELL.1);
    kit.model("models/props/prop_village_well.glb", well, 0.85, 0.5);
    let sign = Vec3::new(4.3, 0.0, 1.2);
    kit.model("models/props/prop_signpost.glb", sign, 0.9, 0.5);
    for (i, (x, z)) in [
        (1.6, 5.4),
        (-4.8, 5.2),
        (4.6, 3.6),
        (1.6, -4.6),
        (-4.6, 1.2),
        (8.0, 2.6),
    ]
    .into_iter()
    .enumerate()
    {
        let at = Vec3::new(x, 0.0, z);
        kit.model(FLOWERS, at, 0.8, i as f32 * 1.3);
    }
    // A fence all around, open where a building stands or a corner turns.
    for i in 0..36 {
        let along = (i % 9) as f32 * 2.3 - 9.2;
        let edge = 13.6;
        let (x, z) = [(along, edge), (edge, along), (along, -edge), (-edge, along)][i / 9];
        let at = Vec3::new(x, 0.0, z);
        let free = |p: &Place| at.distance(Vec3::new(p.x, 0.0, p.z)) > 4.2;
        if g.village.places.iter().all(free) {
            let turn = (i / 9 % 2) as f32 * std::f32::consts::FRAC_PI_2;
            kit.model("models/props/prop_wooden_fence.glb", at, 1.0, turn);
        }
    }
    for p in &g.village.places {
        let Some((_, file)) = cast::KEEPERS.iter().find(|k| k.0 == p.id) else {
            continue;
        };
        // Beside the door, looking at the square.
        let door = Vec3::new(p.x, 0.0, p.z) + Vec3::new(1.5, 0.0, 2.5);
        kit.commands.spawn((
            Actor::new(kit.assets, file),
            Transform::from_translation(door)
                .with_scale(Vec3::splat(0.68))
                .with_rotation(Quat::from_rotation_y(0.5)),
            Visibility::default(),
        ));
    }
    for (i, n) in g.gather.nodes.iter().enumerate() {
        let pos = Vec3::new(n.x, 0.0, n.z);
        let e = match n.kind {
            NodeKind::Rock => kit.model("models/props/mana_crystal_node.glb", pos, 1.0, 0.0),
            NodeKind::Beast => kit.model("models/monsters/slime_water.glb", pos, 1.0, 0.7),
            NodeKind::Herb => kit.model(
                "models/products/herb_bundle.glb",
                pos + Vec3::Y * 0.3,
                1.6,
                0.4,
            ),
            NodeKind::Tree => trees.spawn(kit, pos, 1.0, i),
        };
        kit.commands.entity(e).insert(NodeMarker {
            index: i,
            size: None,
        });
    }
    // Woods around the village: deterministic scatter, denser further out.
    for i in 0..90 {
        let a = i as f32 * 2.399; // golden angle
        let r = 17.5 + (i as f32 * 0.37) + (i * 7 % 5) as f32 * 0.6;
        let size = 1.0 + (i * 13 % 7) as f32 * 0.11;
        trees.spawn(kit, Vec3::new(a.cos() * r, 0.0, a.sin() * r), size, i);
    }
}

/// The hero, new whenever the shape changes: the choice of a monster or an
/// agent, another game.
pub fn become_form(
    mut commands: Commands,
    game: Res<Game>,
    assets: Res<AssetServer>,
    old: Query<(Entity, &Transform), With<PlayerMarker>>,
    mut shown: Local<Option<(Option<Form>, &'static str)>>,
) {
    let form = game.0.story.form();
    let look = cast::hero_now(&game.0.story);
    if *shown == Some((form, look.model)) {
        return;
    }
    *shown = Some((form, look.model));
    let mut place = Transform::default();
    for (e, at) in &old {
        place = *at;
        commands.entity(e).despawn();
    }
    place.scale = Vec3::splat(look.size);
    // A god without a body is only a light: see `shrine::float_spirit`.
    let body = if form == Some(Form::Lamp) {
        Visibility::Hidden
    } else {
        Visibility::Inherited
    };
    commands.spawn((Actor::new(&assets, look.model), place, body, PlayerMarker));
}

fn setup_lane(kit: &mut Kit, trees: &TreeParts) {
    let at = |x: f32, z: f32| Vec3::new(LANE_X + x, 0.0, z);
    let ground = kit.meshes.add(Plane3d::default().mesh().size(160.0, 160.0));
    let mat = kit.mat(GRASS);
    kit.commands.spawn((
        Mesh3d(ground),
        MeshMaterial3d(mat),
        Transform::from_translation(at(0.0, 0.0)),
        LaneGround,
    ));
    let road = kit.meshes.add(Cuboid::new(60.0, 0.04, 3.2));
    for cave in [false, true] {
        let color = if cave {
            Color::srgb(0.52, 0.49, 0.52)
        } else {
            EARTH
        };
        let mat = kit.ground(color, if cave { 0.0 } else { 0.5 });
        kit.commands.spawn((
            Mesh3d(road.clone()),
            MeshMaterial3d(mat),
            Transform::from_translation(at(12.0, 0.0) + Vec3::Y * 0.02),
            LaneSet { cave },
        ));
    }
    let mut meadow = vec![
        kit.model("models/props/wooden_lantern.glb", at(1.2, -2.4), 1.0, 0.0),
        kit.model(
            "models/buildings_art/bld_07_farm_cottage.glb",
            at(-2.8, -5.0),
            0.8,
            0.5,
        ),
        kit.model("models/props/prop_signpost.glb", at(3.4, -2.3), 0.9, 0.2),
        kit.model(FLOWERS, at(5.6, -2.6), 1.0, 0.0),
        kit.model(
            "models/props/prop_rock_cluster.glb",
            at(8.0, -2.8),
            0.7,
            0.4,
        ),
        kit.model(FLOWERS, at(10.6, -2.5), 0.9, 2.0),
    ];
    for i in 0..3 {
        let at = at(-1.2 - i as f32 * 2.3, -2.6);
        meadow.push(kit.model("models/props/prop_wooden_fence.glb", at, 1.0, 0.0));
    }
    let mut cavern = vec![];
    for i in 0..16 {
        let x = -9.0 + i as f32 * 2.6;
        let back = -4.6 - (i * 5 % 4) as f32 * 1.4;
        if i > 4 {
            meadow.push(trees.spawn(kit, at(x, back), 1.0 + (i % 3) as f32 * 0.15, i));
        }
        // Crystals grow out of the floor in front of the dungeon wall.
        if i % 3 == 0 {
            let crystal = if i % 2 == 0 {
                "models/props/mana_crystal_node.glb"
            } else {
                "models/props/black_crystal_node.glb"
            };
            cavern.push(kit.model(crystal, at(x, -2.7), 1.1, i as f32));
        }
    }
    let glow = Color::srgb(1.0, 0.62, 0.2);
    let flame = (
        kit.meshes.add(Cone::new(0.2, 0.55).mesh().resolution(6)),
        kit.mats.add(StandardMaterial {
            base_color: glow,
            emissive: glow.to_linear() * 2.5,
            ..default()
        }),
    );
    // Stone hall: 4-unit wall and floor pieces.
    for i in 0..9 {
        let x = -10.0 + i as f32 * 4.0;
        let wall = match i % 4 {
            1 => "models/dungeon/wall_archedwindow_gated.glb",
            3 => "models/dungeon/wall_cracked.glb",
            _ => "models/dungeon/wall.glb",
        };
        cavern.push(kit.model(wall, at(x, -4.2), 1.0, 0.0));
        cavern.push(kit.model("models/dungeon/pillar.glb", at(x + 2.0, -3.9), 1.0, 0.0));
        for (row, z) in [-2.0, 2.0, 6.0, 10.0].into_iter().enumerate() {
            let floor = if row != 1 && (i + row) % 4 == 0 {
                "models/dungeon/floor_tile_large_rocks.glb"
            } else {
                "models/dungeon/floor_tile_large.glb"
            };
            cavern.push(kit.model(floor, at(x, z), 1.0, 0.0));
        }
        if i % 2 == 0 {
            let torch = at(x, -3.7) + Vec3::Y * 2.2;
            cavern.push(kit.model("models/dungeon/torch_mounted.glb", torch, 1.3, 0.0));
            let at = Transform::from_translation(torch + Vec3::new(0.0, 1.0, 0.55));
            let fire = (Mesh3d(flame.0.clone()), MeshMaterial3d(flame.1.clone()));
            cavern.push(kit.commands.spawn((fire, at)).id());
        }
    }
    for (path, x, z, scale, turn) in [
        (
            "models/dungeon/banner_patternA_red.glb",
            2.0,
            -4.0,
            0.9,
            0.0,
        ),
        ("models/dungeon/barrel_large.glb", 3.4, -2.9, 0.6, 0.0),
        ("models/dungeon/crates_stacked.glb", 6.4, -2.8, 0.6, 0.4),
        ("models/dungeon/chest_gold.glb", 0.4, -2.7, 0.7, 0.3),
        ("models/dungeon/rubble_half.glb", 9.0, -3.0, 0.6, 0.0),
    ] {
        cavern.push(kit.model(path, at(x, z), scale, turn));
    }
    for (set, cave) in [(meadow, false), (cavern, true)] {
        for e in set {
            kit.commands.entity(e).insert(LaneSet { cave });
        }
    }
}

/// Tap the ground to walk, tap a building or villager to go there and use it.
pub fn walk(
    pointer: Res<Pointer>,
    press: Res<Press>,
    time: Res<Time>,
    camera: Single<(&Camera, &GlobalTransform), With<Camera3d>>,
    locale: Res<UiLocale>,
    mut walk: ResMut<Walk>,
    mut game: ResMut<Game>,
    mut ui: ResMut<UiState>,
) {
    let g = &mut game.0;
    if !in_village(g) || ui.covers_world(g) {
        *walk = Walk::default();
        return;
    }
    if let Some((x, z)) = ui.lead.take() {
        let there = |p: &game_core::world::Place| (p.x, p.z) == (x, z);
        let door = matches!(g.story.goal(), Some(Goal::Visit(_)));
        let spot = g.village.places.iter().position(there);
        walk.spot = spot.filter(|_| door).map(Spot::Place);
        walk.target = Some(Vec3::new(x, 0.0, z));
    }
    if (pointer.down || pointer.just_up) && !press.on_ui {
        if let Ok(ray) = camera.0.viewport_to_world(camera.1, pointer.pos) {
            let (o, d) = (ray.origin, *ray.direction);
            let o = o - origin(g);
            let ground = o - d * (o.y / d.y);
            let near = |x: f32, z: f32, y: f32, r: f32| {
                let c = Vec3::new(x, y, z);
                ((c - o).cross(d).length() < r).then(|| (c - o).dot(d))
            };
            let v = &g.village;
            let places = v
                .places
                .iter()
                .enumerate()
                .filter_map(|(i, p)| Some((Spot::Place(i), near(p.x, p.z, 1.4, 2.0)?)));
            let npcs = v
                .npcs
                .iter()
                .enumerate()
                .filter_map(|(i, n)| Some((Spot::Npc(i), near(n.x, n.z, 0.8, 1.0)?)));
            let spot = places
                .chain(npcs)
                .min_by(|a, b| a.1.total_cmp(&b.1))
                .map(|(s, _)| s);
            let clicked = pointer.just_up && !pointer.dragged;
            walk.spot = if clicked { spot } else { None };
            walk.target = Some(match walk.spot {
                Some(s) => spot_pos(g, s),
                None => ground,
            });
        }
    }
    let Some(target) = walk.target else { return };
    let (px, pz) = (g.village.player_x, g.village.player_z);
    let left = Vec2::new(target.x - px, target.z - pz);
    let arrive = match walk.spot {
        Some(Spot::Place(_)) => INTERACT_RANGE,
        Some(Spot::Npc(_)) => 1.6,
        None => 0.2,
    };
    if left.length() < arrive {
        let spot = walk.spot;
        *walk = Walk::default();
        match spot {
            Some(Spot::Place(i)) => {
                let interact = g.village.places[i].interact.clone();
                visit(g, &mut ui, &locale, &interact);
            }
            Some(Spot::Npc(i)) => {
                let id = g.village.npcs[i].id.clone();
                g.talk_to(&id);
            }
            None => {}
        }
        return;
    }
    let dt = time.delta_secs().min(0.25).min(left.length() / 5.0);
    g.village.move_player(left.x, left.y, dt);
    let moved = Vec2::new(g.village.player_x - px, g.village.player_z - pz).length();
    if moved < dt * 0.5 {
        *walk = Walk::default(); // stopped by a wall or the village edge
    }
}
fn spot_pos(g: &GameState, s: Spot) -> Vec3 {
    let (x, z) = match s {
        Spot::Place(i) => (g.village.places[i].x, g.village.places[i].z),
        Spot::Npc(i) => (g.village.npcs[i].x, g.village.npcs[i].z),
    };
    Vec3::new(x, 0.0, z)
}

pub fn sync_player(
    game: Res<Game>,
    walk: Res<Walk>,
    time: Res<Time>,
    player: Single<(&mut Transform, &mut Actor), With<PlayerMarker>>,
) {
    let (mut t, mut actor) = player.into_inner();
    let v = &game.0.village;
    if !in_village(&game.0) {
        return;
    }
    let base = origin(&game.0);
    t.translation = base + Vec3::new(v.player_x, 0.0, v.player_z);
    let mut face = |to: Vec3| {
        let d = to - t.translation;
        if d.xz().length() > 0.05 {
            let turn = Quat::from_rotation_y(d.x.atan2(d.z));
            t.rotation = t.rotation.slerp(turn, (time.delta_secs() * 12.0).min(1.0));
        }
    };
    actor.base = if let Some(target) = walk.target {
        face(base + target);
        Clip::Walk
    } else {
        Clip::Idle
    };
    let near = game.0.gather.nodes.iter().find(|n| {
        base == Vec3::ZERO
            && n.hp > 0.0
            && Vec2::new(n.x - v.player_x, n.z - v.player_z).length() <= GATHER_REACH
    });
    if let (Some(n), Clip::Idle, false) = (near, actor.base, actor.busy()) {
        face(Vec3::new(n.x, 0.0, n.z));
        actor.play_once(Clip::Slice);
    }
}
/// Same reach as `GameState::tick_village`.
const GATHER_REACH: f32 = 3.0;

/// Gathered nodes shrink away and pop back when they regrow.
pub fn sync_nodes(
    game: Res<Game>,
    time: Res<Time>,
    mut nodes: Query<(&mut NodeMarker, &mut Transform)>,
) {
    for (mut node, mut t) in &mut nodes {
        let full = *node.size.get_or_insert(t.scale.x);
        let alive = game
            .0
            .gather
            .nodes
            .get(node.index)
            .is_some_and(|n| n.hp > 0.0);
        let goal = if alive { full } else { 0.001 };
        let k = (time.delta_secs() * 10.0).min(1.0);
        let next = t.scale.x + (goal - t.scale.x) * k;
        if (next - t.scale.x).abs() > 0.0005 {
            t.scale = Vec3::splat(next);
        }
    }
}

/// Follows the player in the village; frames the lane in battle.
/// Where the last chapter looks while there is talk: what, how much of it, and
/// from how high.
fn close_up(g: &GameState) -> Option<(Vec3, f32, f32)> {
    let s = &g.story;
    let hall = s.ground() == Ground::Temple;
    if s.part != 8 || !(g.talking() || hall) || !in_village(g) {
        return None;
    }
    let back = |far: f32, up: f32| Vec3::new(-far, up, -far);
    match s.ground() {
        Ground::Temple => Some((back(2.2, 2.0), 11.5, 0.72)),
        // Low enough for a star.
        Ground::Crossing if s.one_star() => Some((back(2.8, 3.0), 11.0, 0.42)),
        Ground::Crossing if s.since("cross8") && !s.step.starts_with("look8") => {
            Some((back(2.2, 1.0), 10.5, 0.85))
        }
        Ground::Summit if s.dinner() => Some((back(0.6, 0.8), 11.5, 0.95)),
        _ => None,
    }
}

pub fn camera_rig(
    game: Res<Game>,
    time: Res<Time>,
    windows: Query<&Window>,
    ui: Res<UiState>,
    camera: Single<(&mut Transform, &mut DistanceFog), With<Camera3d>>,
    mut clear: ResMut<ClearColor>,
    mut was: Local<Option<Stage>>,
) {
    let Ok(w) = windows.single() else { return };
    let (mut t, mut fog) = camera.into_inner();
    let aspect = w.width() / w.height().max(1.0);
    let stage = stage(&game.0);
    // Half of the vertical field of view (Bevy's default 45 degrees).
    let half = (std::f32::consts::FRAC_PI_4 / 2.0).tan();
    let look = |target: Vec3, back: Vec3, distance: f32, ndc: Vec2| {
        let mut t =
            Transform::from_translation(target + back * distance).looking_at(target, Vec3::Y);
        let shift = t.right() * (ndc.x * half * aspect) + t.up() * (ndc.y * half);
        t.translation -= shift * distance;
        t
    };
    let follow = |at: Vec3| {
        let distance = if aspect < 1.0 { 25.0 } else { 21.0 };
        // Wide screens are low: words and answers cover their lower half.
        let lift = if aspect > 1.0 && game.0.talking() {
            0.42
        } else {
            0.0
        };
        let back = Vec3::new(1.0, 1.15, 1.0).normalize();
        look(at + Vec3::Y * 0.8, back, distance, Vec2::new(0.0, lift))
    };
    let v = &game.0.village;
    let goal = if game.0.story.in_temple() {
        // The doors above the box with the words and answers.
        let distance = (13.5 / (2.0 * half * aspect)).max(17.0);
        let lift = if aspect < 1.0 { 0.32 } else { 0.40 };
        let back = Vec3::new(1.0, 0.8, 1.0).normalize();
        look(
            origin(&game.0) + DOORS,
            back,
            distance,
            Vec2::new(0.0, lift),
        )
    } else if stage == Stage::Village && game.0.talking() && game.0.story.ground() == Ground::Ruins
    {
        // The whole door and what is written over it, above the words.
        let distance = (11.0 / (2.0 * half * aspect)).max(18.0);
        let lift = if aspect < 1.0 { 0.24 } else { 0.42 };
        let back = Vec3::new(1.0, 0.72, 1.0).normalize();
        let at = origin(&game.0) + Vec3::new(-5.0, 2.4, -5.0);
        look(at, back, distance, Vec2::new(0.0, lift))
    } else if let Some((at, wide, steep)) = close_up(&game.0) {
        let distance = (wide / (2.0 * half * aspect)).max(if aspect > 1.0 { 23.0 } else { 18.0 });
        let lift = if aspect < 1.0 { 0.26 } else { 0.42 };
        let back = Vec3::new(1.0, steep, 1.0).normalize();
        look(origin(&game.0) + at, back, distance, Vec2::new(0.0, lift))
    } else if stage == Stage::Village && game.0.talking() && game.0.story.crack().is_some() {
        // The pillar and the sky above it, over the heads of everybody.
        let wide = aspect > 1.0;
        let distance = (12.0 / (2.0 * half * aspect)).max(if wide { 25.0 } else { 20.0 });
        let lift = if wide { 0.42 } else { 0.2 };
        let back = Vec3::new(1.0, 0.62, 1.0).normalize();
        let at = origin(&game.0) + Vec3::new(-3.4, 2.8, -3.4);
        look(at, back, distance, Vec2::new(0.0, lift))
    } else if stage == Stage::Village && game.0.talking() && game.0.story.sky_cracks() {
        // Lying on the bridge: more sky than river.
        let back = Vec3::new(1.0, 0.16, 1.0).normalize();
        let lift = if aspect < 1.0 { 0.12 } else { 0.2 };
        let at = origin(&game.0) + Vec3::new(-6.0, 4.6, -6.0);
        look(at, back, 24.0, Vec2::new(0.0, lift))
    } else if stage == Stage::Village && game.0.talking() && game.0.story.bridge_joined() {
        // Those at the near end, and what lies over the river beyond them.
        let distance = (15.0 / (2.0 * half * aspect)).max(20.0);
        let lift = if aspect < 1.0 { 0.18 } else { 0.3 };
        let back = Vec3::new(1.0, 1.0, 1.0).normalize();
        let west = match aspect < 1.0 {
            // Breakfast is at the near end.
            true if game.0.story.part == 7 => -5.0,
            true => -9.0,
            false => -5.5,
        };
        let at = origin(&game.0) + Vec3::new(west, 0.8, -1.6);
        look(at, back, distance, Vec2::new(0.0, lift))
    } else if stage == Stage::Village {
        follow(origin(&game.0) + Vec3::new(v.player_x, 0.0, v.player_z))
    } else if let (Stage::Harvest, Some(run)) = (stage, &game.0.harvest) {
        follow(FIELD + Vec3::new(run.x, 0.0, run.z))
    } else if stage == Stage::Town && game.0.talking() {
        // Close to those who talk, above the box with their words.
        let distance = (9.0 / (2.0 * half * aspect)).max(12.0);
        let back = Vec3::new(0.0, 0.8, 1.0).normalize();
        let at = TOWN + Vec3::new(0.7, 1.2, 0.0);
        // Wide screens are low: the answers cover their lower half.
        let lift = if aspect < 1.0 { 0.15 } else { 0.38 };
        look(at, back, distance, Vec2::new(0.0, lift))
    } else if stage == Stage::Town {
        // Upright screens show the whole settlement; wide ones come closer and
        // are dragged up and down.
        let free = (w.height() - 250.0).max(120.0) / w.height();
        let wide = TOWN_WIDTH / (2.0 * half * aspect);
        let deep = TOWN_DEPTH * 0.85 / (2.0 * half * free);
        let back = Vec3::new(0.0, 1.3, 1.0).normalize();
        let distance = wide.max(deep.min(27.0));
        let hidden = (1.0 - distance / deep).max(0.0) * TOWN_DEPTH * 0.5;
        let at = TOWN + Vec3::Z * hidden * (ui.town_pan * 2.0 - 1.0);
        look(at, back, distance, Vec2::ZERO)
    } else {
        // Fit 14 world units of lane into the part of the screen above/beside the board.
        let field = ui.field(w.width(), w.height());
        let share = field.width() / w.width();
        let distance = 14.0 / (2.0 * half * aspect * share);
        let c = field.center();
        let ndc = Vec2::new(c.x / w.width() * 2.0 - 1.0, 1.0 - c.y / w.height() * 2.0);
        look(
            Vec3::new(LANE_X + 3.8, 1.5, 0.0),
            Vec3::new(0.0, 0.5, 1.0).normalize(),
            distance,
            ndc,
        )
    };
    let blend = if *was == Some(stage) && stage != Stage::Lane {
        1.0 - (-time.delta_secs() * 7.0).exp()
    } else {
        1.0
    };
    *was = Some(stage);
    t.translation = t.translation.lerp(goal.translation, blend);
    t.rotation = goal.rotation;
    let sky = if game.0.dungeon.is_some() {
        CAVE
    } else {
        sky_color(&game.0)
    };
    if clear.0 != sky {
        clear.0 = sky;
        fog.color = sky;
    }
}

pub fn dress_lane(
    game: Res<Game>,
    mut sets: Query<(&LaneSet, &mut Visibility, Has<Blossom>)>,
    ground: Single<&MeshMaterial3d<StandardMaterial>, With<LaneGround>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    mut last: Local<Option<(bool, bool, Option<Fight>)>>,
) {
    let cave = game.0.dungeon.is_some();
    // The fights of the last chapter bring their own surroundings.
    let own = game
        .0
        .story
        .fight()
        .filter(|f| !cave && f.behind_the_door());
    let winter = game.0.story.winter();
    if *last == Some((cave, winter, own)) {
        return;
    }
    *last = Some((cave, winter, own));
    for (set, mut v, flower) in &mut sets {
        *v = if set.cave == cave && !(flower && winter) && own.is_none() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
    if let Some(mut m) = mats.get_mut(&ground.0) {
        m.base_color = if cave {
            Color::srgb(0.50, 0.46, 0.45)
        } else if let Some(fight) = own {
            crate::balance::lane_floor(fight)
        } else {
            frosted(GRASS, 0.95, winter)
        };
    }
}

pub fn place_labels(
    game: Res<Game>,
    ui: Res<UiState>,
    camera: Single<(&Camera, &GlobalTransform), With<Camera3d>>,
    mut labels: Query<(&WorldLabel, &mut Node, &mut Visibility, Has<DoorLabel>)>,
) {
    let v = &game.0.village;
    let here = origin(&game.0) + Vec3::new(v.player_x, 0.0, v.player_z);
    let show = in_village(&game.0) && !ui.covers_world(&game.0);
    for (label, mut node, mut visible, door) in &mut labels {
        let show = show && (!door || game.0.story.little_door());
        let near = label.0.xz().distance(here.xz()) < 13.0;
        match camera.0.world_to_viewport(camera.1, label.0) {
            // Not underneath the player card and item counters.
            Ok(at) if show && near && at.y > 118.0 => {
                *visible = Visibility::Inherited;
                node.left = px(at.x);
                node.top = px(at.y);
            }
            _ => *visible = Visibility::Hidden,
        }
    }
}
