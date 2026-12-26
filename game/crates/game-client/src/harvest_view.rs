//! 3D side of a harvest run: the field, the crowd, strikes and the drag stick.
use crate::{
    act::Press,
    actors::{Actor, Clip},
    cast,
    input::Pointer,
    lane::{element_color, BoltArt},
    scene::{Kit, PlayerMarker, TreeParts, FLOWERS},
    theme::{PLASTER, TIMBER_DARK},
    ui::UiState,
    Game,
};
use bevy::prelude::*;
use game_core::{
    harvest::{Area, Growth, ARENA},
    orb::OrbColor,
};

/// Centre of the field in the world.
pub const FIELD: Vec3 = Vec3::new(0.0, 0.0, 600.0);
/// Finger travel (logical pixels) for full walking speed.
const STICK: f32 = 56.0;

#[derive(Resource)]
pub struct FieldArt {
    trees: TreeParts,
    grass: Handle<Mesh>,
    grass_mat: Handle<StandardMaterial>,
    ground_mat: Handle<StandardMaterial>,
    meat: (Handle<Mesh>, Handle<StandardMaterial>),
    sand: Handle<StandardMaterial>,
    charcoal: Handle<StandardMaterial>,
    disc: Handle<Mesh>,
    ring: Handle<Mesh>,
    arc: Handle<Mesh>,
    glow: [Handle<StandardMaterial>; OrbColor::COUNT],
    slash: Handle<StandardMaterial>,
}
/// Everything that belongs to the current run.
#[derive(Component)]
pub struct RunPiece;
#[derive(Component)]
pub struct PlantView(usize, f32);
#[derive(Component)]
pub struct TuftView(usize);
#[derive(Component)]
pub struct FoeView {
    id: u32,
    size: f32,
    wobbles: bool,
    lift: f32,
    seen_hp: f32,
    squash: f32,
}
#[derive(Component)]
pub struct DropView(u32);
/// Flat flash on the ground, or a spark flying off (when it has a velocity).
#[derive(Component)]
pub struct Flash {
    age: f32,
    life: f32,
    size: f32,
    fly: Vec3,
}
#[derive(Component)]
pub struct Stick {
    knob: bool,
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
    let trees = TreeParts::new(&mut kit);
    let ground_mat = kit.mat(Color::WHITE);
    let ground = kit.meshes.add(Plane3d::default().mesh().size(220.0, 220.0));
    kit.commands.spawn((
        Mesh3d(ground),
        MeshMaterial3d(ground_mat.clone()),
        Transform::from_translation(FIELD),
    ));
    let glow = OrbColor::ALL.map(|c| {
        kit.mats.add(StandardMaterial {
            base_color: element_color(c).with_alpha(0.55),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        })
    });
    let slash = kit.mats.add(StandardMaterial {
        base_color: Color::srgba(1.0, 0.98, 0.9, 0.5),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        cull_mode: None,
        ..default()
    });
    let art = FieldArt {
        grass: kit.meshes.add(grass_mesh()),
        grass_mat: kit.mat(Color::WHITE),
        ground_mat,
        meat: (
            kit.meshes.add(Sphere::new(0.26).mesh().ico(1).unwrap()),
            kit.mat(Color::srgb(0.75, 0.36, 0.26)),
        ),
        sand: kit.mat(Color::srgb(0.92, 0.82, 0.57)),
        charcoal: kit.mat(Color::srgb(0.20, 0.18, 0.22)),
        disc: kit.meshes.add(Circle::new(1.0)),
        ring: kit.meshes.add(Annulus::new(0.86, 1.0)),
        arc: kit.meshes.add(CircularSector::from_degrees(1.0, 150.0)),
        glow,
        slash,
        trees,
    };
    commands.insert_resource(art);
    for knob in [false, true] {
        let size = if knob { 52.0 } else { 116.0 };
        commands.spawn((
            Node {
                position_type: PositionType::Absolute,
                width: px(size),
                height: px(size),
                border: UiRect::all(px(3)),
                border_radius: BorderRadius::all(px(size / 2.0)),
                ..default()
            },
            BackgroundColor(PLASTER.with_alpha(if knob { 0.8 } else { 0.2 })),
            BorderColor::all(TIMBER_DARK.with_alpha(0.5)),
            UiTransform::from_translation(Val2::percent(-50.0, -50.0)),
            Visibility::Hidden,
            GlobalZIndex(4),
            Stick { knob },
        ));
    }
}
/// A clump of blades as one mesh, so hundreds draw together.
fn grass_mesh() -> Mesh {
    let blade = |i: usize| {
        let a = i as f32 * 2.4;
        let tall = 0.62 + (i * 3 % 5) as f32 * 0.07;
        let lean = Quat::from_euler(EulerRot::YXZ, a, 0.32, 0.0);
        let root = Vec3::new(a.sin(), 0.0, a.cos()) * (0.08 + 0.05 * i as f32);
        Cone::new(0.13, tall)
            .mesh()
            .resolution(3)
            .build()
            .transformed_by(Transform::from_xyz(0.0, tall / 2.0, 0.0))
            .transformed_by(Transform::from_translation(root).with_rotation(lean))
    };
    let mut mesh = blade(0);
    for i in 1..10 {
        mesh.merge(&blade(i)).expect("same attributes");
    }
    mesh
}
fn area_colors(area: Area) -> (Color, Color) {
    match area {
        Area::Meadow => (
            Color::srgb(0.545, 0.722, 0.408),
            Color::srgb(0.47, 0.76, 0.27),
        ),
        Area::Woods => (Color::srgb(0.44, 0.61, 0.38), Color::srgb(0.34, 0.62, 0.30)),
        Area::Quarry => (Color::srgb(0.74, 0.67, 0.53), Color::srgb(0.72, 0.68, 0.30)),
    }
}

