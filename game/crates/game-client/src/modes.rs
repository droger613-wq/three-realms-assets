//! Screens of the two side modes: harvest runs and the settlement.
use crate::{
    act::Act,
    board::element_icon,
    hud::{chip, live_chip, meter},
    modals::{body, entry, heading, sheet},
    theme::*,
    ui::{LiveText, Meter, Modal, View},
};
use bevy::prelude::*;
use game_core::{
    harvest::Area,
    orb::OrbColor,
    story::Goal,
    story::Side,
    town::{affords, Building, Cost, Kind, Refusal, Work, MAX_LEVEL, WALL},
};

const SHAPES: [&str; OrbColor::COUNT] = [
    "shape.fire",
    "shape.wood",
    "shape.water",
    "shape.earth",
    "shape.light",
    "shape.dark",
    "shape.wind",
];

fn top_bar(root: &mut ChildSpawnerCommands, content: impl FnOnce(&mut ChildSpawnerCommands)) {
    root.spawn(Node {
        position_type: PositionType::Absolute,
        left: px(10),
        right: px(10),
        top: px(10),
        justify_content: JustifyContent::SpaceBetween,
        align_items: AlignItems::FlexStart,
        ..default()
    })
    .with_children(content);
}
fn chips(p: &mut ChildSpawnerCommands, content: impl FnOnce(&mut ChildSpawnerCommands)) {
    p.spawn(Node {
        flex_wrap: FlexWrap::Wrap,
        row_gap: px(4),
        max_width: px(330),
        ..row(4.0)
    })
    .with_children(content);
}
fn hint(p: &mut ChildSpawnerCommands, s: String) {
    p.spawn((
        Node {
            padding: UiRect::axes(px(14), px(5)),
            border_radius: BorderRadius::all(px(14)),
            max_width: percent(94),
            ..default()
        },
        BackgroundColor(TIMBER_DARK.with_alpha(0.85)),
    ))
    .with_children(|b| text(b, s, 14.0, PLASTER));
}
fn bottom_bar(root: &mut ChildSpawnerCommands, content: impl FnOnce(&mut ChildSpawnerCommands)) {
    root.spawn(Node {
        position_type: PositionType::Absolute,
        left: px(0),
        right: px(0),
        bottom: px(12),
        align_items: AlignItems::Center,
        ..column(8.0)
    })
    .with_children(content);
}

// ---------------------------------------------------------------- harvest

pub fn harvest(root: &mut ChildSpawnerCommands, v: &View) {
    let Some(run) = &v.g.harvest else { return };
    top_bar(root, |top| {
        top.spawn(Node {
            flex_grow: 1.0,
            flex_basis: px(0),
            min_width: px(0),
            ..column(6.0)
        })
        .with_children(|left| {
            left.spawn(panel(Node {
                padding: UiRect::new(px(4), px(12), px(4), px(4)),
                align_self: AlignSelf::FlexStart,
                ..row(8.0)
            }))
            .with_children(|p| {
                icon(p, v.art, v.hero_face(), 50.0);
                p.spawn(column(5.0)).with_children(|c| {
                    let hp = [(Meter::RunHp, BERRY), (Meter::RunShield, SHIELD)];
                    meter(c, px(130), 15.0, &hp);
                    c.spawn(row(6.0)).with_children(|r| {
                        text(r, format!("Lv {}", run.level), 14.0, INK);
                        meter(r, px(84), 10.0, &[(Meter::RunExp, HONEY)]);
                    });
                });
            });
            chips(left, |r| {
                for item in ["herb", "wood", "ore", "meat"] {
                    live_chip(r, v, item, LiveText::Loot(item));
                }
                for item in
                    v.g.story
                        .errand()
                        .iter()
                        .copied()
                        .filter(|_| v.g.story.on_errand())
                {
                    live_chip(r, v, item, LiveText::Loot(item));
                }
            });
        });
        top.spawn(Node {
            align_items: AlignItems::FlexEnd,
            ..column(6.0)
        })
        .with_children(|right| {
            right
                .spawn(plank(Node {
                    padding: UiRect::axes(px(12), px(2)),
                    ..default()
                }))
                .with_children(|p| {
                    p.spawn((text_bundle("", 25.0, PLASTER), LiveText::Time));
                });
            right
                .spawn(button_bundle(Act::EndHarvest, ROOF_BLUE, Node::default()))
                .with_children(|b| text(b, v.t("harvest.leave"), 14.0, Color::WHITE));
        });
    });
    bottom_bar(root, |b| {
        if v.g.story.on_errand() && run.errand_done() {
            hint(b, v.t("harvest.errand_done"));
        } else if run.level == 1 {
            hint(b, v.t("harvest.drag"));
        }
        b.spawn(row(6.0)).with_children(|r| {
            for (i, power) in run.power.iter().enumerate().filter(|p| *p.1 > 0) {
                r.spawn((
                    Node {
                        align_items: AlignItems::Center,
                        padding: UiRect::all(px(3)),
                        border_radius: BorderRadius::all(px(12)),
                        ..column(0.0)
                    },
                    BackgroundColor(PLASTER.with_alpha(0.9)),
                ))
                .with_children(|c| {
                    icon(c, v.art, element_icon(i), 34.0);
                    text(c, format!("Lv{power}"), 12.0, INK);
                });
            }
        });
    });
}

