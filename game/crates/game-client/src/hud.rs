//! Always-visible screens: village, dungeon, battle and dialogue.
use crate::{
    act::{Act, Solid, Tap},
    board::{element_icon, spawn_orbs, Geometry},
    theme::*,
    ui::{LiveText, Meter, Modal, View},
};
use bevy::prelude::*;
use game_core::{
    dungeon::RoomKind,
    orb::OrbColor,
    quest::{QuestKind, QuestState},
};

pub fn meter(parent: &mut ChildSpawnerCommands, width: Val, height: f32, fills: &[(Meter, Color)]) {
    parent
        .spawn((
            Node {
                width,
                height: px(height),
                padding: UiRect::all(px(2)),
                border_radius: BorderRadius::all(px(height / 2.0)),
                ..default()
            },
            BackgroundColor(TIMBER_DARK),
        ))
        .with_children(|bar| {
            for (m, color) in fills {
                bar.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(2),
                        top: px(2),
                        bottom: px(2),
                        width: percent(0),
                        max_width: percent(98),
                        border_radius: BorderRadius::all(px(height / 2.0 - 2.0)),
                        ..default()
                    },
                    BackgroundColor(*color),
                    *m,
                ));
            }
        });
}

pub fn chip(parent: &mut ChildSpawnerCommands, v: &View, name: &str, amount: u32) {
    parent
        .spawn((
            Node {
                padding: UiRect::new(px(4), px(9), px(1), px(1)),
                border_radius: BorderRadius::all(px(14)),
                ..row(3.0)
            },
            BackgroundColor(PLASTER.with_alpha(0.94)),
        ))
        .with_children(|c| {
            icon(c, v.art, name, 24.0);
            text(c, amount.to_string(), 15.0, INK);
        });
}

/// Chip whose number follows the game without rebuilding the screen.
pub fn live_chip(parent: &mut ChildSpawnerCommands, v: &View, name: &str, what: LiveText) {
    parent
        .spawn((
            Node {
                padding: UiRect::new(px(4), px(9), px(1), px(1)),
                border_radius: BorderRadius::all(px(14)),
                ..row(3.0)
            },
            BackgroundColor(PLASTER.with_alpha(0.94)),
        ))
        .with_children(|c| {
            icon(c, v.art, name, 24.0);
            c.spawn((text_bundle("0", 15.0, INK), what));
        });
}

