//! Interface shell: decides which screen is showing and rebuilds it only when
//! something it displays has changed. Screens live in `hud` and `modals`.
use crate::{
    board::{BoardPlay, Geometry},
    hud,
    input::Pointer,
    modals,
    scene::in_village,
    theme::*,
    Game, UiLocale,
};
use bevy::{prelude::*, ui::UiGlobalTransform};
use game_core::{level::exp_for_next, state::GameState};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Modal {
    #[default]
    None,
    Guild,
    Shop,
    Skills,
    Dungeon,
    Menu,
}

#[derive(Resource, Default)]
pub struct UiState {
    pub modal: Modal,
    pub tab: usize,
    pub tree: usize,
    toast: Option<(String, f32)>,
    toast_shown: Option<String>,
    scroll: f32,
    signature: String,
}
impl UiState {
    pub fn open(&mut self, m: Modal) {
        self.modal = m;
        self.scroll = 0.0;
    }
    pub fn show_tab(&mut self, i: usize) {
        self.tab = i;
        self.scroll = 0.0;
    }
    pub fn show_tree(&mut self, i: usize) {
        self.tree = i;
        self.scroll = 0.0;
    }
    pub fn toast(&mut self, message: String) {
        self.toast = Some((message, 2.6));
    }
    /// Something is open that should stop the player from walking around.
    pub fn covers_world(&self, g: &GameState) -> bool {
        self.modal != Modal::None
            || g.dialogue.is_some()
            || g.last_outcome.is_some()
            || !g.progression.pending_choices.is_empty()
    }
    /// Screen area where the 3D lane should appear.
    pub fn field(&self, w: f32, h: f32) -> Rect {
        Geometry::new(w, h).field
    }
}

#[derive(Component)]
pub struct Root;
#[derive(Component)]
pub struct Toast;
#[derive(Component)]
pub struct Scroller;

/// Bars that change every frame without rebuilding the screen.
#[derive(Component, Clone, Copy)]
pub enum Meter {
    Exp,
    BaseHp,
    Shield,
    Channel(usize),
}
#[derive(Component, Clone, Copy)]
pub enum LiveText {
    BaseHp,
    Enemies,
    Stored,
}

/// Everything a screen builder needs.
pub struct View<'a> {
    pub g: &'a GameState,
    pub ui: &'a UiState,
    pub loc: &'a UiLocale,
    pub art: &'a Art,
    pub w: f32,
    pub h: f32,
}
impl View<'_> {
    pub fn t(&self, key: &str) -> String {
        self.loc.0.t(key).to_string()
    }
    pub fn skill(&self, id: &str) -> String {
        self.t(&format!("skill.{id}"))
    }
}

pub fn setup_ui(mut commands: Commands) {
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            ..default()
        },
        GlobalZIndex(5),
        Root,
    ));
}

/// Text of everything on screen that is not updated by `live`.
fn signature(g: &GameState, ui: &UiState, w: &Window) -> String {
    let skills: Vec<_> = g.skills.iter().map(|s| (&s.id, s.level)).collect();
    let quests: Vec<_> = g.quests.iter().map(|q| q.state).collect();
    let orders: Vec<_> = g.shop.orders.iter().map(|o| o.done).collect();
    let dungeon = g.dungeon.as_ref().map(|d| {
        let rooms: Vec<_> = d.rooms.iter().map(|r| (r.cleared, r.opened)).collect();
        (d.floor, d.current, d.boss_cleared, rooms)
    });
    let battle = g.battle.as_ref().map(|b| (b.magazine(), b.martial_exp > 0));
    format!(
        "{}x{} {:?} {:?} {} {} {:?} {:?} {:?}",
        w.width() as u32,
        w.height() as u32,
        (
            ui.modal,
            ui.tab,
            ui.tree,
            g.last_outcome,
            g.level(),
            g.rested
        ),
        g.inventory,
        g.dialogue.as_ref().map_or(0, |d| d.index + d.id.len() * 10),
        g.martial_exp,
        (skills, &g.unlocked_nodes, &g.chosen_weapon_art, &g.flags),
        (
            quests,
            orders,
            g.shop.queue.len(),
            g.progression.pending_choices.len()
        ),
        (dungeon, battle, g.max_floor),
    )
}

pub fn build_ui(
    mut commands: Commands,
    game: Res<Game>,
    locale: Res<UiLocale>,
    art: Res<Art>,
    windows: Query<&Window>,
    mut ui: ResMut<UiState>,
    root: Single<Entity, With<Root>>,
) {
    let Ok(window) = windows.single() else { return };
    let g = &game.0;
    let signature = signature(g, &ui, window);
    if signature == ui.signature {
        return;
    }
    ui.signature = signature;
    let v = View {
        g,
        ui: &ui,
        loc: &locale,
        art: &art,
        w: window.width(),
        h: window.height(),
    };
    commands
        .entity(*root)
        .despawn_related::<Children>()
        .with_children(|root| {
            if g.battle.is_some() {
                hud::battle(root, &v);
                return;
            }
            if g.dungeon.is_some() {
                hud::dungeon(root, &v);
            } else {
                hud::village(root, &v);
            }
            if g.last_outcome.is_some() {
                modals::outcome(root, &v);
            } else if !g.progression.pending_choices.is_empty() {
                modals::level_choice(root, &v);
            } else if g.dialogue.is_some() {
                hud::dialogue(root, &v);
            } else {
                modals::open(root, &v);
            }
        });
}

