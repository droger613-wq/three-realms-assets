//! What happens on the battle lane: enemies, companions, spells, numbers.
use crate::{
    actors::{Actor, Clip},
    cast,
    film::{Blow, LaneBlows},
    scene::{stage, PlayerMarker, Stage, LANE_X},
    theme::{text_bundle, BERRY, HONEY, PLASTER, TIMBER_DARK},
    Game, UiLocale,
};
use bevy::prelude::*;
use game_core::{
    orb::OrbColor,
    skill_catalog::skill_def,
    story::{Fight, Side},
    weapon::WeaponKind,
};

#[derive(Component)]
pub struct EnemyMarker {
    index: usize,
    size: f32,
    /// Where the health bar floats.
    height: f32,
    walks: bool,
    seen_hp: f32,
    squash: f32,
}
/// Health bar of an enemy; its only child is the fill.
#[derive(Component)]
pub struct EnemyBar(usize);
#[derive(Component)]
pub struct Companion {
    beat: f32,
    who: &'static str,
}
/// Interface piece that lives for a moment (damage number, combo).
#[derive(Component)]
pub struct Floating {
    at: Vec2,
    age: f32,
    life: f32,
}
#[derive(Component)]
pub struct Bolt {
    element: OrbColor,
    from: Vec3,
    to: Vec3,
    age: f32,
}
/// Loaded at the start, so the first cast already shows its model.
#[derive(Resource)]
pub struct BoltArt(pub [Handle<WorldAsset>; OrbColor::COUNT]);

/// What flies out for a skill of this element; the models point along +z.
fn bolt_model(c: OrbColor) -> &'static str {
    match c {
        OrbColor::Fire => "models/projectiles/proj_fire_ball.glb",
        OrbColor::Wood => "models/projectiles/proj_wood_leaf.glb",
        OrbColor::Water => "models/projectiles/proj_water_bolt.glb",
        OrbColor::Earth => "models/projectiles/proj_earth_spike.glb",
        OrbColor::Light => "models/projectiles/proj_light_ray.glb",
        OrbColor::Dark => "models/projectiles/proj_dark_orb.glb",
        OrbColor::Wind => "models/projectiles/proj_wind_blade.glb",
    }
}

pub fn element_color(c: OrbColor) -> Color {
    match c {
        OrbColor::Fire => Color::srgb(0.95, 0.42, 0.22),
        OrbColor::Wood => Color::srgb(0.40, 0.76, 0.36),
        OrbColor::Water => Color::srgb(0.30, 0.62, 0.95),
        OrbColor::Earth => Color::srgb(0.85, 0.60, 0.28),
        OrbColor::Light => Color::srgb(1.00, 0.84, 0.38),
        OrbColor::Dark => Color::srgb(0.62, 0.40, 0.88),
        OrbColor::Wind => Color::srgb(0.22, 0.80, 0.70),
    }
}

/// What robbers put on their heads.
#[derive(Resource)]
pub struct Horn(Handle<Mesh>, Handle<StandardMaterial>);

pub fn setup(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
) {
    let bolts = OrbColor::ALL.map(|c| assets.load(format!("{}#Scene0", bolt_model(c))));
    commands.insert_resource(BoltArt(bolts));
    let black = mats.add(StandardMaterial {
        base_color: Color::srgb(0.16, 0.13, 0.18),
        perceptual_roughness: 0.8,
        ..default()
    });
    let horn = meshes.add(Cone::new(0.17, 0.85).mesh().resolution(7));
    commands.insert_resource(Horn(horn, black));
    for (who, file, weapon, x, z) in [
        // Baru's model already holds a blade.
        (
            "lika",
            cast::LIKA,
            Some("models/weapons/bow_hunter.glb"),
            -1.5,
            -1.5,
        ),
        ("baru", cast::BARU, None, -1.3, 1.5),
        ("buddy", cast::BUDDY, None, -1.3, 1.5),
    ] {
        let mut actor = Actor::new(&assets, file);
        actor.weapon = weapon.map(String::from);
        commands.spawn((
            actor,
            Transform::from_xyz(LANE_X + x, 0.0, z)
                .with_scale(Vec3::splat(0.8))
                .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2)),
            Visibility::default(),
            Companion { beat: z, who },
        ));
    }
}