pub fn village(root: &mut ChildSpawnerCommands, v: &View) {
    // Top: who you are and what you carry.
    root.spawn(Node {
        position_type: PositionType::Absolute,
        left: px(10),
        right: px(10),
        top: px(10),
        justify_content: JustifyContent::SpaceBetween,
        align_items: AlignItems::FlexStart,
        ..default()
    })
    .with_children(|top| {
        top.spawn(column(6.0)).with_children(|left| {
            left.spawn(panel(Node {
                padding: UiRect::new(px(4), px(12), px(2), px(2)),
                align_self: AlignSelf::FlexStart,
                ..row(8.0)
            }))
            .with_children(|p| {
                icon(p, v.art, "face_hero", 50.0);
                p.spawn(column(4.0)).with_children(|c| {
                    text(
                        c,
                        format!("{} Lv{}", v.loc.with_name("hero.card", v.g), v.g.level()),
                        16.0,
                        INK,
                    );
                    meter(c, px(96), 11.0, &[(Meter::Exp, HONEY)]);
                });
            });
            left.spawn(Node {
                flex_wrap: FlexWrap::Wrap,
                row_gap: px(4),
                ..row(4.0)
            })
            .with_children(|r| {
                let inv = &v.g.inventory;
                chip(r, v, "gold", inv.gold);
                for item in ["herb", "wood", "ore"] {
                    chip(r, v, item, inv.count(item));
                }
            });
        });
        top.spawn(button_bundle(
            Act::Open(Modal::Menu),
            ROOF_BLUE,
            Node::default(),
        ))
        .with_children(|b| text(b, v.t("ui.menu"), 16.0, Color::WHITE));
    });
    if v.g.dialogue.is_some() {
        return; // the talk takes the bottom of the screen
    }
    // Bottom: goal and the four places a player needs most.
    root.spawn(Node {
        position_type: PositionType::Absolute,
        left: px(0),
        right: px(0),
        bottom: px(12),
        align_items: AlignItems::Center,
        ..column(8.0)
    })
    .with_children(|bottom| {
        bottom
            .spawn((
                Node {
                    padding: UiRect::axes(px(14), px(5)),
                    border_radius: BorderRadius::all(px(14)),
                    max_width: percent(94),
                    ..default()
                },
                BackgroundColor(TIMBER_DARK.with_alpha(0.85)),
            ))
            .with_children(|b| text(b, v.t(goal(v)), 14.0, PLASTER));
        bottom
            .spawn(plank(Node {
                padding: UiRect::all(px(6)),
                ..row(6.0)
            }))
            .with_children(|bar| {
                let side = ((v.w - 66.0) / 6.0).min(84.0);
                for (name, key, act) in [
                    ("harvest", "ui.nav.harvest", Act::Open(Modal::Harvest)),
                    ("town", "ui.nav.town", Act::EnterTown),
                    ("guild", "ui.nav.guild", Act::Open(Modal::Guild)),
                    ("dungeon", "ui.nav.dungeon", Act::Open(Modal::Dungeon)),
                    ("shop", "ui.nav.shop", Act::Open(Modal::Shop)),
                    ("skill", "ui.nav.skills", Act::Open(Modal::Skills)),
                ] {
                    bar.spawn(button_bundle(
                        act,
                        PLASTER,
                        Node {
                            width: px(side),
                            padding: UiRect::all(px(3)),
                            ..column(0.0)
                        },
                    ))
                    .with_children(|b| {
                        icon(b, v.art, name, (side * 0.72).min(52.0));
                        text(b, v.t(key), 15.0, INK);
                    });
                }
            });
    });
}

/// One line telling the player what to do next.
fn goal(v: &View) -> &'static str {
    let main = v.g.quests.iter().find(|q| q.kind == QuestKind::Main);
    let has_finished = v.g.quests.iter().any(|q| q.state == QuestState::Completed);
    match main.map(|q| q.state) {
        Some(QuestState::Available) => "goal.guild",
        _ if has_finished => "goal.claim",
        _ if v.g.max_floor == 1 => "goal.dungeon",
        _ => "goal.free",
    }
}

pub fn dialogue(root: &mut ChildSpawnerCommands, v: &View) {
    let Some(line) = v.g.dialogue.as_ref().and_then(|d| d.current()) else {
        return;
    };
    // The whole screen continues the talk, not just the box.
    root.spawn((
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::FlexEnd,
            padding: UiRect::all(px(12)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.15, 0.09, 0.05, 0.25)),
        Tap(Act::NextLine),
    ))
    .with_children(|screen| {
        screen
            .spawn(Node {
                width: percent(100),
                max_width: px(680),
                ..column(0.0)
            })
            .with_children(|c| {
                c.spawn((
                    ImageNode::new(v.art.icon(&format!("face_{}", line.portrait))),
                    Node {
                        width: px(150),
                        height: px(150),
                        margin: UiRect::new(px(14), px(0), px(0), px(-6)),
                        ..default()
                    },
                ));
                c.spawn((
                    Node {
                        border: UiRect::all(px(4)),
                        border_radius: BorderRadius::all(px(18)),
                        padding: UiRect::new(px(16), px(16), px(12), px(10)),
                        min_height: px(122),
                        justify_content: JustifyContent::SpaceBetween,
                        ..column(8.0)
                    },
                    BackgroundColor(PLASTER),
                    BorderColor::all(TIMBER),
                ))
                .with_children(|b| {
                    text(b, v.t(&line.speaker_key), 17.0, ROOF_ORANGE);
                    text(b, v.t(&line.text_key), 19.0, INK);
                    b.spawn(Node {
                        align_self: AlignSelf::FlexEnd,
                        ..default()
                    })
                    .with_children(|r| text(r, v.t("ui.tap_continue"), 13.0, INK_SOFT));
                });
            });
    });
}

