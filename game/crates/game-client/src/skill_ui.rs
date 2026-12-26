//! Skill evolution / weapon specialization / skill-tree panel.
//! Toggle with K or the top-right button; every control is a Bevy UI
//! Button so mouse and touch share one path. Panel rebuilds only when
//! its signature (open, tree, exp, skills, nodes) changes.
use crate::{input::tap_released, scene::Game, systems::UiLocale};
use bevy::{
    prelude::*,
    ui::{ComputedNode, UiGlobalTransform},
    ui_widgets::Button,
};
use game_core::{
    orb::OrbColor,
    skill_catalog::WEAPON_ARTS,
    skill_tree::{TreeKind, SKILL_TREES},
    state::NodeStatus,
};

#[derive(Resource, Default)]
pub struct SkillUi {
    pub open: bool,
    tree_idx: usize,
    message: String,
    signature: String,
}

#[derive(Component)]
pub struct SkillUiRoot;
#[derive(Component, Clone)]
pub enum UiAction {
    Toggle,
    Tree(usize),
    Node(String),
    Evolve(OrbColor),
    EvolveMartial,
    ChooseWeapon(String),
    UpgradeMartial(String),
}

const FONT: &str = "fonts/noto-sans-tc-subset.ttf";
fn text_font(assets: &AssetServer, size: f32) -> TextFont {
    TextFont {
        font: bevy::text::FontSource::Handle(assets.load(FONT)),
        font_size: FontSize::Px(size),
        ..default()
    }
}
fn label(
    parent: &mut ChildSpawnerCommands,
    assets: &AssetServer,
    s: &str,
    size: f32,
    color: Color,
) {
    parent.spawn((
        Text::new(s.to_string()),
        text_font(assets, size),
        TextColor(color),
    ));
}
fn button(
    parent: &mut ChildSpawnerCommands,
    assets: &AssetServer,
    s: String,
    action: UiAction,
    bg: Color,
    min_w: f32,
) {
    parent
        .spawn((
            Button,
            action,
            Node {
                min_width: Val::Px(min_w),
                min_height: Val::Px(40.0),
                padding: UiRect::axes(Val::Px(8.0), Val::Px(6.0)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border_radius: BorderRadius::all(Val::Px(8.0)),
                ..default()
            },
            BackgroundColor(bg),
        ))
        .with_children(|b| label(b, assets, &s, 15.0, Color::WHITE));
}
fn row(parent: &mut ChildSpawnerCommands) -> Entity {
    parent
        .spawn(Node {
            flex_direction: FlexDirection::Row,
            flex_wrap: FlexWrap::Wrap,
            row_gap: Val::Px(6.0),
            column_gap: Val::Px(6.0),
            ..default()
        })
        .id()
}

pub fn setup_skill_ui(mut commands: Commands) {
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            ..default()
        },
        SkillUiRoot,
    ));
}

fn signature(game: &Game, ui: &SkillUi, portrait: bool) -> String {
    format!(
        "{}|{}|{}|{}|{:?}|{}|{}|{}",
        ui.open,
        ui.tree_idx,
        portrait,
        game.0.martial_exp,
        game.0.chosen_weapon_art,
        game.0
            .skills
            .iter()
            .map(|s| format!("{}:{}", s.id, s.level))
            .collect::<Vec<_>>()
            .join(","),
        game.0.unlocked_nodes.join(","),
        ui.message
    )
}

