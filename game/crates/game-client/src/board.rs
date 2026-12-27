//! Orb board: hold an orb and drag it around; it clears when let go or when the
//! time for the move is up. The battle slows to a crawl during the move.
use crate::{
    input::Pointer,
    theme::{Art, BERRY, HONEY, LEAF},
    Game,
};
use bevy::prelude::*;
use game_core::{
    battle::{Battle, DRAG_SECONDS},
    orb::{Board, OrbColor},
};

const CELLS: usize = Board::DEFAULT_WIDTH * Board::DEFAULT_HEIGHT;
const POP_TIME: f32 = 0.2;
const FALL_TIME: f32 = 0.24;

/// Where the battle screen puts things, in logical pixels.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Geometry {
    pub origin: Vec2,
    pub cell: f32,
    /// Free area showing the 3D lane.
    pub field: Rect,
}
impl Geometry {
    pub const COLS: f32 = Board::DEFAULT_WIDTH as f32;
    pub const ROWS: f32 = Board::DEFAULT_HEIGHT as f32;
    pub fn new(w: f32, h: f32) -> Self {
        if h >= w {
            let cell = ((w - 36.0) / Self::COLS)
                .min(h * 0.40 / Self::ROWS)
                .min(96.0);
            let origin = Vec2::new((w - cell * Self::COLS) / 2.0, h - 88.0 - cell * Self::ROWS);
            Self {
                origin,
                cell,
                field: Rect::new(0.0, 64.0, w, origin.y - 62.0),
            }
        } else {
            // Charge bars need 66 above the board, the mode buttons 66 below.
            let cell = ((h - 132.0) / Self::ROWS)
                .min(w * 0.42 / Self::COLS)
                .min(96.0);
            let origin = Vec2::new(
                w - 30.0 - cell * Self::COLS,
                66.0 + (h - 132.0 - cell * Self::ROWS) / 2.0,
            );
            Self {
                origin,
                cell,
                field: Rect::new(0.0, 60.0, origin.x - 16.0, h),
            }
        }
    }
    /// Cell under a point; clamped to the board so a finger may slide past the edge.
    fn cell_at(&self, at: Vec2) -> usize {
        let p = (at - self.origin) / self.cell;
        let x = p.x.clamp(0.0, Self::COLS - 1.0) as usize;
        let y = p.y.clamp(0.0, Self::ROWS - 1.0) as usize;
        y * Board::DEFAULT_WIDTH + x
    }
    fn contains(&self, at: Vec2) -> bool {
        let p = (at - self.origin) / self.cell;
        p.x >= 0.0 && p.y >= 0.0 && p.x < Self::COLS && p.y < Self::ROWS
    }
    fn center(&self, cell: usize) -> Vec2 {
        let (x, y) = (cell % Board::DEFAULT_WIDTH, cell / Board::DEFAULT_WIDTH);
        self.origin + (Vec2::new(x as f32, y as f32) + 0.5) * self.cell
    }
}

#[derive(Clone, Default, PartialEq)]
enum Phase {
    #[default]
    Ready,
    Held {
        cell: usize,
        /// Seconds since the first step; None while the orb only rests in the
        /// hand.
        moving: Option<f32>,
    },
    Popping(f32, Vec<usize>),
    Falling(f32),
}
#[derive(Resource)]
pub struct BoardPlay {
    phase: Phase,
    /// Visual distance of each orb from its cell, in cells.
    offset: [Vec2; CELLS],
    /// Seconds this battle gives for one move.
    limit: f32,
}
impl Default for BoardPlay {
    fn default() -> Self {
        Self {
            phase: Phase::Ready,
            offset: [Vec2::ZERO; CELLS],
            limit: DRAG_SECONDS,
        }
    }
}
impl BoardPlay {
    /// Seconds left for the move under way.
    pub fn time_left(&self) -> Option<f32> {
        match self.phase {
            Phase::Held { moving, .. } => moving.map(|t| (self.limit - t).max(0.0)),
            _ => None,
        }
    }
    /// Cell of the orb in the player's hand.
    pub fn held(&self) -> Option<usize> {
        match self.phase {
            Phase::Held { cell, .. } => Some(cell),
            _ => None,
        }
    }
    pub fn popping(&self) -> bool {
        matches!(self.phase, Phase::Popping(..))
    }
    fn settle(&mut self, board: &Board) {
        let matched = matched_cells(board);
        self.phase = if matched.is_empty() {
            Phase::Ready
        } else {
            Phase::Popping(0.0, matched)
        };
    }
}
fn matched_cells(board: &Board) -> Vec<usize> {
    board
        .find_matches()
        .iter()
        .map(|(x, y)| y * board.width + x)
        .collect()
}