/// Friends of the second chapter, who are only there for one fight.
const FRIENDS: [(&str, f32, f32); 12] = [
    ("grum", -1.4, -1.6),
    ("haru", -1.5, -1.6),
    ("captain", -1.4, -1.6),
    ("sephia", -2.2, -1.5),
    ("ryan", -1.3, -1.5),
    ("envoy", -1.6, -1.7),
    ("sisi", -1.5, -1.5),
    ("hiel", -2.4, -1.3),
    ("alicia", -2.3, -1.6),
    ("fio", -2.2, -1.5),
    ("tiger", -1.4, -1.6),
    ("owl", -2.3, -1.6),
];
pub fn bring_friends(
    mut commands: Commands,
    game: Res<Game>,
    assets: Res<AssetServer>,
    there: Query<(Entity, &Companion)>,
) {
    let g = &game.0;
    for (who, x, z) in FRIENDS {
        let old = there.iter().find(|c| c.1.who == who).map(|c| c.0);
        match (g.battle.is_some() && g.story.beside(who), old) {
            (true, None) => {
                let look = cast::person(who);
                let mut friend = commands.spawn((
                    Actor::new(&assets, look.model),
                    Transform::from_xyz(LANE_X + x, look.lift, z)
                        .with_scale(Vec3::splat(look.size))
                        .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2)),
                    Visibility::default(),
                    Companion { beat: z, who },
                ));
                if who == "haru" {
                    crate::vault::hold_umbrella(&mut friend, &assets, Some(crate::vault::MENDED));
                }
            }
            (false, Some(e)) => commands.entity(e).despawn(),
            _ => {}
        }
    }
}