pub fn skill_ui_system(
    mut commands: Commands,
    assets: Res<AssetServer>,
    locale: Res<UiLocale>,
    game: Res<Game>,
    windows: Query<&Window>,
    mut ui: ResMut<SkillUi>,
    roots: Query<Entity, With<SkillUiRoot>>,
    children: Query<&Children>,
) {
    let (w, h) = windows
        .single()
        .map(|x| (x.width(), x.height()))
        .unwrap_or((1280.0, 720.0));
    let portrait = h >= w;
    let sig = signature(&game, &ui, portrait);
    if sig == ui.signature {
        return;
    }
    ui.signature = sig;
    let Ok(root) = roots.single() else { return };
    if let Ok(kids) = children.get(root) {
        for k in kids.iter() {
            commands.entity(k).despawn();
        }
    }
    let loc = &locale.0;
    let g = &game.0;
    commands.entity(root).with_children(|root| {
        // Always-visible toggle (top-right), touch + mouse.
        root.spawn(Node {
            position_type: PositionType::Absolute,
            right: Val::Px(12.0),
            top: Val::Px(12.0),
            ..default()
        })
        .with_children(|bar| {
            button(
                bar,
                &assets,
                loc.t("ui.skill_tree").to_string(),
                UiAction::Toggle,
                Color::srgb(0.35, 0.25, 0.55),
                110.0,
            )
        });
        if !ui.open {
            return;
        }
        // Panel: near-full width in portrait, centered column in landscape.
        root.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Percent(if portrait { 2.0 } else { 15.0 }),
                top: Val::Percent(4.0),
                width: Val::Percent(if portrait { 96.0 } else { 70.0 }),
                height: Val::Percent(92.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(8.0),
                padding: UiRect::all(Val::Px(12.0)),
                overflow: Overflow::scroll_y(),
                border_radius: BorderRadius::all(Val::Px(14.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.08, 0.07, 0.14, 0.94)),
            ScrollPosition::default(),
        ))
        .with_children(|panel| {
            label(
                panel,
                &assets,
                &format!(
                    "{}  {}:{}  {}",
                    loc.t("ui.skill_tree"),
                    loc.t("ui.martial_exp"),
                    g.martial_exp,
                    ui.message
                ),
                20.0,
                Color::WHITE,
            );
            // --- Element evolution offers ---
            label(
                panel,
                &assets,
                loc.t("ui.evolution"),
                17.0,
                Color::srgb(1.0, 0.85, 0.4),
            );
            let r = row(panel);
            panel.commands().entity(r).with_children(|r| {
                for (e, from, to, need, ready) in g.evolution_offers() {
                    let s = format!(
                        "{} {} Lv{} -> {} {}",
                        loc.t(&format!("element.{}", element_id(e))),
                        loc.t(&format!("skill.{from}")),
                        g.skill_level_of(from),
                        loc.t(&format!("skill.{to}")),
                        if ready {
                            loc.t("ui.ready").to_string()
                        } else {
                            format!("{}{}", loc.t("ui.need_level"), need)
                        }
                    );
                    button(
                        r,
                        &assets,
                        s,
                        UiAction::Evolve(e),
                        if ready {
                            Color::srgb(0.15, 0.55, 0.25)
                        } else {
                            Color::srgb(0.30, 0.30, 0.35)
                        },
                        210.0,
                    );
                }
            });
            // --- Martial: gymnastics -> body -> one weapon ---
            label(
                panel,
                &assets,
                loc.t("ui.martial"),
                17.0,
                Color::srgb(1.0, 0.85, 0.4),
            );
            let r = row(panel);
            panel.commands().entity(r).with_children(|r| {
                for id in ["gymnastics", "body_art"] {
                    if g.skill_level_of(id) > 0 {
                        button(
                            r,
                            &assets,
                            format!(
                                "{} Lv{} {}",
                                loc.t(&format!("skill.{id}")),
                                g.skill_level_of(id),
                                loc.t("ui.upgrade")
                            ),
                            UiAction::UpgradeMartial(id.into()),
                            Color::srgb(0.25, 0.40, 0.60),
                            150.0,
                        );
                    }
                }
                if let Some(chosen) = &g.chosen_weapon_art {
                    button(
                        r,
                        &assets,
                        format!(
                            "{} {} Lv{} {}",
                            loc.t("ui.chosen_weapon"),
                            loc.t(&format!("skill.{chosen}")),
                            g.skill_level_of(chosen),
                            loc.t("ui.upgrade")
                        ),
                        UiAction::UpgradeMartial(chosen.clone()),
                        Color::srgb(0.55, 0.35, 0.15),
                        190.0,
                    );
                } else if g.can_evolve_martial() {
                    button(
                        r,
                        &assets,
                        format!(
                            "{} -> {}",
                            loc.t("skill.gymnastics"),
                            loc.t("skill.body_art")
                        ),
                        UiAction::EvolveMartial,
                        Color::srgb(0.15, 0.55, 0.25),
                        180.0,
                    );
                }
            });
            if g.can_choose_weapon() {
                label(
                    panel,
                    &assets,
                    loc.t("ui.choose_weapon"),
                    16.0,
                    Color::srgb(1.0, 0.6, 0.4),
                );
                let r = row(panel);
                panel.commands().entity(r).with_children(|r| {
                    for art in WEAPON_ARTS {
                        button(
                            r,
                            &assets,
                            loc.t(&format!("skill.{art}")).to_string(),
                            UiAction::ChooseWeapon(art.into()),
                            Color::srgb(0.45, 0.25, 0.45),
                            110.0,
                        );
                    }
                });
            }
            // --- Tree selector (15 trees) ---
            label(
                panel,
                &assets,
                loc.t("ui.tree_hint"),
                14.0,
                Color::srgb(0.8, 0.8, 0.85),
            );
            let r = row(panel);
            panel.commands().entity(r).with_children(|r| {
                for (i, t) in SKILL_TREES.iter().enumerate() {
                    let locked = t.kind == TreeKind::Martial
                        && t.id != "tree_body"
                        && g.chosen_weapon_art.as_deref()
                            != Some(&format!("{}_art", t.id.trim_start_matches("tree_")));
                    button(
                        r,
                        &assets,
                        loc.t(&format!("tree.{}", t.id)).to_string(),
                        UiAction::Tree(i),
                        if i == ui.tree_idx {
                            Color::srgb(0.20, 0.55, 0.70)
                        } else if locked {
                            Color::srgb(0.25, 0.25, 0.28)
                        } else {
                            Color::srgb(0.35, 0.35, 0.45)
                        },
                        64.0,
                    );
                }
            });
            // --- Nodes of selected tree ---
            let tree = &SKILL_TREES[ui.tree_idx.min(SKILL_TREES.len() - 1)];
            let r = row(panel);
            panel.commands().entity(r).with_children(|r| {
                for node in tree.nodes {
                    let status = g.node_status(node.id);
                    let name = if loc.has(&format!("tree.{}", node.id)) {
                        loc.t(&format!("tree.{}", node.id)).to_string()
                    } else {
                        loc.t(&format!("skill.{}", node.id)).to_string()
                    };
                    let mark = match status {
                        NodeStatus::Unlocked => "✓",
                        NodeStatus::Available => "○",
                        NodeStatus::Locked => "✗",
                    };
                    let cost = if node.cost > 0 {
                        format!(" {}:{}", loc.t("ui.cost"), node.cost)
                    } else {
                        String::new()
                    };
                    let lvl = if g.skill_level_of(node.id) > 0 {
                        format!(" Lv{}", g.skill_level_of(node.id))
                    } else {
                        String::new()
                    };
                    button(
                        r,
                        &assets,
                        format!("{mark} {name}{lvl}{cost}"),
                        UiAction::Node(node.id.into()),
                        match status {
                            NodeStatus::Unlocked => Color::srgb(0.15, 0.50, 0.25),
                            NodeStatus::Available => Color::srgb(0.20, 0.45, 0.65),
                            NodeStatus::Locked => Color::srgb(0.28, 0.28, 0.32),
                        },
                        150.0,
                    );
                }
            });
        });
    });
}

