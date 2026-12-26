//! What happens on the battle lane: enemies, companions, spells, numbers.
use crate::{
    actors::{Actor, Clip},
    scene::{stage, PlayerMarker, Stage, LANE_X},
    theme::{text_bundle, BERRY, HONEY, PLASTER, TIMBER_DARK},
    Game, UiLocale,
};
use bevy::prelude::*;
use game_core::{orb::OrbColor, skill_catalog::skill_def, weapon::WeaponKind};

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
pub struct Companion(f32);
/// Interface piece that lives for a moment (damage number, combo).
#[derive(Component)]
pub struct Floating {
    at: Vec2,
    age: f32,
    life: f32,
}
#[derive(Component)]
pub struct Bolt {
    from: Vec3,
    to: Vec3,
    age: f32,
}
#[derive(Resource)]
pub struct BoltArt {
    pub mesh: Handle<Mesh>,
    pub mats: [Handle<StandardMaterial>; OrbColor::COUNT],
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

pub fn setup(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
) {
    commands.insert_resource(BoltArt {
        mesh: meshes.add(Sphere::new(0.32).mesh().ico(1).unwrap()),
        mats: OrbColor::ALL.map(|c| {
            mats.add(StandardMaterial {
                base_color: element_color(c),
                emissive: element_color(c).to_linear() * 2.0,
                ..default()
            })
        }),
    });
    for (file, weapon, x, z) in [
        // Baru's model already holds a blade.
        (
            "models/characters/female_lika_slim.glb",
            Some("models/weapons/bow_hunter.glb"),
            -1.5,
            -1.5,
        ),
        (
            "models/characters_art/char_28_baru_and_dragon.glb",
            None,
            -1.3,
            1.5,
        ),
    ] {
        let mut actor = Actor::new(&assets, file);
        actor.weapon = weapon;
        commands.spawn((
            actor,
            Transform::from_xyz(LANE_X + x, 0.0, z)
                .with_scale(Vec3::splat(0.8))
                .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2)),
            Visibility::default(),
            Companion(z.abs()),
        ));
    }
}

fn weapon_model(kind: WeaponKind) -> Option<&'static str> {
    Some(match kind {
        WeaponKind::Sword => "models/weapons/sword_black_crystal.glb",
        WeaponKind::Bow => "models/weapons/bow_hunter.glb",
        WeaponKind::Staff => "models/weapons/staff_nature_heal.glb",
        WeaponKind::Spear => "models/weapons/spear_guard.glb",
        WeaponKind::Axe => "models/weapons/axe_woodcutter.glb",
        WeaponKind::Hammer => "models/weapons/warhammer_forge.glb",
        WeaponKind::Shield => "models/weapons/shield_oak_crest.glb",
        _ => return None,
    })
}

pub fn stage_hero(
    game: Res<Game>,
    time: Res<Time>,
    hero: Single<(&mut Transform, &mut Actor), With<PlayerMarker>>,
    mut companions: Query<(&Companion, &mut Actor), Without<PlayerMarker>>,
    mut casts: Local<usize>,
) {
    let (mut t, mut actor) = hero.into_inner();
    let weapon = weapon_model(game.0.loadout().weapon);
    if actor.weapon != weapon {
        actor.weapon = weapon;
    }
    if stage(&game.0) != Stage::Lane {
        return;
    }
    t.translation = Vec3::new(LANE_X, 0.0, 0.0);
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
    }
    for (c, mut friend) in &mut companions {
        // Companions cheer now and then; they do not deal damage yet.
        let beat = (time.elapsed_secs() + c.0 * 3.0) % 9.0;
        if beat < time.delta_secs() && !friend.busy() {
            friend.play_once(Clip::Cheer);
        }
    }
}

struct Look {
    model: &'static str,
    size: f32,
    /// Health bar height at scale 1.
    tall: f32,
    /// Walk cycle; None for slimes, which wobble.
    walk: Option<Clip>,
}

/// Slimes and mushrooms attack the village, led by the mushroom king; the
/// dungeon mixes slimes with skeletons, with more kinds further down.
fn enemy_look(floor: u32, boss: bool, index: usize) -> Look {
    let slime = |model, size| Look {
        model,
        size,
        tall: 1.12,
        walk: None,
    };
    let black = |size| slime("models/monsters/slime_black_crystal.glb", size);
    let skeleton = |model, size| Look {
        model,
        size,
        tall: 2.35,
        walk: Some(Clip::March),
    };
    let mushroom = |model, size, tall| Look {
        model,
        size,
        tall,
        walk: Some(Clip::Waddle),
    };
    let minion = || skeleton("models/monsters/skeleton_minion.glb", 0.75);
    match (floor, boss, index) {
        (0, _, 4) => mushroom("models/monsters/mushroom_king.glb", 0.72, 3.8),
        (0, _, i) if i % 2 == 1 => mushroom("models/monsters/mushroom.glb", 0.42, 3.5),
        (0, ..) => black(1.25),
        (_, true, 0) => skeleton("models/characters_art/char_23_skeleton_knight.glb", 1.1),
        (_, true, _) => black(1.4),
        (1, _, i) if i % 2 == 0 => slime("models/monsters/slime_water.glb", 1.25),
        (1, ..) => minion(),
        (_, _, i) => match i % 3 {
            0 => minion(),
            1 => skeleton("models/monsters/skeleton_rogue.glb", 0.75),
            _ => skeleton("models/monsters/skeleton_mage.glb", 0.75),
        },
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
    camera: Single<(&Camera, &GlobalTransform), With<Camera3d>>,
    mut shown: Local<Option<(usize, bool)>>,
) {
    let now = game.0.battle.as_ref().map(|b| (b.enemies.len(), b.boss));
    if *shown != now {
        *shown = now;
        for e in models.iter().map(|m| m.0).chain(bars.iter()) {
            commands.entity(e).despawn();
        }
        let Some(b) = &game.0.battle else { return };
        for (index, e) in b.enemies.iter().enumerate() {
            let floor = game.0.dungeon.as_ref().map_or(0, |d| d.floor);
            let look = enemy_look(floor, b.boss, index);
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
            if let Some(walk) = look.walk {
                let mut actor = Actor::new(&assets, look.model);
                actor.base = walk;
                foe.insert(actor);
            } else {
                foe.insert(WorldAssetRoot(
                    assets.load(format!("{}#Scene0", look.model)),
                ));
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
    for (_, mut m, mut at) in &mut models {
        let Some(e) = b.enemies.get(m.index) else {
            continue;
        };
        let lost = m.seen_hp - e.hp.max(0.0);
        // Skill hits pop a number; the steady basic attack would only flicker.
        if lost >= 3.0 || (e.hp <= 0.0 && m.seen_hp > 0.0) {
            m.squash = 1.0;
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
        at.rotation = Quat::from_rotation_y(-std::f32::consts::FRAC_PI_2 + 0.45);
    }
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

/// A coloured bolt flies out for every skill cast; long combos get a shout.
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
            Mesh3d(art.mesh.clone()),
            MeshMaterial3d(art.mats[c as usize].clone()),
            Transform::from_xyz(LANE_X, 1.2, 0.0),
            Bolt {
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
        let k = b.age / 0.28;
        if k >= 1.0 {
            commands.entity(e).despawn();
            continue;
        }
        let k = k.max(0.0);
        t.translation = b.from.lerp(b.to, k) + Vec3::Y * (k * (1.0 - k) * 2.4);
        t.scale = Vec3::splat(if b.age < 0.0 { 0.0 } else { 0.7 + 0.6 * k });
    }
}