pub fn harvest_offer(root: &mut ChildSpawnerCommands, v: &View) {
    let Some(run) = &v.g.harvest else { return };
    sheet(root, v, &v.t("harvest.pick"), false, |p| {
        body(p, |b| {
            for (i, e) in run.offer.iter().enumerate() {
                let e = *e as usize;
                let Some(skill) = &run.skills[e] else {
                    continue;
                };
                let next = run.power[e] + 1;
                let step = if next == 1 {
                    v.t("harvest.wake")
                } else {
                    format!("{} Lv{next}", v.t("harvest.stronger"))
                };
                entry(
                    b,
                    v,
                    element_icon(e),
                    v.skill(&skill.id),
                    v.t(SHAPES[e]),
                    |r| button(r, &step, Act::PickPower(i), ROOF_ORANGE),
                );
            }
        })
    });
}

pub fn harvest_report(root: &mut ChildSpawnerCommands, v: &View) {
    let Some(report) = &v.g.harvest_report else {
        return;
    };
    let title = if report.down {
        "harvest.down"
    } else {
        "harvest.done"
    };
    sheet(root, v, &v.t(title), false, |p| {
        body(p, |b| {
            let line = format!(
                "{} {}　{} {}",
                v.t("harvest.kills"),
                report.kills,
                v.t("harvest.grass"),
                report.grass
            );
            text(b, line, 17.0, INK);
            if report.opened {
                text(b, v.t("harvest.opened"), 17.0, ROOF_ORANGE);
            }
            if report.gift {
                let from = match v.g.story.side() {
                    Side::God => "harvest.gift.wish",
                    _ => "harvest.gift",
                };
                text(b, v.t(from), 17.0, LEAF);
            }
            if report.dragon {
                text(b, v.t("harvest.dragon"), 17.0, LEAF);
            }
            if report.items.is_empty() {
                text(b, v.t("harvest.empty"), 16.0, INK_SOFT);
                button(b, &v.t("ui.continue"), Act::Close, ROOF_ORANGE);
                return;
            }
            b.spawn(Node {
                flex_wrap: FlexWrap::Wrap,
                row_gap: px(8),
                ..row(8.0)
            })
            .with_children(|r| {
                for (item, n) in &report.items {
                    r.spawn(card(row(6.0))).with_children(|c| {
                        icon(c, v.art, item_icon(item), 44.0);
                        text(c, format!("×{n}"), 21.0, INK);
                    });
                }
            });
            button(b, &v.t("harvest.keep"), Act::Close, ROOF_ORANGE);
            let sell = format!("{} +{}", v.t("harvest.sell"), v.g.haul_value());
            button(b, &sell, Act::SellHaul, ROOF_BLUE);
        })
    });
}