/// How many rows each orb falls once `cleared` disappears.
fn falls(width: usize, height: usize, cleared: &[usize]) -> Vec<usize> {
    let mut out = vec![0; width * height];
    for x in 0..width {
        let kept: Vec<usize> = (0..height)
            .rev()
            .filter(|y| !cleared.contains(&(y * width + x)))
            .collect();
        for (k, y) in (0..height).rev().enumerate() {
            out[y * width + x] = match kept.get(k) {
                Some(old) => y - old,
                None => height - kept.len(),
            };
        }
    }
    out
}

pub fn play_board(
    pointer: Res<Pointer>,
    windows: Query<&Window>,
    time: Res<Time>,
    mut play: ResMut<BoardPlay>,
    mut game: ResMut<Game>,
) {
    let Ok(w) = windows.single() else { return };
    let geo = Geometry::new(w.width(), w.height());
    let g = &mut game.0;
    let Some(b): Option<&mut Battle> = g.battle.as_mut() else {
        if play.phase != Phase::Ready {
            *play = BoardPlay::default();
        }
        return;
    };
    let dt = time.delta_secs().min(0.1);
    play.limit = b.drag_seconds;
    match play.phase.clone() {
        Phase::Ready => {
            if pointer.just_down && geo.contains(pointer.start) {
                let cell = geo.cell_at(pointer.start);
                play.phase = Phase::Held { cell, moving: None };
            }
        }
        Phase::Held {
            mut cell,
            mut moving,
        } => {
            moving = moving.map(|t| t + time.delta_secs().min(0.25));
            let up = moving.is_some_and(|t| t >= play.limit);
            let target = if up { cell } else { geo.cell_at(pointer.pos) };
            while cell != target {
                let next = b.board.step_towards(cell, target);
                if next == cell {
                    break;
                }
                // The neighbour slides from where the held orb now is.
                play.offset[cell] = (geo.center(next) - geo.center(cell)) / geo.cell;
                cell = next;
                moving = moving.or(Some(0.0));
            }
            play.phase = Phase::Held { cell, moving };
            if up || !pointer.down {
                play.offset[cell] = (pointer.pos - geo.center(cell)) / geo.cell;
                play.offset[cell] = play.offset[cell].clamp(Vec2::splat(-1.0), Vec2::splat(1.0));
                play.phase = Phase::Ready;
                if moving.is_some() {
                    b.begin_resolve();
                    play.settle(&b.board);
                }
            }
        }
        Phase::Popping(t, cells) if t + dt < POP_TIME => {
            play.phase = Phase::Popping(t + dt, cells);
        }
        Phase::Popping(_, cells) => {
            let rows = falls(b.board.width, b.board.height, &cells);
            b.resolve_pass(&mut g.rng);
            for (i, n) in rows.iter().enumerate() {
                play.offset[i] = Vec2::new(0.0, -(*n as f32));
            }
            play.phase = Phase::Falling(0.0);
        }
        Phase::Falling(t) if t + dt < FALL_TIME => play.phase = Phase::Falling(t + dt),
        Phase::Falling(_) => play.settle(&b.board),
    }
    let ease = (-dt * 16.0).exp();
    for o in &mut play.offset {
        *o = if o.length() < 0.01 {
            Vec2::ZERO
        } else {
            *o * ease
        };
    }
}

