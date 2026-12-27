//! 3D side of the settlement: plots, buildings, residents and their tags.
use crate::{
    act::Press,
    actors::{Actor, Clip},
    cast,
    input::Pointer,
    scene::{stage, Kit, PlayerMarker, Stage, TreeParts},
    theme::{text_bundle, HONEY, INK, LEAF, PLASTER, STONE, TIMBER, TIMBER_DARK},
    ui::{Modal, UiState},
    Game, UiLocale,
};
use bevy::prelude::*;
use game_core::{
    state::GameState,
    story::Side,
    town::{Kind, PLOTS},
};

/// Centre of the settlement in the world.
pub const TOWN: Vec3 = Vec3::new(0.0, 0.0, -600.0);
const COLUMN: f32 = 6.2;
const ROW: f32 = 5.8;
/// Width of the three columns with a little air, for the camera.
pub const TOWN_WIDTH: f32 = 19.0;
pub const TOWN_DEPTH: f32 = 25.0;

fn plot_at(i: usize) -> Vec3 {
    let (column, row) = ((i % 3) as f32 - 1.0, (i / 3) as f32 - 1.5);
    TOWN + Vec3::new(column * COLUMN, 0.0, row * ROW)
}

#[derive(Component)]
pub struct PlotGround(usize);
#[derive(Component)]
pub struct PlotTag(usize);
#[derive(Component)]
pub struct PlotModel {
    plot: usize,
    model: &'static str,
}
#[derive(Component)]
pub struct Resident {
    index: usize,
    /// Crossings of the lanes between the plots: (0..2, 0..5).
    from: (i32, i32),
    to: (i32, i32),
    gone: f32,
    turns: u32,
}
/// Works at the building on this plot.
#[derive(Component)]
pub struct Worker {
    plot: usize,
    kind: Kind,
}
#[derive(Resource)]
pub struct TownArt {
    open: Handle<StandardMaterial>,
    closed: Handle<StandardMaterial>,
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
    let grass = kit.ground(Color::srgb(0.545, 0.722, 0.408), 0.95);
    let earth = kit.ground(Color::srgb(0.820, 0.706, 0.522), 0.6);
    let open = kit.ground(Color::srgb(0.70, 0.56, 0.38), 0.55);
    let closed = kit.ground(Color::srgb(0.49, 0.66, 0.37), 0.82);
    let ground = kit.meshes.add(Plane3d::default().mesh().size(220.0, 220.0));
    kit.commands.spawn((
        Mesh3d(ground),
        MeshMaterial3d(grass),
        Transform::from_translation(TOWN),
    ));
    let mut lane = |w: f32, d: f32, x: f32, z: f32| {
        let mesh = kit.meshes.add(Cuboid::new(w, 0.04, d));
        kit.commands.spawn((
            Mesh3d(mesh),
            MeshMaterial3d(earth.clone()),
            Transform::from_translation(TOWN + Vec3::new(x, 0.02, z)),
        ));
    };
    for x in [-0.5, 0.5] {
        lane(1.3, ROW * 5.0, x * COLUMN, ROW * 0.5);
    }
    for row in 0..5 {
        lane(COLUMN * 3.0, 1.2, 0.0, (row as f32 - 2.0) * ROW);
    }
    let plot = kit.meshes.add(Cuboid::new(4.4, 0.08, 3.9));
    for i in 0..PLOTS {
        kit.commands.spawn((
            Mesh3d(plot.clone()),
            MeshMaterial3d(closed.clone()),
            Transform::from_translation(plot_at(i) + Vec3::Y * 0.04),
            PlotGround(i),
        ));
        kit.commands
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    padding: UiRect::axes(px(8), px(2)),
                    border_radius: BorderRadius::all(px(10)),
                    ..default()
                },
                BackgroundColor(PLASTER),
                UiTransform::from_translation(Val2::percent(-50.0, -50.0)),
                Visibility::Hidden,
                GlobalZIndex(1),
                PlotTag(i),
            ))
            .with_child(text_bundle("", 13.0, INK));
    }
    for i in 0..70 {
        let a = i as f32 * 2.399;
        let r = 18.5 + i as f32 * 0.3;
        let at = Vec3::new(a.cos() * r, 0.0, a.sin() * r);
        // Keep the view from the front clear.
        if at.z < 13.0 {
            trees.spawn(&mut kit, TOWN + at, 1.1 + (i % 5) as f32 * 0.12, i);
        }
    }
    commands.insert_resource(TownArt { open, closed });
}

