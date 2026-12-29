//! Always-visible screens: village, dungeon, battle and dialogue.
use crate::{
    act::{Act, Solid, Tap},
    board::{element_icon, spawn_orbs, spawn_timer, Geometry},
    cast,
    naming::Naming,
    theme::*,
    ui::{LiveText, Meter, Modal, View},
};
use bevy::prelude::*;
use game_core::{
    battle::Wonder,
    dungeon::RoomKind,
    orb::OrbColor,
    quest::{QuestKind, QuestState},
    story::{
        Fight, Naming as Named, Side, ERRAND_NEED, LEVEL2, LEVEL3, LEVEL4, LEVEL5, LEVEL6, LEVEL7,
        LEVEL8,
    },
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
                icon(p, v.art, v.hero_face(), 50.0);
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
                if v.g.story.has_faith() {
                    chip(r, v, "faith", v.g.story.faith as u32);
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
    if v.g.talking() {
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
        let story = v.g.story.goal_key();
        next_chapter(bottom, v);
        if v.g.story.fight_waits() {
            let key = story.unwrap_or_default();
            button(bottom, &v.t(&key), Act::RetryFight, ROOF_ORANGE);
        } else {
            let node = Node {
                padding: UiRect::axes(px(14), px(5)),
                border_radius: BorderRadius::all(px(14)),
                max_width: percent(94),
                flex_wrap: FlexWrap::Wrap,
                justify_content: JustifyContent::Center,
                ..row(8.0)
            };
            let color = TIMBER_DARK.with_alpha(0.85);
            // Tapping the goal of the story leads there.
            let mut bar = if v.g.story.goal().is_some() {
                bottom.spawn(button_bundle(Act::FollowGoal, color, node))
            } else {
                bottom.spawn((node, BackgroundColor(color)))
            };
            bar.with_children(|b| {
                let size = if story.is_some() { 16.0 } else { 14.0 };
                text(b, v.t(story.as_deref().unwrap_or(goal(v))), size, PLASTER);
                if v.g.story.goal().is_some() {
                    text(b, v.t("ui.lead"), 14.0, HONEY);
                } else if v.g.story.all_told() {
                    text(b, v.t("ui.story_end"), 14.0, HONEY);
                }
                for item in
                    v.g.story
                        .errand()
                        .iter()
                        .copied()
                        .filter(|_| v.g.story.on_errand())
                {
                    b.spawn(row(5.0)).with_children(|b| {
                        icon(b, v.art, item, 26.0);
                        let have = v.g.inventory.count(item).min(ERRAND_NEED);
                        text(b, format!("{have}/{ERRAND_NEED}"), 15.0, PLASTER);
                    });
                }
            });
        }
        if v.g.story.in_forest() || v.g.story.away() {
            return; // nothing but the way ahead
        }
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
                    let open = name != "town" || v.g.story.town_open();
                    bar.spawn(button_bundle(
                        act,
                        if open { PLASTER } else { STONE },
                        Node {
                            width: px(side),
                            padding: UiRect::all(px(3)),
                            ..column(0.0)
                        },
                    ))
                    .with_children(|b| {
                        icon(b, v.art, name, (side * 0.72).min(52.0));
                        let name = v.t(key);
                        // Long words shrink rather than leave their tile.
                        let size = 15.0 * (side / (letters(&name) as f32 * 9.0)).min(1.0);
                        b.spawn(text_bundle(name, size, INK))
                            .insert(TextLayout::no_wrap());
                    });
                }
            });
    });
}