/// Bar with the time left for the move, and its filling.
#[derive(Component)]
pub struct MoveTimer {
    fill: bool,
}
pub fn spawn_timer(root: &mut ChildSpawnerCommands, geo: &Geometry) {
    root.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: px(geo.origin.x),
            top: px(geo.origin.y - 13.0),
            width: px(geo.cell * Geometry::COLS),
            height: px(14),
            padding: UiRect::all(px(3)),
            border_radius: BorderRadius::all(px(7)),
            ..default()
        },
        BackgroundColor(Color::srgb(0.2, 0.11, 0.06)),
        ZIndex(2),
        Visibility::Hidden,
        MoveTimer { fill: false },
    ))
    .with_child((
        Node {
            width: percent(100),
            height: percent(100),
            border_radius: BorderRadius::all(px(4)),
            ..default()
        },
        BackgroundColor(LEAF),
        MoveTimer { fill: true },
    ));
}
pub fn draw_timer(
    play: Res<BoardPlay>,
    mut parts: Query<(&MoveTimer, &mut Node, &mut BackgroundColor, &mut Visibility)>,
) {
    let left = play.time_left();
    for (part, mut node, mut color, mut visible) in &mut parts {
        if !part.fill {
            visible.set_if_neq(match left {
                Some(_) => Visibility::Inherited,
                None => Visibility::Hidden,
            });
        } else if let Some(left) = left {
            let share = left / play.limit;
            node.width = percent(share * 100.0);
            color.0 = match share {
                s if s > 0.5 => LEAF,
                s if s > 0.25 => HONEY,
                _ => BERRY,
            };
        }
    }
}

#[derive(Component)]
pub struct OrbCell(usize);

fn orb_icon(c: OrbColor) -> &'static str {
    match c {
        OrbColor::Fire => "orb_fire",
        OrbColor::Wood => "orb_wood",
        OrbColor::Water => "orb_water",
        OrbColor::Earth => "orb_earth",
        OrbColor::Light => "orb_light",
        OrbColor::Dark => "orb_dark",
        OrbColor::Wind => "orb_wind",
    }
}
pub fn element_icon(index: usize) -> &'static str {
    orb_icon(OrbColor::ALL[index])
}

/// Orbs, laid out inside a parent whose content box starts at `geo.origin`.
pub fn spawn_orbs(tray: &mut ChildSpawnerCommands, geo: &Geometry) {
    let gap = geo.cell * 0.05;
    for i in 0..CELLS {
        let at = geo.center(i) - geo.origin - geo.cell / 2.0;
        // Checkered wells make straight lines easy to see.
        let odd = (i + i / Board::DEFAULT_WIDTH).is_multiple_of(2);
        let shade = if odd { 0.16 } else { 0.26 };
        tray.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(at.x),
                top: px(at.y),
                width: px(geo.cell),
                height: px(geo.cell),
                ..default()
            },
            BackgroundColor(Color::srgba(0.12, 0.06, 0.03, shade)),
        ));
        tray.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(at.x + gap),
                top: px(at.y + gap),
                width: px(geo.cell - gap * 2.0),
                height: px(geo.cell - gap * 2.0),
                ..default()
            },
            ImageNode::default(),
            UiTransform::default(),
            ZIndex(1),
            OrbCell(i),
        ));
    }
}