fn element_id(e: OrbColor) -> &'static str {
    match e {
        OrbColor::Fire => "fire",
        OrbColor::Wood => "wood",
        OrbColor::Water => "water",
        OrbColor::Earth => "earth",
        OrbColor::Light => "light",
        OrbColor::Dark => "dark",
        OrbColor::Wind => "wind",
    }
}

pub fn skill_ui_input(keys: Res<ButtonInput<KeyCode>>, mut ui: ResMut<SkillUi>) {
    if keys.just_pressed(KeyCode::KeyK) {
        ui.open = !ui.open;
    }
    if keys.just_pressed(KeyCode::Escape) {
        ui.open = false;
    }
    if ui.open {
        if keys.just_pressed(KeyCode::Comma) {
            ui.tree_idx = (ui.tree_idx + SKILL_TREES.len() - 1) % SKILL_TREES.len();
        }
        if keys.just_pressed(KeyCode::Period) {
            ui.tree_idx = (ui.tree_idx + 1) % SKILL_TREES.len();
        }
    }
}

/// Button activation via own tap hit test (see touch_ui::touch_input).
pub fn skill_button_input(
    locale: Res<UiLocale>,
    mut game: ResMut<Game>,
    mut ui: ResMut<SkillUi>,
    touches: Res<Touches>,
    mouse: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window>,
    buttons: Query<(&UiAction, &ComputedNode, &UiGlobalTransform)>,
) {
    let Some(tap) = tap_released(&touches, &mouse, &windows) else {
        return;
    };
    let scale = windows.single().map(|w| w.scale_factor()).unwrap_or(1.0);
    let point = tap * scale;
    let loc = &locale.0;
    if let Some((action, _, _)) = buttons
        .iter()
        .find(|(_, node, transform)| node.contains_point(**transform, point))
    {
        ui.message = match action {
            UiAction::Toggle => {
                ui.open = !ui.open;
                String::new()
            }
            UiAction::Tree(i) => {
                ui.tree_idx = *i;
                String::new()
            }
            UiAction::Node(id) => {
                if game.0.unlock_tree_node(id) {
                    loc.t("ui.node_unlocked").to_string()
                } else {
                    loc.t("ui.action_failed").to_string()
                }
            }
            UiAction::Evolve(e) => match game.0.evolve_element(*e) {
                Some(id) => format!("{}: {}", loc.t("ui.evolved"), loc.t(&format!("skill.{id}"))),
                None => loc.t("ui.action_failed").to_string(),
            },
            UiAction::EvolveMartial => {
                if game.0.evolve_martial() {
                    loc.t("ui.evolved").to_string()
                } else {
                    loc.t("ui.action_failed").to_string()
                }
            }
            UiAction::ChooseWeapon(id) => {
                if game.0.choose_weapon_art(id) {
                    format!(
                        "{}: {}",
                        loc.t("ui.weapon_chosen"),
                        loc.t(&format!("skill.{id}"))
                    )
                } else {
                    loc.t("ui.action_failed").to_string()
                }
            }
            UiAction::UpgradeMartial(id) => {
                if game.0.upgrade_martial(id) {
                    format!(
                        "{} Lv{}",
                        loc.t(&format!("skill.{id}")),
                        game.0.skill_level_of(id)
                    )
                } else {
                    loc.t("ui.action_failed").to_string()
                }
            }
        };
        ui.signature.clear(); // force rebuild
    }
}