/// Leads on to the next chapter, wherever the last one ended.
pub fn next_chapter(parent: &mut ChildSpawnerCommands, v: &View) {
    let Some(next) = v.g.story.next_chapter() else {
        return;
    };
    let level = match next {
        2 => LEVEL2,
        3 => LEVEL3,
        4 => LEVEL4,
        5 => LEVEL5,
        6 => LEVEL6,
        7 => LEVEL7,
        _ => LEVEL8,
    };
    parent
        .spawn(button_bundle(
            Act::NextChapter,
            ROOF_ORANGE,
            Node {
                align_items: AlignItems::Center,
                ..column(0.0)
            },
        ))
        .with_children(|b| {
            text(b, v.t(&format!("ch{next}.begin")), 18.0, Color::WHITE);
            let level = format!("{} {level}", v.t("ch2.level"));
            text(b, level, 13.0, PLASTER);
        });
}
/// Which chapter it is and what comes next, for the menu.
pub fn progress(b: &mut ChildSpawnerCommands, v: &View) {
    let s = &v.g.story;
    if s.step.is_empty() {
        text(b, v.t("ui.no_story"), 16.0, INK);
        return;
    }
    text(b, v.t(&format!("ch{}.begin", s.part.max(1))), 18.0, INK);
    let next = match (s.goal_key(), s.next_chapter()) {
        (Some(goal), _) => goal,
        (_, Some(_)) => "ui.chapter_over".into(),
        _ if s.active() => "ui.keep_talking".into(),
        _ => "ui.story_end".into(),
    };
    text(b, v.t(&next), 16.0, INK_SOFT);
    next_chapter(b, v);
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
        BackgroundColor(if v.g.story.past_life() {
            Color::srgb(0.04, 0.04, 0.08)
        } else {
            Color::srgba(0.15, 0.09, 0.05, 0.25)
        }),
        Tap(Act::NextLine),
    ))
    .with_children(|screen| {
        let told = line.speaker_key.is_empty();
        screen
            .spawn(Node {
                width: percent(100),
                max_width: px(680),
                ..column(0.0)
            })
            .with_children(|c| {
                match line.portrait.as_str() {
                    // Nobody to show: what happens, or a voice without a face.
                    "note" | "system" => {}
                    "cat" => picture(c, v, "face_cat", 220.0),
                    "balance" => picture(c, v, "great_scale", 150.0),
                    "scale" => picture(c, v, "great_scale", 260.0),
                    "flag" => {
                        let flag = v.g.story.flag().unwrap_or(0) as usize;
                        picture(c, v, emblems(v.g)[flag % 3], 170.0);
                    }
                    who => face(c, v, who),
                }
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
                    if !told {
                        text(b, v.t(&line.speaker_key), 17.0, ROOF_ORANGE);
                    }
                    let ink = if told { INK_SOFT } else { INK };
                    text(b, v.t(&line.text_key), 19.0, ink);
                    b.spawn(Node {
                        align_self: AlignSelf::FlexEnd,
                        ..default()
                    })
                    .with_children(|r| text(r, v.t("ui.tap_continue"), 13.0, INK_SOFT));
                });
            });
    });
}

fn face(c: &mut ChildSpawnerCommands, v: &View, who: &str) {
    let name = match who {
        // The god speaks as a light, the agent with the hero's face.
        "hero" if v.g.story.side() == Side::God && !v.g.story.own_body() => "face_me_lamp".into(),
        "agent" if v.g.story.own_body() => cast::hero_face(v.g.story.agent()).into(),
        "hero" | "agent" => v.hero_face().into(),
        "dragon" => {
            let color = v.g.story.young_dragon().unwrap_or(0);
            cast::young_dragon_face(color, v.g.story.dragon_grown()).into()
        }
        // One of the soldiers, and everybody at once.
        "alu" => "face_soldier".into(),
        "crowd" => "face_villager".into(),
        _ => format!("face_{who}"),
    };
    c.spawn((
        ImageNode::new(v.art.icon(&name)),
        Node {
            width: px(150),
            height: px(150),
            margin: UiRect::new(px(14), px(0), px(0), px(-6)),
            ..default()
        },
    ));
}
/// Something to look at, on a dark round plate.
fn picture(c: &mut ChildSpawnerCommands, v: &View, name: &str, size: f32) {
    let size = size.min(v.h * 0.42);
    c.spawn((
        Node {
            align_self: AlignSelf::Center,
            padding: UiRect::all(px(size * 0.1)),
            margin: UiRect::bottom(px(14)),
            border_radius: BorderRadius::all(px(size)),
            ..default()
        },
        BackgroundColor(Color::srgb(0.20, 0.23, 0.42)),
    ))
    .with_children(|p| icon(p, v.art, name, size * 0.8));
}