pub fn stage_hero(
    game: Res<Game>,
    time: Res<Time>,
    hero: Single<(&mut Transform, &mut Actor), With<PlayerMarker>>,
    mut companions: Query<(&Companion, &mut Actor, &mut Visibility), Without<PlayerMarker>>,
    mut casts: Local<usize>,
    mut leap: Local<f32>,
    mut blows: ResMut<LaneBlows>,
) {
    let (mut t, mut actor) = hero.into_inner();
    let weapon = Some(cast::weapon(game.0.armory.in_hand));
    if actor.weapon != weapon {
        actor.weapon = weapon;
    }
    if stage(&game.0) != Stage::Lane {
        return;
    }
    // Without hands the whole body strikes.
    let form = game.0.story.form();
    let leaps = form.is_some_and(|f| !f.has_hands());
    if !actor.busy() {
        *leap = 0.0;
    } else if leaps && *leap < 1.0 {
        *leap = (*leap + time.delta_secs() * 3.0).min(1.0);
    }
    let ahead = (*leap * std::f32::consts::PI).sin() * 0.9;
    t.translation = Vec3::new(LANE_X + ahead, ahead * 0.35, 0.0);
    t.rotation = Quat::from_rotation_y(std::f32::consts::FRAC_PI_2);
    actor.base = Clip::Idle;
    let Some(b) = &game.0.battle else { return };
    if b.cast_count > *casts {
        actor.play_once(Clip::Cast);
    }
    *casts = b.cast_count;
    let range = b.weapon.stats().1;
    let front = b
        .enemies
        .iter()
        .filter(|e| e.hp > 0.0)
        .map(|e| e.x)
        .fold(f32::MAX, f32::min);
    if front <= range && !actor.busy() {
        actor.play_once(match b.weapon {
            WeaponKind::Bow => Clip::Shoot,
            _ => Clip::Slice,
        });
        if b.weapon != WeaponKind::Bow {
            blows.0.push(Blow::Swing(Vec3::new(LANE_X + 0.4, 0.8, 0.0)));
        }
    }
    for (c, mut friend, mut visible) in &mut companions {
        visible.set_if_neq(if game.0.story.beside(c.who) {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        // Companions join in now and then; they do not deal damage yet.
        let every = if c.who == "baru" { 9.0 } else { 3.2 };
        let beat = (time.elapsed_secs() + c.beat * 3.0).rem_euclid(every);
        if beat < time.delta_secs() && !friend.busy() {
            friend.play_once(match c.who {
                "baru" => Clip::Cheer,
                "buddy" | "ryan" | "captain" | "tiger" | "grum" => Clip::Slice,
                _ => Clip::Shoot,
            });
        }
    }
}

/// Spawn models when a battle starts, remove them when it ends.
pub fn sync_enemies(
    mut commands: Commands,
    game: Res<Game>,
    assets: Res<AssetServer>,
    time: Res<Time>,
    mut models: Query<(Entity, &mut EnemyMarker, &mut Transform)>,
    bars: Query<Entity, With<EnemyBar>>,
    horn: Res<Horn>,
    camera: Single<(&Camera, &GlobalTransform), With<Camera3d>>,
    mut shown: Local<Option<(usize, bool, Option<Fight>)>>,
    locale: Res<UiLocale>,
    mut bare: Local<bool>,
    mut blanks: Local<usize>,
    mut leans: Local<u8>,
    mut blows: ResMut<LaneBlows>,
) {
    let now = game
        .0
        .battle
        .as_ref()
        .map(|b| (b.enemies.len(), b.boss, game.0.story.fight()));
    if *shown != now {
        *shown = now;
        for e in models.iter().map(|m| m.0).chain(bars.iter()) {
            commands.entity(e).despawn();
        }
        let Some(b) = &game.0.battle else { return };
        for (index, e) in b.enemies.iter().enumerate() {
            let floor = game.0.dungeon.as_ref().map_or(0, |d| d.floor);
            let fight = game.0.story.fight();
            let castle = game.0.story.side() == Side::Beast;
            let look = fight
                .and_then(|f| match f {
                    Fight::Tourney => Some(cast::contestant(castle, index)),
                    _ => cast::story_enemy(f, index),
                })
                .unwrap_or_else(|| cast::enemy(floor, b.boss, index, index + 1 == b.enemies.len()));
            let mut foe = commands.spawn((
                Visibility::default(),
                Transform::from_xyz(LANE_X + e.x, 0.0, 0.0).with_scale(Vec3::ZERO),
                EnemyMarker {
                    index,
                    size: look.size,
                    height: look.size * look.tall,
                    walks: look.walk.is_some(),
                    seen_hp: e.hp,
                    squash: 0.0,
                },
            ));
            if fight == Some(Fight::Shadow) {
                foe.insert(crate::vault::Shade);
            }
            if let Some(walk) = look.walk {
                let mut actor = Actor::new(&assets, look.model);
                actor.base = walk;
                foe.insert(actor);
            } else if !cast::handmade(fight) {
                foe.insert(WorldAssetRoot(
                    assets.load(format!("{}#Scene0", look.model)),
                ));
            }
            match fight {
                Some(Fight::Armor) => {
                    foe.insert(crate::capital::EMPTY_STEEL);
                }
                Some(Fight::Statues) => {
                    foe.insert(crate::capital::OLD_STONE);
                }
                Some(Fight::Forgotten) => {
                    foe.insert(crate::summit::FORGOTTEN);
                }
                Some(Fight::Chills) => {
                    foe.insert(crate::capital::COLD);
                }
                _ => {}
            }
            if fight == Some(Fight::Horns) {
                // Two carrots, painted black.
                foe.with_children(|f| {
                    for side in [-1.0, 1.0] {
                        f.spawn((
                            Mesh3d(horn.0.clone()),
                            MeshMaterial3d(horn.1.clone()),
                            Transform::from_xyz(side * 0.46, 2.32, 0.1)
                                .with_rotation(Quat::from_rotation_z(side * -0.5)),
                        ));
                    }
                });
            }
            commands
                .spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        width: px(46),
                        height: px(9),
                        padding: UiRect::all(px(2)),
                        border_radius: BorderRadius::all(px(5)),
                        ..default()
                    },
                    BackgroundColor(TIMBER_DARK),
                    UiTransform::from_translation(Val2::percent(-50.0, -50.0)),
                    Visibility::Hidden,
                    EnemyBar(index),
                ))
                .with_child((
                    Node {
                        width: percent(100),
                        height: percent(100),
                        border_radius: BorderRadius::all(px(3)),
                        ..default()
                    },
                    BackgroundColor(BERRY),
                ));
        }
        return;
    }
    let Some(b) = &game.0.battle else { return };
    let (cam, cam_at) = *camera;
    let t = time.elapsed_secs();
    let dt = time.delta_secs();
    let lean = b.tilt.map_or(0, |t| t.lean);
    // It tells what to do before it can hardly be hit any more.
    let advice = match (*leans, lean) {
        (0 | 1, 2..) => Some("ui.leaning"),
        (2.., 0) => Some("ui.level"),
        _ => None,
    };
    *leans = lean;
    for (_, mut m, mut at) in &mut models {
        let Some(e) = b.enemies.get(m.index) else {
            continue;
        };
        let lost = m.seen_hp - e.hp.max(0.0);
        // Skill hits pop a number; the steady basic attack would only flicker.
        if lost >= 3.0 || (e.hp <= 0.0 && m.seen_hp > 0.0) {
            m.squash = 1.0;
            blows.0.push(Blow::Hit(at.translation, m.height));
            let over = at.translation + Vec3::Y * (m.height + 0.1);
            if let Ok(p) = cam.world_to_viewport(cam_at, over) {
                if lost >= 3.0 {
                    floating(&mut commands, format!("{lost:.0}"), p, 26.0, PLASTER, 0.8);
                }
            }
            m.seen_hp = e.hp.max(0.0);
        } else if m.seen_hp > e.hp && (t * 2.0).fract() < dt * 2.0 {
            m.seen_hp = e.hp;
        }
        m.squash = (m.squash - dt * 4.0).max(0.0);
        if b.dozing() && e.hp > 0.0 && (t * 1.1).fract() < dt * 1.1 {
            let over = at.translation + Vec3::Y * m.height * 0.8;
            if let Ok(p) = cam.world_to_viewport(cam_at, over) {
                floating(&mut commands, "Zzz".into(), p, 28.0, PLASTER, 1.2);
            }
        }
        if b.bare() && !*bare {
            let over = at.translation + Vec3::Y * m.height * 0.7;
            if let Ok(p) = cam.world_to_viewport(cam_at, over) {
                floating(
                    &mut commands,
                    locale.0.t("ui.ice_cracked").into(),
                    p,
                    26.0,
                    PLASTER,
                    1.6,
                );
            }
        }
        if b.board.blanks() > *blanks {
            let over = at.translation + Vec3::Y * m.height * 0.7;
            if let Ok(mut p) = cam.world_to_viewport(cam_at, over) {
                // The words are wide, and it comes from the edge.
                let edge = cam.logical_viewport_size().map_or(f32::MAX, |s| s.x);
                p.x = p.x.min(edge - 125.0);
                let words = locale.0.t("ui.forgotten").into();
                floating(&mut commands, words, p, 24.0, PLASTER, 1.8);
            }
        }
        if let Some((words, size)) = advice.zip(cam.logical_viewport_size()) {
            // On the free ground before the road, clear of names and numbers.
            let field = crate::board::Geometry::new(size.x, size.y).field;
            let p = Vec2::new(field.center().x, field.max.y - 34.0);
            floating(&mut commands, locale.0.t(words).into(), p, 26.0, HONEY, 2.2);
        }
        // Slimes wobble along; skeletons have a walk of their own.
        let wobble = if m.walks { 0.0 } else { 0.07 };
        let bounce = (t * 5.0 + m.index as f32 * 1.7).sin() * wobble + m.squash * 0.3;
        let size = if e.hp > 0.0 { m.size } else { 0.0 };
        let goal = Vec3::new(1.0 + bounce, 1.0 - bounce, 1.0 + bounce) * size;
        at.scale = at.scale.lerp(goal, (dt * 9.0).min(1.0));
        // Smooth out knockback; the slight zigzag keeps slimes from overlapping.
        let lane = if m.index % 2 == 0 { -0.45 } else { 0.45 };
        let goal = Vec3::new(LANE_X + e.x + 0.6, 0.05, lane);
        at.translation = at.translation.lerp(goal, (dt * 12.0).min(1.0));
        let mut lean = 0.0;
        if b.charging() {
            // Head down, and dust behind.
            lean = 0.16 + (t * 22.0).sin() * 0.05;
        }
        at.rotation = Quat::from_rotation_y(-std::f32::consts::FRAC_PI_2 + 0.45)
            * Quat::from_rotation_x(lean);
    }
    *bare = b.bare();
    *blanks = b.board.blanks();
}