pub fn dungeon(root: &mut ChildSpawnerCommands, v: &View) {
    let Some(d) = &v.g.dungeon else { return };
    let here = d.current_room();
    root.spawn(Node {
        position_type: PositionType::Absolute,
        left: px(10),
        right: px(10),
        bottom: px(12),
        justify_content: JustifyContent::Center,
        ..default()
    })
    .with_children(|r| {
        r.spawn(panel(Node {
            width: percent(100),
            max_width: px(560),
            padding: UiRect::all(px(14)),
            ..column(12.0)
        }))
        .with_children(|p| {
            let title = v.t("ui.dungeon_floor").replace("{n}", &d.floor.to_string());
            text(p, title, 21.0, INK);
            // The way through: one tile per room, the current one lit.
            p.spawn(Node {
                flex_wrap: FlexWrap::Wrap,
                row_gap: px(6),
                ..row(6.0)
            })
            .with_children(|r| {
                for room in d.path() {
                    let current = room.id == d.current;
                    let color = match (current, room.cleared) {
                        (true, _) => HONEY,
                        (_, true) => LEAF.with_alpha(0.45),
                        _ => PLASTER_DARK,
                    };
                    r.spawn((
                        Node {
                            padding: UiRect::all(px(4)),
                            border: UiRect::all(px(2)),
                            border_radius: BorderRadius::all(px(10)),
                            ..default()
                        },
                        BackgroundColor(color),
                        BorderColor::all(if current { ROOF_ORANGE } else { STONE }),
                    ))
                    .with_children(|t| icon(t, v.art, room_icon(room.kind, d.floor), 34.0));
                }
            });
            let note = match here.kind {
                RoomKind::Rest => "room.rest",
                RoomKind::Treasure if !here.opened => "room.treasure",
                RoomKind::Boss => "room.boss_done",
                _ => "room.clear",
            };
            text(p, v.t(note), 16.0, INK_SOFT);
            p.spawn(Node {
                flex_wrap: FlexWrap::Wrap,
                row_gap: px(8),
                ..row(8.0)
            })
            .with_children(|r| {
                if here.kind == RoomKind::Treasure && !here.opened {
                    button(r, &v.t("ui.open_chest"), Act::Treasure, HONEY.darker(0.12));
                }
                if d.boss_cleared {
                    let next = Act::EnterDungeon(d.floor + 1);
                    button(r, &v.t("ui.next_floor"), next, ROOF_ORANGE);
                } else {
                    button(r, &v.t("ui.advance"), Act::Advance, ROOF_ORANGE);
                }
                button(r, &v.t("ui.go_home"), Act::Retreat, ROOF_BLUE);
            });
        });
    });
}
fn room_icon(kind: RoomKind, floor: u32) -> &'static str {
    match kind {
        RoomKind::Entrance => "dungeon",
        RoomKind::Battle if floor == 1 => "slime",
        RoomKind::Treasure => "chest",
        RoomKind::Rest => "hotspring",
        RoomKind::Battle | RoomKind::Boss => "skeleton",
    }
}

