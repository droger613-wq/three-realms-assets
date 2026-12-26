//! Dialogue portrait + orb board grid UI (basic).
//! Portrait shows during dialogue; orb grid mirrors core battle board.
use crate::scene::Game;
use bevy::prelude::*;
use game_core::{
    orb::{Board, OrbColor},
    rng::Rng,
};

#[derive(Component)]
pub struct PortraitImg;
#[derive(Component)]
pub struct OrbCell(pub usize);
#[derive(Component)]
pub struct OrbGrid;
/// Colored board shown outside battle (the next battle gets its own).
#[derive(Resource)]
pub struct OrbPreview(pub Board);
impl Default for OrbPreview {
    fn default() -> Self {
        Self(Board::new(
            Board::DEFAULT_WIDTH,
            Board::DEFAULT_HEIGHT,
            &mut Rng::new(7),
        ))
    }
}

pub fn setup_ui(mut commands: Commands, assets: Res<AssetServer>, windows: Query<&Window>) {
    // 6x5 board cell size adapts to orientation: portrait uses most of the
    // width for touch, landscape keeps the board as a side panel.
    let (win_w, win_h) = windows
        .single()
        .map(|w| (w.width(), w.height()))
        .unwrap_or((1280.0, 720.0));
    let target_w = if win_h >= win_w {
        win_w * 0.92
    } else {
        (win_w * 0.34).min(300.0)
    };
    // Portrait board must clear the two-row menu bar below it.
    let cell = ((target_w - 20.0) / 6.0).clamp(30.0, if win_h >= win_w { 44.0 } else { 56.0 });
    // Dialogue portrait, bottom-left; hidden until dialogue starts.
    commands.spawn((
        ImageNode::new(assets.load("portraits/portrait_baru_tiger.jpg")),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(16.0),
            bottom: Val::Px(132.0),
            width: Val::Px(140.0),
            height: Val::Px(140.0),
            ..default()
        },
        Visibility::Hidden,
        PortraitImg,
    ));
    // Orb board 6x5 grid, bottom-right (landscape side / portrait bottom area).
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                right: Val::Px(16.0),
                bottom: Val::Px(if win_h >= win_w { 140.0 } else { 16.0 }),
                display: Display::Grid,
                grid_template_columns: vec![GridTrack::px(cell); 6],
                grid_template_rows: vec![GridTrack::px(cell); 5],
                row_gap: Val::Px(4.0),
                column_gap: Val::Px(4.0),
                ..default()
            },
            Visibility::Hidden,
            OrbGrid,
        ))
        .with_children(|grid| {
            for i in 0..30 {
                grid.spawn((
                    Node {
                        width: Val::Px(cell),
                        height: Val::Px(cell),
                        border: UiRect::all(Val::Px(2.0)),
                        border_radius: BorderRadius::all(Val::Px(cell / 2.0)),
                        ..default()
                    },
                    BorderColor::all(Color::srgb(0.55, 0.55, 0.55)),
                    BackgroundColor(Color::srgb(0.3, 0.3, 0.3)),
                    OrbCell(i),
                ));
            }
        });
}

fn orb_color(c: OrbColor) -> Color {
    // Seven elements: fire red, wood green, water blue, earth yellow,
    // light white, dark black, wind cyan/teal.
    match c {
        OrbColor::Fire => Color::srgb(0.92, 0.16, 0.12),
        OrbColor::Wood => Color::srgb(0.16, 0.72, 0.24),
        OrbColor::Water => Color::srgb(0.12, 0.38, 0.95),
        OrbColor::Earth => Color::srgb(0.96, 0.80, 0.10),
        OrbColor::Light => Color::srgb(1.0, 1.0, 1.0),
        OrbColor::Dark => Color::srgb(0.05, 0.05, 0.08),
        OrbColor::Wind => Color::srgb(0.10, 0.85, 0.80),
    }
}

pub fn sync_ui(
    game: Res<Game>,
    preview: Res<OrbPreview>,
    assets: Res<AssetServer>,
    windows: Query<&Window>,
    mut portrait: Query<
        (&mut Visibility, &mut ImageNode, &mut Node),
        (With<PortraitImg>, Without<OrbGrid>),
    >,
    mut cells: Query<
        (&OrbCell, &mut BackgroundColor, &mut Node),
        (Without<OrbGrid>, Without<PortraitImg>),
    >,
    mut grid: Query<
        (&mut Visibility, &mut Node),
        (With<OrbGrid>, Without<PortraitImg>, Without<OrbCell>),
    >,
) {
    if let Ok((mut vis, mut img, mut node)) = portrait.single_mut() {
        // Clear of the menu bar: above it in portrait, right of the
        // left column in landscape.
        if let Ok(w) = windows.single() {
            if w.height() >= w.width() {
                node.left = Val::Px(16.0);
                node.bottom = Val::Px(132.0);
            } else {
                node.left = Val::Px(232.0);
                node.bottom = Val::Px(16.0);
            }
        }
        match game
            .0
            .battle
            .is_none()
            .then(|| game.0.dialogue.as_ref())
            .flatten()
            .and_then(|d| d.current())
        {
            Some(line) => {
                *vis = Visibility::Visible;
                img.image = assets.load(match line.portrait.as_str() {
                    "baru" => "portraits/portrait_baru_tiger.jpg",
                    _ => "portraits/portrait_human_companion.jpg",
                });
            }
            None => *vis = Visibility::Hidden,
        }
    }
    // Battle board while fighting, colored preview board otherwise;
    // never leave the 30 cells at their grey placeholder color.
    // Board only during battle; outside battle it covered half the
    // phone screen and swallowed the village view.
    // Startup window size is the desktop default before the canvas
    // resizes, so board geometry is applied every frame: portrait
    // smaller cells above the menu bar, landscape side panel.
    let (win_w, win_h) = windows
        .single()
        .map(|w| (w.width(), w.height()))
        .unwrap_or((1280.0, 720.0));
    let portrait = win_h >= win_w;
    let target_w = if portrait {
        win_w * 0.92
    } else {
        (win_w * 0.34).min(300.0)
    };
    let cell_px = ((target_w - 20.0) / 6.0).clamp(30.0, if portrait { 44.0 } else { 56.0 });
    for (mut v, mut node) in &mut grid {
        *v = if game.0.battle.is_some() {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
        node.bottom = Val::Px(if portrait { 140.0 } else { 16.0 });
        node.grid_template_columns = vec![GridTrack::px(cell_px); 6];
        node.grid_template_rows = vec![GridTrack::px(cell_px); 5];
    }
    let board = game
        .0
        .battle
        .as_ref()
        .map(|b| &b.board)
        .unwrap_or(&preview.0);
    for (cell, mut bg, mut node) in &mut cells {
        node.width = Val::Px(cell_px);
        node.height = Val::Px(cell_px);
        node.border_radius = BorderRadius::all(Val::Px(cell_px / 2.0));
        if let Some(c) = board.cells.get(cell.0) {
            bg.0 = orb_color(*c);
        }
    }
}