/// Name tags live outside the rebuilt root because they track the camera.
pub fn spawn_labels(mut commands: Commands, game: Res<Game>, locale: Res<UiLocale>) {
    let v = &game.0.village;
    let places = v
        .places
        .iter()
        .map(|p| (&p.name_key, Vec3::new(p.x, 3.9, p.z), ROOF_BLUE));
    let npcs = v
        .npcs
        .iter()
        .map(|n| (&n.name_key, Vec3::new(n.x, 2.1, n.z), LEAF));
    for (key, at, color) in places.chain(npcs) {
        commands
            .spawn((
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
                crate::scene::WorldLabel(at),
            ))
            .with_child(text_bundle(locale.0.t(key), 13.0, Color::WHITE));
    }
}

pub fn live(
    game: Res<Game>,
    mut meters: Query<(&Meter, &mut Node)>,
    mut texts: Query<(&LiveText, &mut Text)>,
) {
    let g = &game.0;
    let b = g.battle.as_ref();
    for (m, mut node) in &mut meters {
        let share = match (m, b) {
            (Meter::Exp, _) => g.progression.exp as f32 / exp_for_next(g.level()) as f32,
            (Meter::BaseHp, Some(b)) => b.base_hp / b.base_max_hp,
            (Meter::Shield, Some(b)) => b.shield / b.base_max_hp,
            (Meter::Channel(i), Some(b)) => {
                b.channels[*i].energy as f32 / b.channels[*i].threshold as f32
            }
            _ => continue,
        };
        let width = percent((share * 100.0).clamp(0.0, 100.0).round());
        if node.width != width {
            node.width = width;
        }
    }
    let Some(b) = b else { return };
    for (which, mut text) in &mut texts {
        let next = match which {
            LiveText::BaseHp if b.shield >= 1.0 => format!("{:.0} +{:.0}", b.base_hp, b.shield),
            LiveText::BaseHp => format!("{:.0}", b.base_hp.max(1.0)),
            LiveText::Enemies => {
                format!("×{}", b.enemies.iter().filter(|e| e.hp > 0.0).count())
            }
            LiveText::Stored => format!("{}", b.stored_charges()),
        };
        if text.0 != next {
            text.0 = next;
        }
    }
}

pub fn show_toast(
    mut commands: Commands,
    time: Res<Time>,
    mut ui: ResMut<UiState>,
    old: Query<Entity, With<Toast>>,
) {
    if let Some((_, left)) = &mut ui.toast {
        *left -= time.delta_secs();
        if *left <= 0.0 {
            ui.toast = None;
        }
    }
    let now = ui.toast.as_ref().map(|t| t.0.clone());
    if now == ui.toast_shown {
        return;
    }
    for e in &old {
        commands.entity(e).despawn();
    }
    ui.toast_shown = now.clone();
    let Some(message) = now else { return };
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: percent(24),
                width: percent(100),
                justify_content: JustifyContent::Center,
                ..default()
            },
            GlobalZIndex(30),
            Toast,
        ))
        .with_children(|r| {
            r.spawn((
                Node {
                    max_width: percent(86),
                    padding: UiRect::axes(px(18), px(10)),
                    border_radius: BorderRadius::all(px(20)),
                    ..default()
                },
                BackgroundColor(TIMBER_DARK.with_alpha(0.94)),
            ))
            .with_children(|b| text(b, message, 17.0, PLASTER));
        });
}

/// Drag (or mouse wheel) scrolls the open panel.
pub fn scroll(
    pointer: Res<Pointer>,
    mut wheel: MessageReader<bevy::input::mouse::MouseWheel>,
    mut ui: ResMut<UiState>,
    windows: Query<&Window>,
    mut last: Local<f32>,
    mut lists: Query<(&mut ScrollPosition, &ComputedNode, &UiGlobalTransform), With<Scroller>>,
) {
    let mut by: f32 = wheel.read().map(|w| -w.y.signum() * 60.0).sum();
    if pointer.down && !pointer.just_down {
        by += *last - pointer.pos.y;
    }
    *last = pointer.pos.y;
    let scale = windows.single().map(|w| w.scale_factor()).unwrap_or(1.0);
    for (mut at, node, transform) in &mut lists {
        if by != 0.0 && node.contains_point(*transform, pointer.pos * scale) {
            let max = ((node.content_size.y - node.size.y) / scale).max(0.0);
            ui.scroll = (ui.scroll + by).clamp(0.0, max);
        }
        if at.0.y != ui.scroll {
            at.0.y = ui.scroll;
        }
    }
}

/// Battle time: slowed while an orb is held, so thinking is free.
pub fn tick_game(time: Res<Time>, play: Res<BoardPlay>, mut game: ResMut<Game>, ui: Res<UiState>) {
    // Cap only tab-switch jumps.
    let dt = time.delta_secs().min(0.25);
    let g = &mut game.0;
    if !(in_village(g) && ui.covers_world(g)) {
        g.tick_village(dt);
    }
    let scale = if play.holding() {
        game_core::battle::DRAG_TIME_SCALE
    } else {
        1.0
    };
    g.tick_battle(dt * scale);
}