pub fn battle(root: &mut ChildSpawnerCommands, v: &View) {
    let Some(b) = &v.g.battle else { return };
    let geo = Geometry::new(v.w, v.h);
    // Top: the line being defended.
    root.spawn(Node {
        position_type: PositionType::Absolute,
        left: px(10),
        // Beside the board in landscape, above it in portrait.
        right: px(v.w - geo.field.max.x + 10.0),
        top: px(10),
        justify_content: JustifyContent::SpaceBetween,
        ..row(8.0)
    })
    .with_children(|top| {
        top.spawn(panel(Node {
            padding: UiRect::axes(px(8), px(4)),
            ..row(8.0)
        }))
        .with_children(|p| {
            icon(p, v.art, "guild", 34.0);
            let width = px((geo.field.width() * 0.28).min(240.0));
            let fills = [(Meter::BaseHp, LEAF), (Meter::Shield, SHIELD)];
            meter(p, width, 16.0, &fills);
            p.spawn((text_bundle("", 15.0, INK), LiveText::BaseHp));
        });
        top.spawn((
            Node {
                padding: UiRect::axes(px(8), px(2)),
                border_radius: BorderRadius::all(px(14)),
                ..row(4.0)
            },
            BackgroundColor(PLASTER.with_alpha(0.94)),
        ))
        .with_children(|c| {
            let floor = v.g.dungeon.as_ref().map_or(0, |d| d.floor);
            let foe = match (floor, b.boss) {
                (0, _) => "boss",
                (1, false) => "slime",
                _ => "skeleton",
            };
            icon(c, v.art, foe, 30.0);
            c.spawn((text_bundle("", 17.0, INK), LiveText::Enemies));
        });
        top.spawn(button_bundle(Act::Retreat, ROOF_BLUE, Node::default()))
            .with_children(|b| text(b, v.t("ui.retreat"), 15.0, Color::WHITE));
    });
    let board_w = geo.cell * Geometry::COLS;
    // Element charge: when a bar fills, that element's skill is cast.
    root.spawn(Node {
        position_type: PositionType::Absolute,
        left: px(geo.origin.x),
        top: px(geo.origin.y - 58.0),
        width: px(board_w),
        height: px(44),
        justify_content: JustifyContent::Center,
        ..row(6.0)
    })
    .with_children(|r| {
        for i in 0..b.board.colors.min(OrbColor::COUNT) {
            r.spawn((
                Node {
                    padding: UiRect::all(px(3)),
                    border_radius: BorderRadius::all(px(12)),
                    align_items: AlignItems::Center,
                    ..column(2.0)
                },
                BackgroundColor(PLASTER.with_alpha(0.94)),
            ))
            .with_children(|c| {
                icon(c, v.art, element_icon(i), 26.0);
                let color = crate::lane::element_color(OrbColor::ALL[i]);
                let width = (board_w / b.board.colors as f32 - 14.0).min(56.0);
                meter(c, px(width), 9.0, &[(Meter::Channel(i), color)]);
            });
        }
    });
    root.spawn(plank(Node {
        position_type: PositionType::Absolute,
        left: px(geo.origin.x - 10.0),
        top: px(geo.origin.y - 10.0),
        width: px(board_w + 20.0),
        height: px(geo.cell * Geometry::ROWS + 20.0),
        padding: UiRect::all(px(6)),
        ..default()
    }))
    .with_children(|tray| {
        tray.spawn(Node {
            position_type: PositionType::Absolute,
            left: px(6),
            top: px(6),
            ..default()
        })
        .with_children(|t| spawn_orbs(t, &geo));
    });
    root.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: px(geo.origin.x - 10.0),
            top: px(geo.origin.y + geo.cell * Geometry::ROWS + 18.0),
            width: px(board_w + 20.0),
            justify_content: JustifyContent::Center,
            ..row(8.0)
        },
        Solid,
    ))
    .with_children(|r| {
        if v.g.martial_exp == 0 && b.martial_exp == 0 {
            // First fight, nothing cleared yet: explain the one gesture.
            r.spawn((
                Node {
                    padding: UiRect::axes(px(12), px(8)),
                    border_radius: BorderRadius::all(px(12)),
                    ..default()
                },
                BackgroundColor(PLASTER),
            ))
            .with_children(|b| text(b, v.t("ui.drag_hint"), 14.0, INK));
            return;
        }
        let (key, color) = if b.magazine() {
            ("ui.mode.store", ROOF_BLUE)
        } else {
            ("ui.mode.instant", LEAF)
        };
        button(r, &v.t(key), Act::ToggleMode, color);
        if b.magazine() {
            r.spawn(button_bundle(Act::Release, ROOF_ORANGE, Node::default()))
                .with_children(|b| {
                    text(b, v.t("ui.release"), 17.0, Color::WHITE);
                    b.spawn((text_bundle("0", 19.0, HONEY), LiveText::Stored));
                });
        }
    });
}