pub fn harvest_gate(root: &mut ChildSpawnerCommands, v: &View) {
    sheet(root, v, &v.t("harvest.title"), true, |p| {
        body(p, |b| {
            text(b, v.t("harvest.note"), 15.0, INK_SOFT);
            for area in Area::ALL {
                let open = v.g.area_open(area);
                let rich = v.t(&format!("item.{}", area.specialty()));
                let note = if open {
                    let ore = |e: &OrbColor| v.t(&format!("item.{}", e.ore()));
                    let ores: Vec<_> = area.elements().iter().map(ore).collect();
                    let (rich_in, level) = (v.t("harvest.rich"), area.level());
                    format!("{rich_in}{rich}　Lv{level}\n{}", ores.join(&v.t("ui.list")))
                } else {
                    v.t("harvest.locked")
                };
                let title = v.t(&format!("area.{}", area.id()));
                entry(b, v, area.specialty(), title, note, |r| {
                    if open {
                        button(r, &v.t("harvest.go"), Act::StartHarvest(area), ROOF_ORANGE)
                    } else {
                        disabled(r, &v.t("ui.locked"))
                    }
                });
            }
        })
    });
}

// ------------------------------------------------------------- settlement

/// Icon of a kind of building.
fn kind_icon(kind: Kind) -> &'static str {
    match kind {
        Kind::Mill => "town",
        other => other.id(),
    }
}
fn kind_name(v: &View, kind: Kind) -> String {
    v.t(&format!("town.kind.{}", kind.id()))
}

pub fn town(root: &mut ChildSpawnerCommands, v: &View) {
    let t = &v.g.town;
    top_bar(root, |top| {
        top.spawn(Node {
            flex_grow: 1.0,
            flex_basis: px(0),
            min_width: px(0),
            ..column(6.0)
        })
        .with_children(|left| {
            left.spawn(panel(Node {
                padding: UiRect::new(px(4), px(12), px(2), px(2)),
                align_self: AlignSelf::FlexStart,
                ..row(8.0)
            }))
            .with_children(|p| {
                icon(p, v.art, "town", 50.0);
                p.spawn(column(3.0)).with_children(|c| {
                    text(c, format!("{} Lv{}", v.t("{base}"), t.level()), 17.0, INK);
                    let fame = match t.next_level_at() {
                        Some(next) => format!("{} {}/{next}", v.t("town.fame"), t.fame),
                        None => format!("{} {}", v.t("town.fame"), t.fame),
                    };
                    let free = t.residents().saturating_sub(t.workers());
                    let people = format!(
                        "{} {}　{} {free}",
                        v.t("town.residents"),
                        t.residents(),
                        v.t("town.free")
                    );
                    text(c, fame, 14.0, INK_SOFT);
                    text(c, people, 14.0, INK_SOFT);
                });
            });
            chips(left, |r| {
                let inv = &v.g.inventory;
                chip(r, v, "gold", inv.gold);
                for item in ["wood", "ore", "herb", "meat", "pumpkin"] {
                    chip(r, v, item, inv.count(item));
                }
            });
        });
        top.spawn(button_bundle(
            Act::LeaveTown,
            ROOF_BLUE,
            Node {
                flex_shrink: 0.0,
                ..default()
            },
        ))
        .with_children(|b| text(b, v.t("ui.go_home"), 16.0, Color::WHITE));
    });
    if v.g.talking() {
        return; // the talk takes the bottom of the screen
    }
    bottom_bar(root, |b| {
        let story = v.g.story.goal_key();
        crate::hud::next_chapter(b, v);
        let here = v.g.story.goal() == Some(Goal::Raise);
        let key = story.as_deref().unwrap_or(town_goal(v));
        let what = v.t(if here { "ui.raise_here" } else { key });
        if v.g.story.goal_in_village() {
            let lead = format!("{what}　{}", v.t("ui.lead"));
            button(b, &lead, Act::FollowGoal, ROOF_BLUE);
        } else {
            hint(b, what);
        }
        b.spawn(plank(Node {
            padding: UiRect::all(px(6)),
            ..row(8.0)
        }))
        .with_children(|bar| {
            button(bar, &v.t("town.collect"), Act::CollectAll, LEAF);
            button(
                bar,
                &v.t("town.orders"),
                Act::Open(Modal::Orders),
                ROOF_ORANGE,
            );
            button(
                bar,
                &v.t("ui.nav.harvest"),
                Act::Open(Modal::Harvest),
                ROOF_BLUE,
            );
        });
    });
}
fn town_goal(v: &View) -> &'static str {
    let t = &v.g.town;
    let free = t.plots[..t.open_plots()].iter().any(|p| p.is_none());
    let can = Kind::ALL
        .iter()
        .any(|k| t.level() >= k.unlock() && affords(&v.g.inventory, t.price(k.cost(1))));
    match (t.workers(), free && can) {
        (_, true) => "town.goal.build",
        (0, _) => "town.goal.start",
        _ => "town.goal.orders",
    }
}

