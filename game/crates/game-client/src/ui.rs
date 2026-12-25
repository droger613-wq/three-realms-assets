//! Dialogue portrait + orb board grid UI (basic).
//! Portrait shows during dialogue; orb grid mirrors core battle board.
use crate::scene::Game;
use bevy::prelude::*;
use game_core::orb::OrbColor;

#[derive(Component)] pub struct PortraitImg;
#[derive(Component)] pub struct OrbCell(pub usize);

pub fn setup_ui(mut commands: Commands, assets: Res<AssetServer>) {
    // Dialogue portrait, bottom-left; hidden until dialogue starts.
    commands.spawn((ImageNode::new(assets.load("portraits/portrait_baru_tiger.jpg")),
        Node { position_type: PositionType::Absolute, left: Val::Px(16.0),
            bottom: Val::Px(16.0), width: Val::Px(140.0), height: Val::Px(140.0),
            ..default() }, Visibility::Hidden, PortraitImg));
    // Orb board 6x4 grid, bottom-right (landscape side / portrait bottom area).
    commands.spawn(Node { position_type: PositionType::Absolute, right: Val::Px(16.0),
        bottom: Val::Px(16.0), display: Display::Grid,
        grid_template_columns: vec![GridTrack::px(36.0); 6],
        grid_template_rows: vec![GridTrack::px(36.0); 4],
        row_gap: Val::Px(4.0), column_gap: Val::Px(4.0), ..default() })
        .with_children(|grid| {
            for i in 0..24 {
                grid.spawn((Node { width: Val::Px(36.0), height: Val::Px(36.0),
                    border_radius: BorderRadius::all(Val::Px(18.0)), ..default() },
                    BackgroundColor(Color::srgb(0.3, 0.3, 0.3)), OrbCell(i)));
            }
        });
}

fn orb_color(c: OrbColor) -> Color {
    match c { OrbColor::Fire => Color::srgb(0.9, 0.3, 0.2),
        OrbColor::Water => Color::srgb(0.2, 0.5, 0.95),
        OrbColor::Nature => Color::srgb(0.3, 0.8, 0.35),
        OrbColor::Light => Color::srgb(0.95, 0.85, 0.3),
        OrbColor::Dark => Color::srgb(0.5, 0.3, 0.8) }
}

pub fn sync_ui(game: Res<Game>, assets: Res<AssetServer>,
    mut portrait: Query<(&mut Visibility, &mut ImageNode), With<PortraitImg>>,
    mut cells: Query<(&OrbCell, &mut BackgroundColor)>) {
    if let Ok((mut vis, mut img)) = portrait.single_mut() {
        match game.0.dialogue.as_ref().and_then(|d| d.current()) {
            Some(line) => { *vis = Visibility::Visible;
                img.image = assets.load(match line.portrait.as_str() {
                    "baru" => "portraits/portrait_baru_tiger.jpg",
                    _ => "portraits/portrait_human_companion.jpg" }); }
            None => *vis = Visibility::Hidden,
        }
    }
    if let Some(b) = &game.0.battle {
        for (cell, mut bg) in &mut cells {
            if let Some(c) = b.board.cells.get(cell.0) { bg.0 = orb_color(*c); }
        }
    }
}