/// Tap a plot: pick up what is ready, otherwise open its panel.
pub fn tap_plot(
    pointer: Res<Pointer>,
    press: Res<Press>,
    camera: Single<(&Camera, &GlobalTransform), With<Camera3d>>,
    locale: Res<UiLocale>,
    mut game: ResMut<Game>,
    mut ui: ResMut<UiState>,
    mut last: Local<f32>,
) {
    let g = &mut game.0;
    let moved = pointer.pos.y - *last;
    *last = pointer.pos.y;
    let dragging = pointer.dragged && pointer.down && !press.on_ui;
    if dragging && moved != 0.0 && stage(g) == Stage::Town && !ui.covers_world(g) {
        ui.town_pan = (ui.town_pan - moved / 260.0).clamp(0.0, 1.0);
    }
    let tapped = pointer.just_up && !pointer.dragged && !press.on_ui;
    if !tapped || stage(g) != Stage::Town || ui.covers_world(g) {
        return;
    }
    let Ok(ray) = camera.0.viewport_to_world(camera.1, pointer.pos) else {
        return;
    };
    let (o, d) = (ray.origin, *ray.direction);
    // Buildings are tall: aim at their middle, not at their feet.
    let near = |i: usize| {
        let c = plot_at(i) + Vec3::Y * 0.9;
        (c - o).cross(d).length()
    };
    let Some(plot) = (0..PLOTS).min_by(|a, b| near(*a).total_cmp(&near(*b))) else {
        return;
    };
    if near(plot) > 2.9 {
        return;
    }
    if plot >= g.town.open_plots() && g.town.plots[plot].is_none() {
        ui.toast(locale.0.t("town.goal.orders").to_string());
    } else if let Some((item, n)) = g.town.collect(&mut g.inventory, plot) {
        ui.toast(format!("{} +{n}", locale.0.t(&format!("item.{item}"))));
    } else {
        ui.open(Modal::Plot(plot));
    }
}

pub fn sync_town(
    mut commands: Commands,
    game: Res<Game>,
    assets: Res<AssetServer>,
    art: Res<TownArt>,
    time: Res<Time>,
    mut grounds: Query<(&PlotGround, &mut MeshMaterial3d<StandardMaterial>)>,
    mut models: Query<(Entity, &PlotModel, &mut Transform), Without<PlayerMarker>>,
    hero: Single<(&mut Transform, &mut Actor), With<PlayerMarker>>,
) {
    let g = &game.0;
    if stage(g) != Stage::Town {
        return;
    }
    let (mut at, mut actor) = hero.into_inner();
    at.translation = TOWN + Vec3::new(-COLUMN / 2.0, 0.0, ROW * 2.0 + 0.4);
    at.rotation = Quat::from_rotation_y(0.5);
    actor.base = Clip::Idle;
    for (p, mut mat) in &mut grounds {
        let want = if p.0 < g.town.open_plots() {
            &art.open
        } else {
            &art.closed
        };
        if mat.0 != *want {
            mat.0 = want.clone();
        }
    }
    let mut standing = [false; PLOTS];
    for (e, m, mut t) in &mut models {
        let look = g.town.plots[m.plot]
            .as_ref()
            .map(|b| cast::building(b.kind, b.level));
        let Some((_, goal)) = look.filter(|l| l.0 == m.model) else {
            commands.entity(e).despawn();
            continue;
        };
        standing[m.plot] = true;
        // New buildings and upgrades grow into place.
        let next = t.scale.x + (goal - t.scale.x) * (time.delta_secs() * 7.0).min(1.0);
        if (next - t.scale.x).abs() > 0.0005 {
            t.scale = Vec3::splat(next);
        }
    }
    for (plot, b) in g.town.plots.iter().enumerate() {
        if let Some(b) = b.as_ref().filter(|_| !standing[plot]) {
            let (model, _) = cast::building(b.kind, b.level);
            commands.spawn((
                WorldAssetRoot(assets.load(format!("{model}#Scene0"))),
                Transform::from_translation(plot_at(plot) + Vec3::Y * 0.1)
                    .with_scale(Vec3::splat(0.05)),
                PlotModel { plot, model },
            ));
        }
    }
}

