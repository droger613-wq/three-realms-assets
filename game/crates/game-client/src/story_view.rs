//! What the story puts into the world: the forest of the first scene, people
//! who come and go, a pointer to the next goal, the flag, the wall, the sky.
use crate::{
    actors::Actor,
    cast,
    scene::{in_village, origin, stage, Kit, Stage, TreeParts, WorldLabel, FLOWERS, SKY},
    theme::{emblems, text_bundle, HONEY, LEAF, ROOF_BLUE, TIMBER},
    town_view::TOWN,
    ui::UiState,
    Game, UiLocale,
};
use bevy::{gltf::Gltf, prelude::*};
use game_core::{
    state::GameState,
    story::{Side, Sky},
    world::{Npc, WELL},
};

/// Centre of the first scene in the world.
pub const FOREST: Vec3 = Vec3::new(-400.0, 0.0, 0.0);
/// Corner of the wall around the settlement.
const WALL: Vec2 = Vec2::new(11.0, 13.6);
const FENCE: f32 = 2.3;
const CLOTH: Vec2 = Vec2::new(2.5, 1.75);
const CLOTH_TOP: f32 = 3.9;

#[derive(Component)]
pub struct Person(String);
/// Bobs a little, for creatures without a skeleton.
#[derive(Component)]
pub struct Bob(f32);
#[derive(Component)]
pub struct Pointer3d;
#[derive(Component)]
pub struct Pole;
/// Cloth of the flag, with its emblem.
#[derive(Component)]
pub struct Cloth(Handle<StandardMaterial>);
#[derive(Component)]
pub struct WallPiece;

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
    forest(&mut kit);
    let unlit = |color, texture| StandardMaterial {
        base_color: color,
        base_color_texture: texture,
        unlit: true,
        double_sided: true,
        cull_mode: None,
        alpha_mode: AlphaMode::Mask(0.5),
        ..default()
    };
    // An arrow pointing down at where to go next.
    let arrow = kit.meshes.add(Cone::new(0.6, 1.3).mesh().resolution(4));
    let gold = kit.mats.add(unlit(HONEY, None));
    kit.commands.spawn((
        Mesh3d(arrow),
        MeshMaterial3d(gold),
        Transform::from_rotation(Quat::from_rotation_x(std::f32::consts::PI)),
        Visibility::Hidden,
        Pointer3d,
    ));
    let pole = kit.meshes.add(Cylinder::new(0.09, 4.9));
    let timber = kit.mat(TIMBER);
    kit.commands.spawn((
        Mesh3d(pole),
        MeshMaterial3d(timber),
        Transform::from_translation(TOWN + Vec3::Y * 2.4),
        Visibility::Hidden,
        Pole,
    ));
    let sheet = |kit: &mut Kit, size: Vec2| kit.meshes.add(Rectangle::from_size(size));
    let cloth = sheet(&mut kit, CLOTH);
    let blue = kit.mats.add(unlit(ROOF_BLUE, None));
    let emblem = sheet(&mut kit, Vec2::splat(1.4));
    let picture = kit.mats.add(unlit(Color::WHITE, None));
    kit.commands
        .spawn((
            Mesh3d(cloth),
            MeshMaterial3d(blue),
            Transform::from_translation(TOWN),
            Visibility::Hidden,
            Cloth(picture.clone()),
        ))
        .with_child((
            Mesh3d(emblem),
            MeshMaterial3d(picture),
            Transform::from_xyz(0.0, 0.0, 0.03),
        ));
}