fn cost_line(p: &mut ChildSpawnerCommands, v: &View, cost: Cost) {
    let inv = &v.g.inventory;
    let parts = [
        ("gold", cost.gold, inv.gold),
        ("wood", cost.wood, inv.count("wood")),
        ("ore", cost.ore, inv.count("ore")),
    ];
    p.spawn(row(4.0)).with_children(|r| {
        for (item, need, have) in parts.into_iter().filter(|p| p.1 > 0) {
            icon(r, v.art, item, 20.0);
            let color = if have >= need { INK_SOFT } else { BERRY };
            text(r, need.to_string(), 14.0, color);
        }
    });
}
fn recipe(v: &View, w: &Work) -> String {
    let makes = format!(
        "{} {}",
        v.t("town.makes"),
        v.t(&format!("item.{}", w.output))
    );
    if w.inputs.is_empty() {
        return makes;
    }
    let uses: Vec<_> = w
        .inputs
        .iter()
        .map(|(i, n)| format!("{}×{n}", v.t(&format!("item.{i}"))))
        .collect();
    format!("{makes}　{} {}", v.t("town.uses"), uses.join(" "))
}

pub fn plot(root: &mut ChildSpawnerCommands, v: &View, plot: usize) {
    match v.g.town.plots.get(plot) {
        Some(Some(b)) => building(root, v, plot, b),
        _ => build_menu(root, v, plot),
    }
}
fn build_menu(root: &mut ChildSpawnerCommands, v: &View, plot: usize) {
    let t = &v.g.town;
    sheet(root, v, &v.t("town.build"), true, |p| {
        body(p, |b| {
            if t.workers() >= t.residents() {
                text(b, v.t("town.no_resident"), 15.0, ROOF_ORANGE);
            }
            if !t.wall {
                b.spawn(card(Node {
                    flex_shrink: 0.0,
                    ..row(10.0)
                }))
                .with_children(|c| {
                    icon(c, v.art, "weapon_shield", 52.0);
                    c.spawn(Node {
                        flex_grow: 1.0,
                        flex_basis: px(0),
                        ..column(2.0)
                    })
                    .with_children(|l| {
                        text(l, v.t("town.wall"), 17.0, INK);
                        text(l, v.t("town.wall.note"), 13.0, INK_SOFT);
                        cost_line(l, v, t.price(WALL));
                    });
                    if affords(&v.g.inventory, t.price(WALL)) {
                        button(c, &v.t("ui.build"), Act::BuildWall, ROOF_ORANGE);
                    } else {
                        disabled(c, &v.t("ui.not_enough"));
                    }
                });
            }
            for kind in Kind::ALL {
                b.spawn(card(Node {
                    flex_shrink: 0.0,
                    ..row(10.0)
                }))
                .with_children(|c| {
                    icon(c, v.art, kind_icon(kind), 52.0);
                    c.spawn(Node {
                        flex_grow: 1.0,
                        flex_basis: px(0),
                        ..column(2.0)
                    })
                    .with_children(|l| {
                        text(l, kind_name(v, kind), 17.0, INK);
                        let note = match kind.work() {
                            Some(w) => recipe(v, &w),
                            None => v.t("town.kind.house.note"),
                        };
                        text(l, note, 13.0, INK_SOFT);
                        cost_line(l, v, t.price(kind.cost(1)));
                    });
                    match t.can_build(&v.g.inventory, plot, kind) {
                        Ok(()) => button(c, &v.t("ui.build"), Act::Build(plot, kind), ROOF_ORANGE),
                        Err(Refusal::Locked) => {
                            let need = v.t("ui.need_town");
                            disabled(c, &need.replace("{n}", &kind.unlock().to_string()))
                        }
                        Err(Refusal::NoResident) => disabled(c, &v.t("ui.no_people")),
                        Err(_) => disabled(c, &v.t("ui.not_enough")),
                    }
                });
            }
        })
    });
}
fn building(root: &mut ChildSpawnerCommands, v: &View, plot: usize, b: &Building) {
    let title = format!("{} Lv{}", kind_name(v, b.kind), b.level);
    sheet(root, v, &title, true, |p| {
        body(p, |s| {
            s.spawn(row(12.0)).with_children(|r| {
                icon(r, v.art, kind_icon(b.kind), 84.0);
                r.spawn(Node {
                    flex_grow: 1.0,
                    flex_basis: px(0),
                    ..column(4.0)
                })
                .with_children(|c| {
                    let Some(w) = b.kind.work() else {
                        text(c, v.t("town.kind.house.note"), 15.0, INK);
                        return;
                    };
                    text(c, recipe(v, &w), 15.0, INK);
                    let pace = format!("{:.0} {}", v.g.town.seconds(b), v.t("town.each"));
                    let cap = format!("{} {}", v.t("town.cap"), b.cap());
                    text(c, format!("{pace}　{cap}"), 14.0, INK_SOFT);
                    if b.jobs > 0 {
                        let busy = format!("{} ×{}", v.t("ui.brewing"), b.jobs);
                        text(c, busy, 15.0, ROOF_ORANGE);
                    }
                });
            });
            if b.kind.work().is_some_and(|w| !w.inputs.is_empty()) {
                let n = v.g.town.startable(&v.g.inventory, plot);
                s.spawn(row(8.0)).with_children(|r| {
                    if n == 0 {
                        disabled(r, &v.t("ui.not_enough"));
                        return;
                    }
                    button(r, &v.t("town.start_one"), Act::Produce(plot, 1), LEAF);
                    if n > 1 {
                        let all = format!("{} ×{n}", v.t("town.start_all"));
                        button(r, &all, Act::Produce(plot, n), LEAF);
                    }
                });
            }
            if b.level >= MAX_LEVEL {
                text(s, v.t("town.max"), 15.0, INK_SOFT);
                return;
            }
            heading(s, format!("{} Lv{}", v.t("town.upgrade"), b.level + 1));
            let mut next = b.clone();
            next.level += 1;
            let gain = match b.kind.work() {
                None => format!("{} +2", v.t("town.residents")),
                Some(_) => format!(
                    "{:.0} {}　{} {}",
                    v.g.town.seconds(&next),
                    v.t("town.each"),
                    v.t("town.cap"),
                    next.cap()
                ),
            };
            let cost = v.g.town.price(b.kind.cost(next.level));
            s.spawn(card(Node {
                flex_shrink: 0.0,
                ..row(10.0)
            }))
            .with_children(|c| {
                c.spawn(Node {
                    flex_grow: 1.0,
                    flex_basis: px(0),
                    ..column(4.0)
                })
                .with_children(|l| {
                    text(l, format!("{} {gain}", v.t("town.next")), 14.0, INK);
                    cost_line(l, v, cost);
                });
                if affords(&v.g.inventory, cost) {
                    button(c, &v.t("town.upgrade"), Act::Upgrade(plot), ROOF_ORANGE);
                } else {
                    disabled(c, &v.t("ui.not_enough"));
                }
            });
        })
    });
}