/// Every workplace has its craftsman beside it, busy while there is work.
pub fn staff(
    mut commands: Commands,
    game: Res<Game>,
    assets: Res<AssetServer>,
    time: Res<Time>,
    mut people: Query<(Entity, &Worker, &mut Actor)>,
) {
    let g = &game.0;
    if stage(g) != Stage::Town {
        return;
    }
    let (now, dt) = (time.elapsed_secs(), time.delta_secs());
    let mut there = [false; PLOTS];
    for (e, w, mut actor) in &mut people {
        let Some(b) = g.town.plots[w.plot].as_ref().filter(|b| b.kind == w.kind) else {
            commands.entity(e).despawn();
            continue;
        };
        there[w.plot] = true;
        // Not all at the same moment.
        let beat = (now + w.plot as f32 * 0.7) % 2.6;
        if b.working() && beat < dt && !actor.busy() {
            actor.play_once(Clip::Slice);
        }
    }
    for (plot, b) in g.town.plots.iter().enumerate() {
        let Some(b) = b.as_ref().filter(|_| !there[plot]) else {
            continue;
        };
        let Some(file) = cast::worker(b.kind, g.story.side() == Side::Beast) else {
            continue;
        };
        commands.spawn((
            Actor::new(&assets, file),
            Transform::from_translation(plot_at(plot) + Vec3::new(1.55, 0.1, 2.15))
                .with_scale(Vec3::splat(0.62))
                .with_rotation(Quat::from_rotation_y(-0.6)),
            Visibility::default(),
            Worker { plot, kind: b.kind },
        ));
    }
}

/// Residents without a job (up to six) stroll along the lanes.
pub fn stroll(
    mut commands: Commands,
    game: Res<Game>,
    assets: Res<AssetServer>,
    time: Res<Time>,
    mut people: Query<(Entity, &mut Resident, &mut Transform)>,
) {
    let g = &game.0;
    if stage(g) != Stage::Town {
        return;
    }
    let free = g.town.residents().saturating_sub(g.town.workers());
    let wanted = (free as usize).min(cast::RESIDENTS.len());
    let spot = |c: (i32, i32)| {
        TOWN + Vec3::new((c.0 as f32 - 0.5) * COLUMN, 0.04, (c.1 as f32 - 2.0) * ROW)
    };
    let mut count = 0;
    for (e, mut r, mut t) in &mut people {
        if r.index >= wanted {
            commands.entity(e).despawn();
            continue;
        }
        count += 1;
        let (a, b) = (spot(r.from), spot(r.to));
        r.gone += time.delta_secs() * 1.5 / a.distance(b).max(0.1);
        if r.gone >= 1.0 {
            r.gone = 0.0;
            r.turns += 1;
            let (from, at) = (r.from, r.to);
            let roll = (r.turns * 7 + r.index as u32 * 13 + r.turns * r.turns) as usize;
            let ways = [(1, 0), (0, 1), (-1, 0), (0, -1)].map(|d| (at.0 + d.0, at.1 + d.1));
            let inside = |c: &(i32, i32)| (0..2).contains(&c.0) && (0..5).contains(&c.1);
            let next = (0..4)
                .map(|i| ways[(i + roll) % 4])
                .find(|c| inside(c) && *c != from);
            (r.from, r.to) = (at, next.unwrap_or(from));
            continue;
        }
        let ahead = b - a;
        // Keep to one side so people pass each other.
        let side = Vec3::new(-ahead.z, 0.0, ahead.x).normalize_or_zero() * 0.3;
        t.translation = a.lerp(b, r.gone) + side;
        let turn = Quat::from_rotation_y(ahead.x.atan2(ahead.z));
        t.rotation = t.rotation.slerp(turn, (time.delta_secs() * 8.0).min(1.0));
    }
    if count < wanted {
        let index = count;
        let folk = match g.story.side() {
            Side::Human => cast::RESIDENTS,
            Side::Beast => cast::NEST_RESIDENTS,
            Side::God => cast::HILL_RESIDENTS,
        };
        // The small monsters have models of their own size.
        let size = match folk[index] {
            m if m.contains("_lp.") => 1.0,
            m if m.contains("mushroom") => 0.3,
            m if m.contains("slime") => 0.8,
            _ => 0.62,
        };
        let mut actor = Actor::new(&assets, folk[index]);
        actor.base = Clip::Walk;
        actor.pace = 0.55;
        let from = (index as i32 % 2, index as i32 % 5);
        commands.spawn((
            actor,
            Transform::from_translation(spot(from)).with_scale(Vec3::splat(size)),
            Visibility::default(),
            Resident {
                index,
                from,
                to: (1 - from.0, from.1),
                gone: 0.0,
                turns: index as u32,
            },
        ));
    }
}