fn forest(kit: &mut Kit) {
    let trees = TreeParts::new(kit);
    let ground = kit.meshes.add(Plane3d::default().mesh().size(220.0, 220.0));
    let grass = kit.mat(Color::srgb(0.47, 0.65, 0.38));
    let earth = kit.mat(Color::srgb(0.70, 0.62, 0.44));
    kit.commands.spawn((
        Mesh3d(ground),
        MeshMaterial3d(grass),
        Transform::from_translation(FOREST),
    ));
    // A trail from where the hero wakes up to the bushes.
    for i in 0..9 {
        let t = i as f32 / 8.0;
        let bend = (t * 7.0).sin() * 0.5;
        let patch = kit.meshes.add(Cylinder::new(1.0, 0.03));
        kit.commands.spawn((
            Mesh3d(patch),
            MeshMaterial3d(earth.clone()),
            Transform::from_translation(
                FOREST + Vec3::new(5.5 - 9.0 * t + bend, 0.01, 6.0 - 10.0 * t - bend),
            )
            .with_scale(Vec3::new(1.1, 1.0, 0.9)),
        ));
    }
    let at = |x: f32, z: f32| FOREST + Vec3::new(x, 0.0, z);
    // Where the village has its well, the forest has a rock to walk around.
    let rock = "models/props/prop_rock_cluster.glb";
    kit.model(rock, at(WELL.0, WELL.1), 0.75, 0.3);
    kit.model("models/props/prop_dead_tree.glb", at(-8.6, -4.4), 0.8, 0.9);
    for (i, (x, z)) in [
        (3.0, 7.8),
        (7.6, 4.2),
        (1.4, 1.2),
        (-5.6, -3.0),
        (4.0, -3.4),
        (-6.0, 5.0),
    ]
    .iter()
    .enumerate()
    {
        kit.model(FLOWERS, at(*x, *z), 0.8, i as f32);
    }
    for i in 0..150 {
        let a = i as f32 * 2.399;
        let r = 11.8 + i as f32 * 0.16;
        // Keep the view from the camera's side clear.
        if (a.cos() + a.sin()) * r > 11.0 {
            continue;
        }
        let size = 1.1 + (i * 7 % 5) as f32 * 0.16;
        trees.spawn(kit, at(a.cos() * r, a.sin() * r), size, i);
    }
    // Bushes Lika hides behind.
    for (i, (x, z)) in [(-5.4, -4.4), (-3.4, -6.4), (-5.2, -6.2)]
        .iter()
        .enumerate()
    {
        let bush = trees.spawn(kit, at(*x, *z) - Vec3::Y * 0.75, 0.62, i);
        kit.commands.entity(bush).insert(Name::new("bush"));
    }
}

/// Spawn whoever has arrived, remove whoever has left.
pub fn sync_people(
    mut commands: Commands,
    game: Res<Game>,
    assets: Res<AssetServer>,
    locale: Res<UiLocale>,
    time: Res<Time>,
    mut coming: Local<(Option<(Side, u8)>, Vec<UntypedHandle>)>,
    there: Query<(Entity, &Person)>,
    mut bobs: Query<(&Bob, &mut Transform)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
) {
    let g = &game.0;
    if g.story.active() && coming.0 != Some((g.story.side(), g.story.part)) {
        // Load them ahead, so nobody is missing when it is their turn.
        let load = |id: &&str| {
            let look = cast::person(id);
            if look.walk.is_some() {
                assets.load::<Gltf>(look.model).untyped()
            } else {
                let scene = format!("{}#Scene0", look.model);
                assets.load::<WorldAsset>(scene).untyped()
            }
        };
        coming.0 = Some((g.story.side(), g.story.part));
        coming.1 = Vec::from_iter(g.story.cast().iter().map(load));
    }
    let here = origin(g);
    let key = |town: bool, n: &Npc| {
        let lies = g.story.lies_down(&n.id);
        let away = g.story.looks_away(&n.id);
        format!("{town}{here}{}{}{}{lies}{away}", n.id, n.x, n.z)
    };
    let guests = g.story.town_guests();
    let village = g.village.npcs.iter().map(|n| (key(false, n), here, n));
    let town = guests.iter().map(|n| (key(true, n), TOWN, n));
    let wanted: Vec<_> = village.chain(town).collect();
    let mut known = vec![];
    for (e, p) in &there {
        // In another language everyone comes in again, with a new name tag.
        if wanted.iter().any(|w| w.0 == p.0) && !locale.is_changed() {
            known.push(p.0.clone());
        } else {
            commands.entity(e).despawn();
        }
    }
    for (key, base, n) in wanted.into_iter().filter(|w| !known.contains(&w.0)) {
        let look = cast::person(&n.id);
        let mut at = base + Vec3::new(n.x, 0.04, n.z);
        if n.id == "umbrella" && g.story.crack() == Some(2) {
            // Inside the door, above the broken pillar.
            at.y += crate::summit::DOORSTEP;
        }
        let turn = match base == TOWN {
            true => 0.0,
            // Not yet: he looks at the rails.
            _ if g.story.looks_away(&n.id) => 0.7 + std::f32::consts::PI,
            _ => 0.7,
        };
        let mut place = Transform::from_translation(at)
            .with_scale(Vec3::splat(look.size))
            .with_rotation(Quat::from_rotation_y(turn));
        let lies = g.story.lies_down(&n.id);
        if lies {
            // On the back, or on the side with four legs.
            let down = std::f32::consts::FRAC_PI_2;
            place.rotation *= if n.id == "wolf" {
                Quat::from_rotation_z(down)
            } else {
                Quat::from_rotation_x(-down)
            };
            place.translation.y += 0.3;
        }
        let mut who = commands.spawn((place, Visibility::default(), Person(key.clone())));
        if n.id == "shadow" {
            who.insert(crate::vault::Shade);
        }
        if n.id == "king" {
            crate::capital::crown(&mut who, &mut meshes, &mut mats);
        }
        if n.id == "armor" {
            who.insert(crate::capital::EMPTY_STEEL);
        }
        if n.id == "umbrella" {
            crate::vault::hold_umbrella(&mut who, &assets, None);
        }
        if n.id == "haru" {
            crate::vault::hold_umbrella(&mut who, &assets, Some(crate::vault::MENDED));
        }
        if look.walk.is_some() {
            who.insert(Actor::new(&assets, look.model));
        } else {
            let scene = assets.load(format!("{}#Scene0", look.model));
            who.insert((WorldAssetRoot(scene), Bob(look.size)));
        }
        if base != TOWN {
            let tall = if lies { 0.8 } else { look.size * look.tall };
            let over = at + Vec3::Y * (tall + 0.35);
            label(&mut commands, &locale.with_name(&n.name_key, g), over, LEAF).insert(Person(key));
        }
    }
    for (b, mut t) in &mut bobs {
        let k = (time.elapsed_secs() * 4.0 + t.translation.x).sin() * 0.05;
        t.scale = Vec3::new(1.0 - k, 1.0 + k, 1.0 - k) * b.0;
    }
}