/// Drag anywhere to walk; advances the run.
pub fn play(
    pointer: Res<Pointer>,
    press: Res<Press>,
    time: Res<Time>,
    ui: Res<UiState>,
    mut game: ResMut<Game>,
    mut sticks: Query<(&Stick, &mut Node, &mut Visibility)>,
) {
    let g = &mut game.0;
    let playing = g.harvest.as_ref().is_some_and(|r| r.offer.is_empty()) && !ui.covers_world(g);
    let held = playing && pointer.down && !press.on_ui;
    let pull = ((pointer.pos - pointer.start) / STICK).clamp_length_max(1.0);
    for (stick, mut node, mut visible) in &mut sticks {
        *visible = if held {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        let shift = if stick.knob { pull * STICK } else { Vec2::ZERO };
        let at = pointer.start + shift;
        if held {
            (node.left, node.top) = (px(at.x), px(at.y));
        }
    }
    if !playing {
        return;
    }
    let steer = if held && pull.length() > 0.12 {
        pull
    } else {
        Vec2::ZERO
    };
    // Screen right and down, turned onto the ground for the diagonal camera.
    let k = std::f32::consts::FRAC_1_SQRT_2;
    let (dx, dz) = ((steer.x + steer.y) * k, (steer.y - steer.x) * k);
    // Slow frames are split so nothing jumps past anything.
    let mut left = time.delta_secs().min(0.25);
    while left > 0.0 {
        let step = left.min(0.04);
        g.tick_harvest(step, dx, dz);
        left -= step;
    }
}

const DEAD_TREE: &str = "models/props/prop_dead_tree.glb";
const ROCKS: &str = "models/props/prop_rock_cluster.glb";

/// The edge of the field and what lies around: woods, or bare rocks at the
/// quarry; flowers on the meadow.
fn surround(kit: &mut Kit, trees: &TreeParts, area: Area) {
    for i in 0..120 {
        let along = (i % 30) as f32 / 30.0 * 2.0 - 1.0;
        let out = ARENA + 3.5 + (i * 7 % 5) as f32 * 1.1;
        let along = along * (ARENA + 5.0);
        let (x, z) = [(along, out), (out, -along), (-along, -out), (-out, along)][i / 30];
        // Low bushes on the camera's side, so they never hide the hero.
        let near = if i < 60 { 0.5 } else { 1.0 };
        let size = (1.1 + (i * 13 % 7) as f32 * 0.13) * near;
        let (at, turn) = (FIELD + Vec3::new(x, 0.0, z), i as f32 * 2.4);
        let e = match (area, i % 5) {
            (Area::Quarry, 0 | 3) => kit.model(DEAD_TREE, at, size, turn),
            (Area::Quarry, _) => kit.model(ROCKS, at, size * 1.3, turn),
            _ => trees.spawn(kit, at, size, i),
        };
        kit.commands.entity(e).insert(RunPiece);
    }
    // Scattered over the field; low, because people walk right through.
    let (model, count, size) = match area {
        Area::Meadow => (FLOWERS, 26, 0.8),
        Area::Woods => (ROCKS, 9, 0.45),
        Area::Quarry => (ROCKS, 16, 0.55),
    };
    for i in 0..count {
        let r = ARENA * ((i as f32 + 1.5) / (count as f32 + 1.0)).sqrt();
        let a = i as f32 * 2.399;
        let at = FIELD + Vec3::new(a.cos() * r, 0.0, a.sin() * r);
        let e = kit.model(model, at, size, i as f32 * 1.7);
        kit.commands.entity(e).insert(RunPiece);
    }
}

pub fn sync_field(
    mut commands: Commands,
    game: Res<Game>,
    art: Res<FieldArt>,
    assets: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    pieces: Query<Entity, With<RunPiece>>,
    mut shown: Local<bool>,
) {
    let run = game.0.harvest.as_ref();
    if *shown == run.is_some() {
        return;
    }
    *shown = run.is_some();
    for e in &pieces {
        commands.entity(e).despawn();
    }
    let Some(run) = run else { return };
    let (ground, grass) = area_colors(run.area);
    for (handle, color) in [(&art.ground_mat, ground), (&art.grass_mat, grass)] {
        if let Some(mut m) = mats.get_mut(handle) {
            m.base_color = color;
        }
    }
    let mut kit = Kit {
        commands: &mut commands,
        meshes: &mut meshes,
        mats: &mut mats,
        assets: &assets,
    };
    surround(&mut kit, &art.trees, run.area);
    for (i, p) in run.plants.iter().enumerate() {
        let pos = FIELD + Vec3::new(p.x, 0.0, p.z);
        let turn = i as f32 * 2.4;
        let (e, size) = match p.growth {
            Growth::Tree if run.area == Area::Quarry => (kit.model(DEAD_TREE, pos, 0.9, turn), 0.9),
            Growth::Tree => (art.trees.spawn(&mut kit, pos, 0.9, i), 0.9),
            Growth::Rock => {
                let path = "models/props/mana_crystal_node.glb";
                (kit.model(path, pos, 1.0, turn), 1.0)
            }
            Growth::Herb => {
                let path = "models/products/herb_bundle.glb";
                (kit.model(path, pos + Vec3::Y * 0.3, 1.7, turn), 1.7)
            }
        };
        kit.commands
            .entity(e)
            .insert((RunPiece, PlantView(i, size)));
    }
    for (i, t) in run.tufts.iter().enumerate() {
        kit.commands.spawn((
            Mesh3d(art.grass.clone()),
            MeshMaterial3d(art.grass_mat.clone()),
            Transform::from_translation(FIELD + Vec3::new(t.x, 0.0, t.z))
                .with_rotation(Quat::from_rotation_y(i as f32)),
            bevy::light::NotShadowCaster,
            RunPiece,
            TuftView(i),
        ));
    }
}

pub fn sync_growth(
    game: Res<Game>,
    time: Res<Time>,
    mut plants: Query<(&PlantView, &mut Transform), Without<TuftView>>,
    mut tufts: Query<(&TuftView, &mut Transform)>,
) {
    let Some(run) = &game.0.harvest else { return };
    let k = (time.delta_secs() * 12.0).min(1.0);
    for (view, mut t) in &mut plants {
        let alive = run.plants.get(view.0).is_some_and(|p| p.hp > 0.0);
        let goal = if alive { view.1 } else { 0.001 };
        if (goal - t.scale.x).abs() > 0.002 {
            t.scale = Vec3::splat(t.scale.x + (goal - t.scale.x) * k);
        }
    }
    for (view, mut t) in &mut tufts {
        // Cut grass stays as short stubble: the player sees where they have been.
        if t.scale.y > 0.5 && run.tufts.get(view.0).is_some_and(|t| t.cut) {
            t.scale = Vec3::new(0.8, 0.22, 0.8);
        }
    }
}

pub fn sync_foes(
    mut commands: Commands,
    game: Res<Game>,
    assets: Res<AssetServer>,
    time: Res<Time>,
    mut views: Query<(Entity, &mut FoeView, &mut Transform)>,
) {
    let Some(run) = &game.0.harvest else { return };
    let (t, dt) = (time.elapsed_secs(), time.delta_secs());
    let mut known = vec![];
    for (e, mut v, mut at) in &mut views {
        known.push(v.id);
        let Some(f) = run.foes.iter().find(|f| f.id == v.id) else {
            // Calmed: puff away.
            at.scale *= (1.0 - dt * 9.0).max(0.0);
            if at.scale.x < 0.08 {
                commands.entity(e).despawn();
            }
            continue;
        };
        if v.seen_hp > f.hp {
            v.squash = 1.0;
            v.seen_hp = f.hp;
        }
        v.squash = (v.squash - dt * 5.0).max(0.0);
        let wobble = if v.wobbles { 0.09 } else { 0.0 };
        let bounce = (t * 7.0 + v.id as f32 * 1.7).sin() * wobble + v.squash * 0.3;
        let goal = Vec3::new(1.0 + bounce, 1.0 - bounce, 1.0 + bounce) * v.size;
        at.scale = at.scale.lerp(goal, (dt * 12.0).min(1.0));
        let hover = v.lift + (t * 4.0 + v.id as f32).sin() * v.lift * 0.2;
        let goal = FIELD + Vec3::new(f.x, 0.03 + hover, f.z);
        at.translation = at.translation.lerp(goal, (dt * 14.0).min(1.0));
        at.rotation = Quat::from_rotation_y((run.x - f.x).atan2(run.z - f.z));
    }
    for f in run.foes.iter().filter(|f| !known.contains(&f.id)) {
        let look = cast::foe(run.area, f.id, f.elite);
        let mut e = commands.spawn((
            Transform::from_translation(FIELD + Vec3::new(f.x, 0.03, f.z))
                .with_scale(Vec3::splat(0.01)),
            Visibility::default(),
            RunPiece,
            FoeView {
                id: f.id,
                size: look.size,
                wobbles: look.walk.is_none(),
                lift: look.lift,
                seen_hp: f.hp,
                squash: 0.0,
            },
        ));
        if let Some(walk) = look.walk {
            let mut actor = Actor::new(&assets, look.model);
            actor.base = walk;
            e.insert(actor);
        } else {
            e.insert(WorldAssetRoot(
                assets.load(format!("{}#Scene0", look.model)),
            ));
        }
    }
}

pub fn sync_drops(
    mut commands: Commands,
    game: Res<Game>,
    art: Res<FieldArt>,
    assets: Res<AssetServer>,
    time: Res<Time>,
    mut views: Query<(Entity, &DropView, &mut Transform)>,
) {
    let Some(run) = &game.0.harvest else { return };
    let mut known = vec![];
    for (e, v, mut at) in &mut views {
        let Some(d) = run.drops.iter().find(|d| d.id == v.0) else {
            commands.entity(e).despawn();
            continue;
        };
        known.push(v.0);
        let hop = (time.elapsed_secs() * 5.0 + v.0 as f32).sin() * 0.08;
        at.translation = FIELD + Vec3::new(d.x, 0.45 + hop, d.z);
        at.rotate_y(time.delta_secs() * 2.0);
    }
    for d in run.drops.iter().filter(|d| !known.contains(&d.id)) {
        let ore = format!("models/ores/{}.glb", d.item);
        let (path, size) = match d.item.as_str() {
            "wood" => ("models/products/timber_bundle.glb", 0.9),
            "ore" => ("models/props/mana_crystal_node.glb", 0.42),
            "stone" => ("models/props/prop_rock_cluster.glb", 0.28),
            "sand" | "charcoal" => ("", 1.2),
            i if i.starts_with("ore_") => (ore.as_str(), 0.55),
            _ => ("models/products/herb_bundle.glb", 0.95),
        };
        let mut e = commands.spawn((
            Transform::from_translation(FIELD + Vec3::new(d.x, 0.45, d.z))
                .with_scale(Vec3::splat(size)),
            Visibility::default(),
            RunPiece,
            DropView(d.id),
        ));
        let lump = match d.item.as_str() {
            "meat" => Some(&art.meat.1),
            "sand" => Some(&art.sand),
            "charcoal" => Some(&art.charcoal),
            _ => None,
        };
        if let Some(color) = lump {
            e.insert((Mesh3d(art.meat.0.clone()), MeshMaterial3d(color.clone())));
        } else {
            e.insert(WorldAssetRoot(assets.load(format!("{path}#Scene0"))));
        }
    }
}

/// Shows every strike since the last frame and moves the hero.
pub fn show_strikes(
    mut commands: Commands,
    mut game: ResMut<Game>,
    art: Res<FieldArt>,
    bolts: Res<BoltArt>,
    time: Res<Time>,
    hero: Single<(&mut Transform, &mut Actor), With<PlayerMarker>>,
    mut swings: Local<u32>,
) {
    let Some(run) = &mut game.0.harvest else {
        return;
    };
    let (mut t, mut actor) = hero.into_inner();
    t.translation = FIELD + Vec3::new(run.x, 0.0, run.z);
    let turn = Quat::from_rotation_y(run.face.0.atan2(run.face.1));
    t.rotation = t.rotation.slerp(turn, (time.delta_secs() * 14.0).min(1.0));
    actor.base = if run.walking { Clip::Walk } else { Clip::Idle };
    if run.swings != *swings && !run.walking && !actor.busy() {
        actor.play_once(Clip::Slice);
    }
    *swings = run.swings;
    let flat = Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2);
    for s in std::mem::take(&mut run.strikes) {
        let at = FIELD + Vec3::new(s.x, 0.12, s.z);
        let mut flash = |mesh: &Handle<Mesh>, mat, at: Vec3, turn: Quat, size, life| {
            commands.spawn((
                Mesh3d(mesh.clone()),
                MeshMaterial3d(mat),
                Transform::from_translation(at)
                    .with_rotation(turn)
                    .with_scale(Vec3::splat(size * 0.3)),
                bevy::light::NotShadowCaster,
                RunPiece,
                Flash {
                    age: 0.0,
                    life,
                    size,
                    fly: Vec3::ZERO,
                },
            ));
        };
        let Some(element) = s.element else {
            let turn = Quat::from_rotation_y((-run.face.0).atan2(-run.face.1)) * flat;
            let hero = FIELD + Vec3::new(run.x, 0.55, run.z);
            flash(
                &art.arc,
                match run.boost {
                    Some((e, _)) => art.glow[e as usize].clone(),
                    None => art.slash.clone(),
                },
                hero,
                turn,
                2.6 * run.reach,
                0.16,
            );
            continue;
        };
        let glow = &art.glow[element as usize];
        flash(&art.disc, glow.clone(), at, flat, s.radius, 0.3);
        let above = at + Vec3::Y * 0.05;
        flash(&art.ring, glow.clone(), above, flat, s.radius * 1.08, 0.42);
        for i in 0..4 {
            let a = i as f32 * std::f32::consts::FRAC_PI_2 + s.x;
            let out = Vec3::new(a.cos() * s.radius * 1.6, 4.2, a.sin() * s.radius * 1.6);
            commands.spawn((
                WorldAssetRoot(bolts.0[element as usize].clone()),
                Transform::from_translation(at)
                    .with_rotation(Quat::from_rotation_y(out.x.atan2(out.z)))
                    .with_scale(Vec3::splat(0.9)),
                Visibility::default(),
                RunPiece,
                Flash {
                    age: 0.0,
                    life: 0.45,
                    size: 0.9,
                    fly: out,
                },
            ));
        }
    }
}

pub fn fade_flashes(
    mut commands: Commands,
    time: Res<Time>,
    mut flashes: Query<(Entity, &mut Flash, &mut Transform)>,
) {
    let dt = time.delta_secs();
    for (e, mut f, mut t) in &mut flashes {
        f.age += dt;
        if f.age >= f.life {
            commands.entity(e).despawn();
            continue;
        }
        let k = f.age / f.life;
        if f.fly == Vec3::ZERO {
            t.scale = Vec3::splat(f.size * (1.0 - 0.7 * (1.0 - k).powi(3)));
        } else {
            let pull = 11.0 * dt;
            t.translation += f.fly * dt;
            f.fly.y -= pull;
            t.scale = Vec3::splat(f.size * (1.0 - k));
        }
    }
}
