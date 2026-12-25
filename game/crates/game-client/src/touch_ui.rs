//! Touch action bar: every keyboard action as a tappable button, so
//! phones can play without keys. Buttons show/hide by context
//! (village / dungeon / battle / dialogue / level-up choice) and share
//! systems::do_action with the keyboard path. Skill tree keeps its
//! own top-right button in skill_ui.
use crate::{input::{tap_released, Action}, scene::Game, systems::{do_action, UiLocale}};
use bevy::{prelude::*, ui::{ComputedNode, UiGlobalTransform}, ui_widgets::Button};

#[derive(Component, Clone, Copy)]
pub struct TouchBtn(pub Action);
#[derive(Component)] pub struct TouchBar;

const FONT: &str = "fonts/noto-sans-tc-subset.ttf";
const BTNS: &[(&str, Action)] = &[
    ("ui.btn.interact", Action::Interact),
    ("ui.btn.guild", Action::GuildQuest),
    ("ui.btn.dungeon", Action::EnterDungeon),
    ("ui.btn.shop", Action::Shop),
    ("ui.btn.dialogue", Action::Dialogue),
    ("ui.btn.advance", Action::DungeonAdvance),
    ("ui.btn.treasure", Action::Treasure),
    ("ui.btn.retreat", Action::Retreat),
    ("ui.btn.orbs", Action::ResolveOrbs),
    ("ui.btn.release", Action::ReleaseSkill),
    ("ui.btn.mode", Action::ToggleMode),
    ("ui.btn.choice", Action::ChooseSkill(0)),
    ("ui.btn.choice", Action::ChooseSkill(1)),
    ("ui.btn.choice", Action::ChooseSkill(2)),
];

pub fn setup_touch_ui(mut commands: Commands, assets: Res<AssetServer>,
    locale: Res<UiLocale>, windows: Query<&Window>) {
    let (w, h) = windows.single().map(|x| (x.width(), x.height()))
        .unwrap_or((1280.0, 720.0));
    let portrait = h >= w;
    // Portrait: full-width bottom strip (tap exclusion in systems
    // matches 124px). Landscape: left-bottom column, board stays right.
    let bar = if portrait {
        Node { position_type: PositionType::Absolute, left: Val::Px(0.0),
            bottom: Val::Px(0.0), width: Val::Percent(100.0),
            flex_direction: FlexDirection::Row, flex_wrap: FlexWrap::Wrap,
            justify_content: JustifyContent::Center, align_items: AlignItems::Center,
            row_gap: Val::Px(6.0), column_gap: Val::Px(6.0),
            padding: UiRect::all(Val::Px(8.0)), ..default() }
    } else {
        Node { position_type: PositionType::Absolute, left: Val::Px(0.0),
            bottom: Val::Px(0.0), width: Val::Px(204.0),
            flex_direction: FlexDirection::Row, flex_wrap: FlexWrap::Wrap,
            justify_content: JustifyContent::Center, align_items: AlignItems::Center,
            row_gap: Val::Px(6.0), column_gap: Val::Px(6.0),
            padding: UiRect::all(Val::Px(8.0)), ..default() }
    };
    commands.spawn((bar, TouchBar, BackgroundColor(Color::srgba(0.05, 0.05, 0.10, 0.55))))
        .with_children(|bar| {
            for (i, (key, action)) in BTNS.iter().enumerate() {
                let label = match action {
                    Action::ChooseSkill(n) =>
                        format!("{} {}", locale.0.t(key), n + 1),
                    _ => locale.0.t(key).to_string(),
                };
                let hue = [0.20, 0.55, 0.35, 0.75][i % 4];
                bar.spawn((Button, TouchBtn(*action), Node {
                        min_width: Val::Px(84.0), min_height: Val::Px(48.0),
                        padding: UiRect::axes(Val::Px(8.0), Val::Px(6.0)),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        border_radius: BorderRadius::all(Val::Px(10.0)),
                        display: Display::None, ..default() },
                    BackgroundColor(Color::srgb(hue * 0.5, 0.32, 0.55))))
                    .with_children(|b| {
                        b.spawn((Text::new(label),
                            TextFont { font: bevy::text::FontSource::Handle(
                                assets.load(FONT)),
                                font_size: FontSize::Px(16.0), ..default() },
                            TextColor(Color::WHITE)));
                    });
            }
        });
}

/// Which buttons make sense right now.
fn visible(g: &game_core::state::GameState, a: Action) -> bool {
    let battle = g.battle.is_some();
    let dungeon = g.dungeon.is_some();
    match a {
        Action::Interact | Action::GuildQuest | Action::EnterDungeon
            | Action::Shop => !battle && !dungeon,
        Action::Dialogue => g.dialogue.is_some(),
        Action::DungeonAdvance | Action::Treasure => dungeon && !battle,
        Action::Retreat => dungeon,
        Action::ResolveOrbs | Action::ReleaseSkill | Action::ToggleMode => battle,
        Action::ChooseSkill(_) => !g.progression.pending_choices.is_empty(),
        _ => false,
    }
}

pub fn touch_ui_system(game: Res<Game>, windows: Query<&Window>,
    mut bar: Query<&mut Node, (With<TouchBar>, Without<TouchBtn>)>,
    mut btns: Query<(&TouchBtn, &mut Node), Without<TouchBar>>) {
    // Startup window size can be the desktop default before the
    // canvas resizes, so orientation is applied every frame here,
    // not only at setup: portrait full-width strip, landscape column.
    if let (Ok(w), Ok(mut node)) = (windows.single(), bar.single_mut()) {
        node.width = if w.height() >= w.width() { Val::Percent(100.0) }
            else { Val::Px(204.0) };
    }
    // Display::None (not Visibility::Hidden) so hidden buttons
    // don't reserve layout space in the bar.
    for (btn, mut node) in &mut btns {
        node.display = if visible(&game.0, btn.0) { Display::Flex }
            else { Display::None };
    }
}

/// Own hit test on tap release: Bevy picking/Activate did not fire
/// for these buttons in the WASM trial (verified headless), and a
/// short tap can press+release between frames anyway.
pub fn touch_input(mut game: ResMut<Game>, touches: Res<Touches>,
    mouse: Res<ButtonInput<MouseButton>>, windows: Query<&Window>,
    btns: Query<(&TouchBtn, &ComputedNode, &UiGlobalTransform, &Node)>) {
    let Some(tap) = tap_released(&touches, &mouse, &windows) else { return };
    let scale = windows.single().map(|w| w.scale_factor()).unwrap_or(1.0);
    let point = tap * scale; // ComputedNode rects are physical px
    for (btn, node, transform, style) in &btns {
        if style.display != Display::None && node.contains_point(*transform, point) {
            do_action(&mut game.0, btn.0); break;
        }
    }
}