/// Name tag over something in the village or forest.
pub fn label<'a>(
    commands: &'a mut Commands,
    name: &str,
    at: Vec3,
    color: Color,
) -> EntityCommands<'a> {
    let mut tag = commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            padding: UiRect::axes(px(9), px(2)),
            border_radius: BorderRadius::all(px(10)),
            ..default()
        },
        BackgroundColor(color.with_alpha(0.92)),
        UiTransform::from_translation(Val2::percent(-50.0, -50.0)),
        Visibility::Hidden,
        GlobalZIndex(1),
        WorldLabel(at),
    ));
    tag.with_child(text_bundle(name, 13.0, Color::WHITE));
    tag
}

pub fn point_the_way(
    game: Res<Game>,
    ui: Res<UiState>,
    time: Res<Time>,
    arrow: Single<(&mut Transform, &mut Visibility), With<Pointer3d>>,
) {
    let (mut t, mut visible) = arrow.into_inner();
    let g = &game.0;
    let spot = g
        .goal_spot()
        .filter(|_| in_village(g) && !ui.covers_world(g));
    let Some((x, z)) = spot else {
        visible.set_if_neq(Visibility::Hidden);
        return;
    };
    visible.set_if_neq(Visibility::Inherited);
    let building = g.village.places.iter().any(|p| (p.x, p.z) == (x, z));
    let height = if building { 6.0 } else { 3.4 };
    let now = time.elapsed_secs();
    let hop = (now * 4.0).sin() * 0.25;
    t.translation = origin(g) + Vec3::new(x, height + hop, z);
    t.rotation = Quat::from_rotation_y(now * 1.5) * Quat::from_rotation_x(std::f32::consts::PI);
}