pub fn draw_orbs(
    game: Res<Game>,
    play: Res<BoardPlay>,
    pointer: Res<Pointer>,
    art: Res<Art>,
    windows: Query<&Window>,
    mut cells: Query<(&OrbCell, &mut ImageNode, &mut UiTransform, &mut ZIndex)>,
) {
    let (Some(b), Ok(w)) = (&game.0.battle, windows.single()) else {
        return;
    };
    let geo = Geometry::new(w.width(), w.height());
    for (cell, mut image, mut transform, mut z) in &mut cells {
        let i = cell.0;
        let icon = art.icon(if b.board.is_blank(i) {
            "orb_blank"
        } else {
            orb_icon(b.board.cells[i])
        });
        if image.image != icon {
            image.image = icon;
        }
        let (mut shift, mut scale, mut layer) = (play.offset[i] * geo.cell, 1.0, 1);
        match &play.phase {
            Phase::Held { cell, .. } if *cell == i => {
                shift = pointer.pos - geo.center(i);
                scale = 1.3;
                layer = 3;
            }
            Phase::Popping(t, cells) if cells.contains(&i) => {
                let k = t / POP_TIME;
                scale = (1.0 + 0.9 * k - 2.0 * k * k).max(0.0);
                layer = 2;
            }
            _ => {}
        }
        // Orbs falling in from above the tray stay hidden until they enter it.
        let y = geo.center(i).y + shift.y;
        let hidden = y < geo.origin.y && layer < 3;
        image.color = if hidden { Color::NONE } else { Color::WHITE };
        *transform = UiTransform {
            translation: Val2::px(shift.x, shift.y),
            scale: Vec2::splat(scale),
            ..default()
        };
        if z.0 != layer {
            z.0 = layer;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn board_fits_phones_tablets_and_desktops() {
        for (w, h) in [
            (360., 640.),
            (411., 700.),
            (844., 390.),
            (667., 375.),
            (1024., 768.),
            (1920., 1080.),
        ] {
            let g = Geometry::new(w, h);
            let end = g.origin + Vec2::new(Geometry::COLS, Geometry::ROWS) * g.cell;
            assert!(g.cell >= 40.0, "{w}x{h}: orbs too small to touch");
            assert!(g.origin.x >= 10.0 && end.x + 10.0 <= w, "{w}x{h}");
            assert!(g.origin.y >= 66.0 && end.y + 66.0 <= h, "{w}x{h}");
            assert!(
                g.field.height() > 120.0 && g.field.width() > 250.0,
                "{w}x{h}"
            );
        }
    }
    #[test]
    fn board_fits_phones_and_desktops() {
        for (w, h) in [
            (360.0, 560.0),
            (390.0, 844.0),
            (411.0, 700.0),
            (820.0, 1180.0),
            (844.0, 390.0),
            (1280.0, 720.0),
        ] {
            let g = Geometry::new(w, h);
            let end = g.origin + Vec2::new(Geometry::COLS, Geometry::ROWS) * g.cell;
            assert!(g.origin.min_element() > 0.0, "{w}x{h} {g:?}");
            assert!(end.x < w && end.y < h - 60.0, "{w}x{h} {g:?}");
            assert!(g.cell >= 40.0, "{w}x{h}: orbs big enough for a finger");
            assert!(g.field.height() > 120.0, "{w}x{h}: room for the lane {g:?}");
        }
    }
    #[test]
    fn a_move_ends_when_its_time_is_up() {
        use bevy::ecs::system::RunSystemOnce;
        let mut world = World::new();
        let mut state = game_core::state::GameState::new_game(3);
        state.start_battle();
        world.insert_resource(Game(state));
        world.init_resource::<BoardPlay>();
        world.init_resource::<Time>();
        let window = world.spawn(Window::default()).id();
        let size = world.get::<Window>(window).unwrap();
        let geo = Geometry::new(size.width(), size.height());
        let step = |world: &mut World, cell: usize, press: bool, secs: f32| {
            let mut finger = Pointer::default();
            (finger.pos, finger.start) = (geo.center(cell), geo.center(cell));
            (finger.down, finger.just_down) = (true, press);
            world.insert_resource(finger);
            let dt = std::time::Duration::from_secs_f32(secs);
            world.resource_mut::<Time>().advance_by(dt);
            world.run_system_once(play_board).unwrap();
            world.resource::<BoardPlay>().time_left()
        };
        // Holding still to think costs nothing.
        for i in 0..100 {
            assert_eq!(step(&mut world, 7, i == 0, 0.1), None);
        }
        assert_eq!(step(&mut world, 8, false, 0.1), Some(DRAG_SECONDS));
        for i in 0..48 {
            assert!(step(&mut world, 8 + i % 2, false, 0.1).is_some());
        }
        step(&mut world, 8, false, 0.3);
        assert_eq!(world.resource::<BoardPlay>().held(), None);
        // The finger is still down: it has to lift before the next move.
        for _ in 0..100 {
            step(&mut world, 9, false, 0.1);
        }
        assert_eq!(world.resource::<BoardPlay>().held(), None);
    }
    #[test]
    fn falling_matches_the_core_board() {
        let mut rng = game_core::rng::Rng::new(4);
        let mut b = Board::new(6, 5, &mut rng);
        for k in 0..200 {
            b.drag_towards(k % 30, (k * 11 + 5) % 30);
            loop {
                let cleared = matched_cells(&b);
                if cleared.is_empty() {
                    break;
                }
                let before = b.cells.clone();
                b.resolve_pass(&mut rng);
                for (i, n) in falls(6, 5, &cleared).into_iter().enumerate() {
                    // Orbs that came from inside the board keep their colour.
                    if i >= n * 6 && !cleared.contains(&(i - n * 6)) {
                        assert_eq!(b.cells[i], before[i - n * 6]);
                    }
                }
            }
        }
    }
}