/// The story asks something: every answer is a button.
pub fn question(root: &mut ChildSpawnerCommands, v: &View) {
    let ask = v.g.question();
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
        Solid,
    ))
    .with_children(|screen| {
        screen
            .spawn(Node {
                width: percent(100),
                max_width: px(680),
                ..column(0.0)
            })
            .with_children(|c| {
                // Low screens need the room for the answers.
                if v.h > 480.0 {
                    match v.g.naming() {
                        Some(Named::Cat) => picture(c, v, "face_cat", 220.0),
                        Some(Named::Dragon) => face(c, v, "dragon"),
                        _ => face(c, v, "hero"),
                    }
                }
                c.spawn(panel(Node {
                    padding: UiRect::all(px(12)),
                    ..column(8.0)
                }))
                .with_children(|b| {
                    let wide = |color, act| {
                        button_bundle(
                            act,
                            color,
                            Node {
                                width: percent(100),
                                ..default()
                            },
                        )
                    };
                    let Some(ask) = ask else {
                        let (title, whose) = match v.g.naming() {
                            Some(Named::Dragon) => ("ch2.dragon.name", Naming::Dragon),
                            Some(Named::Buddy) => ("m1.buddy", Naming::Buddy),
                            Some(Named::Cat) => ("ch8.cat.name", Naming::Cat),
                            _ => ("ch1.name", Naming::Base),
                        };
                        text(b, v.t(title), 18.0, INK);
                        for (key, act, color) in [
                            ("ch1.name.type", Act::AskName(whose), ROOF_ORANGE),
                            ("ch1.name.random", Act::SuggestName, ROOF_BLUE),
                        ] {
                            b.spawn(wide(color, act))
                                .with_children(|l| text(l, v.t(key), 17.0, Color::WHITE));
                        }
                        return;
                    };
                    text(b, v.t(&ask.title), 18.0, INK);
                    // Low screens show many answers in two columns, to leave
                    // room for what is asked about.
                    let short = ask.options.iter().all(|o| letters(&v.t(&o.0)) < 12);
                    let pairs = v.h <= 480.0 && ask.options.len() > 2 && short;
                    b.spawn(Node {
                        flex_wrap: FlexWrap::Wrap,
                        justify_content: JustifyContent::SpaceBetween,
                        row_gap: px(8),
                        ..default()
                    })
                    .with_children(|b| {
                        for (i, (key, asked)) in ask.options.iter().enumerate() {
                            let color = if *asked { STONE } else { ROOF_BLUE };
                            let node = Node {
                                width: percent(if pairs { 49 } else { 100 }),
                                ..default()
                            };
                            b.spawn(button_bundle(Act::Answer(i as u8), color, node))
                                .with_children(|l| {
                                    if ask.flags {
                                        icon(l, v.art, emblems(v.g)[i], 40.0);
                                    }
                                    text(l, v.t(key), 17.0, Color::WHITE);
                                });
                        }
                    });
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
        RoomKind::Treasure => "chest",
        RoomKind::Rest => "hotspring",
        RoomKind::Battle | RoomKind::Boss => cast::floor_icon(floor),
    }
}

/// Small miracles, below the bar of the line being defended.
fn wonders(root: &mut ChildSpawnerCommands, v: &View, geo: &Geometry) {
    let faith = v.g.story.faith;
    root.spawn(Node {
        position_type: PositionType::Absolute,
        left: px(10),
        right: px(v.w - geo.field.max.x + 10.0),
        top: px(60),
        ..row(6.0)
    })
    .with_children(|r| {
        chip(r, v, "faith", faith as u32);
        for wonder in Wonder::ALL {
            let key = match wonder {
                Wonder::Warm => "wonder.warm",
                Wonder::Bright => "wonder.bright",
                Wonder::Calm => "wonder.calm",
            };
            let color = if faith > 0 { ROOF_ORANGE } else { STONE };
            let node = Node {
                padding: UiRect::axes(px(14), px(5)),
                ..default()
            };
            r.spawn(button_bundle(Act::Work(wonder), color, node))
                .with_children(|b| text(b, v.t(key), 18.0, Color::WHITE));
        }
    });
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
            p.spawn((text_bundle("", 15.0, INK), LiveText::BaseHp))
                .insert(TextLayout::no_wrap());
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
            let foe = match floor {
                0 => match v.g.story.fight() {
                    Some(Fight::Mochi) => "face_mochi",
                    Some(Fight::Tree) => "face_oldtree",
                    Some(Fight::Shadow) => "face_shadow",
                    Some(Fight::Armor) => "face_armor",
                    Some(Fight::Guards) => "face_guard",
                    Some(Fight::Frost) => "face_frost",
                    Some(Fight::Blank) => "face_blank",
                    Some(Fight::Stamps) => "face_stamp",
                    Some(Fight::Scale) => "great_scale",
                    Some(Fight::Statues) => "face_statue",
                    Some(Fight::Tourney) => "face_gladiator",
                    Some(Fight::Cloaks | Fight::Horns) => "face_bandit",
                    _ => "boss",
                },
                _ => cast::floor_icon(floor),
            };
            icon(c, v.art, foe, 30.0);
            c.spawn((text_bundle("", 17.0, INK), LiveText::Enemies))
                .insert(TextLayout::no_wrap());
        });
        top.spawn(button_bundle(Act::Retreat, ROOF_BLUE, Node::default()))
            .with_children(|b| text(b, v.t("ui.retreat"), 15.0, Color::WHITE));
    });
    if v.g.story.has_faith() {
        wonders(root, v, &geo);
    }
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
    spawn_timer(root, &geo);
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