pub fn sync_flag(
    game: Res<Game>,
    assets: Res<AssetServer>,
    time: Res<Time>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    mut pole: Single<&mut Visibility, (With<Pole>, Without<Cloth>)>,
    cloth: Single<(&Cloth, &mut Transform, &mut Visibility)>,
    mut shown: Local<Option<(Side, u8)>>,
) {
    let story = &game.0.story;
    let show = |yes| {
        if yes {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        }
    };
    pole.set_if_neq(show(story.pole_stands()));
    let (cloth, mut t, mut visible) = cloth.into_inner();
    let flag = story.flag();
    visible.set_if_neq(show(flag.is_some()));
    let high = TOWN.y + CLOTH_TOP;
    let now = flag.map(|f| (story.side(), f));
    if *shown != now {
        *shown = now;
        if let (Some(i), Some(mut m)) = (flag, mats.get_mut(&cloth.0)) {
            let name = emblems(&game.0)[i as usize % 3];
            m.base_color_texture = Some(assets.load(format!("ui/{name}.png")));
        }
        t.translation.y = 1.0;
    }
    let up = t.translation.y + (high - t.translation.y) * (time.delta_secs() * 1.6).min(1.0);
    let sway = (time.elapsed_secs() * 1.7).sin() * 0.16;
    t.rotation = Quat::from_rotation_y(sway) * Quat::from_rotation_x(-0.35);
    let side = Quat::from_rotation_y(sway) * Vec3::X * (CLOTH.x / 2.0 + 0.08);
    t.translation = Vec3::new(TOWN.x, up, TOWN.z) + side;
}

pub fn sync_wall(
    mut commands: Commands,
    game: Res<Game>,
    assets: Res<AssetServer>,
    pieces: Query<Entity, With<WallPiece>>,
) {
    let wall = game.0.town.wall;
    if wall == !pieces.is_empty() || (wall && stage(&game.0) != Stage::Town) {
        return;
    }
    if !wall {
        return pieces.iter().for_each(|e| commands.entity(e).despawn());
    }
    let fence: Handle<WorldAsset> = assets.load("models/props/prop_wooden_fence.glb#Scene0");
    let mut put = |x: f32, z: f32, turn: f32| {
        commands.spawn((
            WorldAssetRoot(fence.clone()),
            Transform::from_translation(TOWN + Vec3::new(x, 0.0, z))
                .with_rotation(Quat::from_rotation_y(turn))
                .with_scale(Vec3::new(1.0, 1.25, 1.0)),
            Visibility::default(),
            WallPiece,
        ));
    };
    let across = (WALL.x * 2.0 / FENCE) as i32;
    for i in 0..across {
        let x = (i as f32 + 0.5) * WALL.x * 2.0 / across as f32 - WALL.x;
        put(x, -WALL.y, 0.0);
        // The gate is at the front, where the hero stands.
        if !(-5.0..-1.0).contains(&x) {
            put(x, WALL.y, 0.0);
        }
    }
    let deep = (WALL.y * 2.0 / FENCE) as i32;
    for i in 0..deep {
        let z = (i as f32 + 0.5) * WALL.y * 2.0 / deep as f32 - WALL.y;
        for x in [-WALL.x, WALL.x] {
            put(x, z, std::f32::consts::FRAC_PI_2);
        }
    }
}

/// Time of day of the story; elsewhere it is always a sunny day.
fn hour(g: &GameState) -> Sky {
    if g.dungeon.is_some() || g.harvest.is_some() {
        Sky::Day
    } else {
        g.story.sky()
    }
}
pub fn sky_color(g: &GameState) -> Color {
    match hour(g) {
        Sky::Day if g.story.winter() && g.dungeon.is_none() => Color::srgb(0.79, 0.85, 0.90),
        Sky::Day => SKY,
        Sky::Dusk => Color::srgb(0.93, 0.69, 0.52),
        Sky::Night => Color::srgb(0.13, 0.15, 0.29),
        Sky::Temple => crate::temple::DARK,
    }
}
pub fn sync_sky(
    game: Res<Game>,
    mut ambient: ResMut<GlobalAmbientLight>,
    mut sun: Single<&mut DirectionalLight>,
    mut last: Local<Option<Sky>>,
) {
    let now = hour(&game.0);
    if *last == Some(now) {
        return;
    }
    *last = Some(now);
    let (soft, brightness, light, strength) = match now {
        Sky::Day => ((1.0, 0.96, 0.90), 750.0, (1.0, 0.95, 0.85), 11_500.0),
        Sky::Dusk => ((1.0, 0.88, 0.80), 680.0, (1.0, 0.80, 0.60), 8_500.0),
        Sky::Night => ((0.55, 0.65, 1.0), 480.0, (0.60, 0.70, 1.0), 2_600.0),
        Sky::Temple => ((0.86, 0.88, 1.0), 620.0, (0.95, 0.92, 1.0), 6_500.0),
    };
    ambient.color = Color::srgb(soft.0, soft.1, soft.2);
    ambient.brightness = brightness;
    sun.color = Color::srgb(light.0, light.1, light.2);
    sun.illuminance = strength;
}