pub fn sync_enemy_bars(
    game: Res<Game>,
    camera: Single<(&Camera, &GlobalTransform), With<Camera3d>>,
    models: Query<(&EnemyMarker, &Transform)>,
    mut bars: Query<(&EnemyBar, &mut Node, &mut Visibility, &Children)>,
    mut fills: Query<&mut Node, Without<EnemyBar>>,
) {
    let Some(b) = &game.0.battle else { return };
    for (m, at) in &models {
        let Some(e) = b.enemies.get(m.index) else {
            continue;
        };
        let over = at.translation + Vec3::Y * m.height;
        let screen = camera.0.world_to_viewport(camera.1, over);
        for (bar, mut node, mut visible, kids) in &mut bars {
            if bar.0 != m.index {
                continue;
            }
            let Ok(p) = screen else { continue };
            *visible = if e.hp > 0.0 {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            };
            node.left = px(p.x);
            node.top = px(p.y);
            if let Some(mut fill) = kids.first().and_then(|k| fills.get_mut(*k).ok()) {
                fill.width = percent(e.hp.max(0.0) / e.max_hp.max(1.0) * 100.0);
            }
        }
    }
}

/// A fireball, leaf or wind blade flies out for every skill cast; long combos get a shout.
pub fn show_casts(
    mut commands: Commands,
    game: Res<Game>,
    art: Res<BoltArt>,
    locale: Res<UiLocale>,
    windows: Query<&Window>,
    mut seen: Local<(usize, u32)>,
) {
    let (Some(b), Ok(w)) = (&game.0.battle, windows.single()) else {
        *seen = (0, 0);
        return;
    };
    let geo = crate::board::Geometry::new(w.width(), w.height());
    let fresh = b.cast_count.saturating_sub(seen.0).min(b.last_casts.len());
    let skip = b.last_casts.len() - fresh;
    let front = b
        .enemies
        .iter()
        .filter(|e| e.hp > 0.0)
        .map(|e| e.x)
        .fold(12.0, f32::min);
    for (n, id) in b.last_casts.iter().enumerate().skip(skip) {
        let Some(c) = skill_def(id).and_then(|d| d.element) else {
            continue;
        };
        commands.spawn((
            WorldAssetRoot(art.0[c as usize].clone()),
            Transform::from_xyz(LANE_X, 1.2, 0.0)
                .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2))
                .with_scale(Vec3::ZERO),
            Visibility::default(),
            Bolt {
                element: c,
                from: Vec3::new(LANE_X + 0.4, 1.2, 0.0),
                to: Vec3::new(LANE_X + front + 0.6, 0.7, 0.0),
                age: -0.12 * (n - skip) as f32,
            },
        ));
        let at = Vec2::new(
            geo.field.center().x,
            geo.field.min.y + 34.0 + 26.0 * (n - skip) as f32,
        );
        let name = locale.0.t(&format!("skill.{id}")).to_string();
        floating(&mut commands, name, at, 21.0, element_color(c), 1.3);
    }
    seen.0 = b.cast_count;
    if b.last_combo > seen.1 && b.last_combo >= 2 {
        let at = Vec2::new(geo.origin.x + geo.cell * 3.0, geo.origin.y + geo.cell * 2.0);
        let label = format!("{} {}", b.last_combo, locale.0.t("ui.combo"));
        floating(&mut commands, label, at, 38.0, HONEY, 0.7);
    }
    seen.1 = b.last_combo;
}