pub fn orders(root: &mut ChildSpawnerCommands, v: &View) {
    sheet(root, v, &v.t("town.orders"), true, |p| {
        body(p, |b| {
            text(b, v.t("town.orders.note"), 14.0, INK_SOFT);
            for (i, o) in v.g.town.orders.iter().enumerate() {
                if o.wait > 0.0 {
                    entry(
                        b,
                        v,
                        "face_villager",
                        v.t("town.waiting"),
                        "".into(),
                        |_| {},
                    );
                    continue;
                }
                let have = v.g.inventory.count(&o.item);
                let title = format!("{} {have}/{}", v.t(&format!("item.{}", o.item)), o.qty);
                let note = format!(
                    "{} +{}　{} +{}",
                    v.t("ui.gold"),
                    o.gold,
                    v.t("town.fame"),
                    o.fame
                );
                entry(b, v, item_icon(&o.item), title, note, |r| {
                    r.spawn(column(6.0)).with_children(|c| {
                        if have >= o.qty {
                            button(c, &v.t("ui.deliver"), Act::TownDeliver(i), ROOF_ORANGE);
                        } else {
                            disabled(c, &v.t("ui.not_enough"));
                        }
                        button(c, &v.t("town.decline"), Act::Decline(i), STONE);
                    });
                });
            }
        })
    });
}