fn tag(g: &GameState, loc: &UiLocale, plot: usize) -> Option<(String, Color, Color)> {
    let t = |k: &str| loc.0.t(k).to_string();
    let town = &g.town;
    let Some(b) = &town.plots[plot] else {
        if plot < town.open_plots() {
            return Some(("＋".into(), LEAF, Color::WHITE));
        }
        // Only the next locked plot explains itself.
        let level = town.level() + 1;
        let label = t("town.need_level").replace("{n}", &level.to_string());
        return (plot == town.open_plots()).then_some((label, STONE, Color::WHITE));
    };
    let Some(work) = b.kind.work() else {
        let label = format!("{} Lv{}", t("town.kind.house"), b.level);
        return Some((label, TIMBER, Color::WHITE));
    };
    let item = t(&format!("item.{}", work.output));
    Some(if b.stock > 0 {
        let full = if b.stock >= b.cap() {
            format!("　{}", t("town.full"))
        } else {
            String::new()
        };
        (format!("{item} ×{}{full}", b.stock), HONEY, INK)
    } else if b.working() {
        let done = b.progress / b.seconds() * 100.0;
        (format!("{item} {:.0}%", done.min(99.0)), PLASTER, INK)
    } else {
        (t("town.idle"), TIMBER_DARK, Color::WHITE)
    })
}

pub fn place_tags(
    game: Res<Game>,
    ui: Res<UiState>,
    locale: Res<UiLocale>,
    camera: Single<(&Camera, &GlobalTransform), With<Camera3d>>,
    mut tags: Query<(
        &PlotTag,
        &mut Node,
        &mut Visibility,
        &mut BackgroundColor,
        &Children,
    )>,
    mut texts: Query<(&mut Text, &mut TextColor)>,
) {
    let g = &game.0;
    let show = stage(g) == Stage::Town && !ui.covers_world(g);
    for (p, mut node, mut visible, mut back, kids) in &mut tags {
        let content = show.then(|| tag(g, &locale, p.0)).flatten();
        let screen = camera
            .0
            .world_to_viewport(camera.1, plot_at(p.0) + Vec3::new(0.0, 0.1, 1.9));
        let (Some((label, color, ink)), Ok(at)) = (content, screen) else {
            *visible = Visibility::Hidden;
            continue;
        };
        *visible = Visibility::Inherited;
        (node.left, node.top) = (px(at.x), px(at.y));
        back.0 = color;
        if let Some((mut text, mut c)) = kids.first().and_then(|k| texts.get_mut(*k).ok()) {
            if text.0 != label {
                text.0 = label;
            }
            if c.0 != ink {
                c.0 = ink;
            }
        }
    }
}