fn floating(commands: &mut Commands, s: String, at: Vec2, size: f32, color: Color, life: f32) {
    commands.spawn((
        text_bundle(s, size, color),
        TextShadow {
            offset: Vec2::splat(2.0),
            color: TIMBER_DARK,
        },
        Node {
            position_type: PositionType::Absolute,
            left: px(at.x),
            top: px(at.y),
            ..default()
        },
        UiTransform::from_translation(Val2::percent(-50.0, -50.0)),
        GlobalZIndex(20),
        Floating { at, age: 0.0, life },
    ));
}

pub fn fade_effects(
    mut commands: Commands,
    time: Res<Time>,
    mut texts: Query<(Entity, &mut Floating, &mut Node, &mut TextColor)>,
    mut bolts: Query<(Entity, &mut Bolt, &mut Transform)>,
    mut blows: ResMut<LaneBlows>,
) {
    let dt = time.delta_secs();
    for (e, mut f, mut node, mut color) in &mut texts {
        f.age += dt;
        if f.age >= f.life {
            commands.entity(e).despawn();
            continue;
        }
        let k = f.age / f.life;
        node.top = px(f.at.y - 26.0 * k);
        color.0.set_alpha((2.0 * (1.0 - k)).min(1.0));
    }
    for (e, mut b, mut t) in &mut bolts {
        b.age += dt;
        let k = b.age / 0.36;
        if k >= 1.0 {
            commands.entity(e).despawn();
            blows.0.push(Blow::Skill(b.element, b.to.with_y(0.0)));
            continue;
        }
        let k = k.max(0.0);
        t.translation = b.from.lerp(b.to, k) + Vec3::Y * (k * (1.0 - k) * 2.4);
        t.scale = Vec3::splat(if b.age < 0.0 { 0.0 } else { 1.2 + 0.5 * k });
    }
}
