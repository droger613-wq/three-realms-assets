//! Panels that open over the village: guild, shop, skills, dungeon gate, menu,
//! plus the battle result and level-up choice.
use crate::{
    act::{Act, Solid},
    board::element_icon,
    modes,
    naming::Naming,
    offline::Offline,
    smithy,
    theme::*,
    ui::{Modal, Scroller, View},
};
use bevy::prelude::*;
use game_core::{
    battle::best_skills,
    quest::{QuestKind, QuestState},
    save::Problem,
    skill::exp_for_next,
    skill_catalog::{skill_def, EffectKind, WEAPON_ARTS},
    skill_tree::{TreeKind, SKILL_TREES},
    state::{NodeStatus, Outcome},
};

/// Dimmed backdrop with one centred panel.
pub fn sheet(
    root: &mut ChildSpawnerCommands,
    v: &View,
    title: &str,
    closable: bool,
    content: impl FnOnce(&mut ChildSpawnerCommands),
) {
    root.spawn((
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            padding: UiRect::all(px(12)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.15, 0.09, 0.05, 0.45)),
        Solid,
    ))
    .with_children(|back| {
        back.spawn(panel(Node {
            width: percent(100),
            max_width: px(620),
            max_height: percent(100),
            overflow: Overflow::clip(),
            ..column(0.0)
        }))
        .with_children(|p| {
            p.spawn((
                Node {
                    padding: UiRect::new(px(16), px(8), px(8), px(8)),
                    justify_content: JustifyContent::SpaceBetween,
                    flex_shrink: 0.0,
                    min_height: px(56),
                    ..row(8.0)
                },
                BackgroundColor(TIMBER),
            ))
            .with_children(|h| {
                text(h, title, 21.0, PLASTER);
                if closable {
                    button(h, &v.t("ui.close"), Act::Close, ROOF_ORANGE);
                }
            });
            content(p);
        });
    });
}
/// Scrollable body of a sheet.
pub fn body(p: &mut ChildSpawnerCommands, content: impl FnOnce(&mut ChildSpawnerCommands)) {
    p.spawn((
        Node {
            padding: UiRect::all(px(14)),
            overflow: Overflow::scroll_y(),
            min_height: px(0),
            flex_shrink: 1.0,
            ..column(10.0)
        },
        ScrollPosition::default(),
        Scroller,
    ))
    .with_children(content);
}
/// Icon, two lines of text and something on the right.
pub fn entry(
    p: &mut ChildSpawnerCommands,
    v: &View,
    image: &str,
    title: String,
    note: String,
    right: impl FnOnce(&mut ChildSpawnerCommands),
) {
    p.spawn(card(Node {
        flex_shrink: 0.0,
        ..row(10.0)
    }))
    .with_children(|c| {
        icon(c, v.art, image, 46.0);
        c.spawn(Node {
            flex_grow: 1.0,
            flex_basis: px(0),
            ..column(2.0)
        })
        .with_children(|t| {
            text(t, title, 17.0, INK);
            if !note.is_empty() {
                text(t, note, 14.0, INK_SOFT);
            }
        });
        right(c);
    });
}
pub fn heading(p: &mut ChildSpawnerCommands, s: String) {
    text(p, s, 16.0, ROOF_BLUE);
}

pub fn open(root: &mut ChildSpawnerCommands, v: &View) {
    match v.ui.modal {
        Modal::None => {}
        Modal::Guild => guild(root, v),
        Modal::Shop | Modal::Smithy | Modal::Forge | Modal::Armor => shop(root, v),
        Modal::Skills => skills(root, v),
        Modal::Dungeon => gate(root, v),
        Modal::Harvest => modes::harvest_gate(root, v),
        Modal::Plot(i) => modes::plot(root, v, i),
        Modal::Orders => modes::orders(root, v),
        Modal::Endings => endings(root, v),
        Modal::Title | Modal::NewGame => {}
        Modal::Menu => sheet(root, v, &v.t("ui.menu"), true, |p| {
            body(p, |b| {
                crate::hud::progress(b, v);
                crate::offline::update_row(b, v);
                button(b, &v.t("ui.save"), Act::Save, LEAF);
                button(
                    b,
                    &v.t("ui.rename"),
                    Act::AskName(Naming::Rename),
                    ROOF_BLUE,
                );
                button(b, &v.t("ui.title"), Act::ToTitle, ROOF_BLUE);
                let music: fn(usize) -> Act = Act::Music;
                for (title, now, act) in [
                    ("ui.music", v.ui.music, music),
                    ("ui.sound", v.ui.sound, Act::Volume),
                ] {
                    b.spawn(row(6.0)).with_children(|r| {
                        text(r, v.t(title), 17.0, INK);
                        for (i, key) in ["off", "low", "mid", "high"].iter().enumerate() {
                            let active = i == now;
                            choice(r, act(i), &v.t(&format!("ui.sound.{key}")), active);
                        }
                    });
                }
                b.spawn(row(6.0)).with_children(|r| {
                    text(r, v.t("ui.language"), 17.0, INK);
                    languages(r, v);
                });
                if v.g.story.owns_weather() {
                    b.spawn(row(6.0)).with_children(|r| {
                        text(r, v.t("ui.snow"), 17.0, INK);
                        for (yes, key) in [(true, "ui.snow.on"), (false, "ui.snow.off")] {
                            let active = v.g.story.keep_snow == yes;
                            choice(r, Act::KeepSnow(yes), &v.t(key), active);
                        }
                    });
                }
                crate::offline::whole_row(b, v);
                text(b, v.t("ui.autosave"), 15.0, INK_SOFT);
                text(b, v.t("ui.controls"), 15.0, INK_SOFT);
            })
        }),
    }
}

/// All three ways it can end, for a second look.
fn endings(root: &mut ChildSpawnerCommands, v: &View) {
    sheet(root, v, &v.t("ui.endings"), true, |p| {
        body(p, |b| {
            text(b, v.t("ui.endings.note"), 15.0, INK_SOFT);
            for (i, id) in ["a", "b", "c"].into_iter().enumerate() {
                let i = i as u8;
                let title = v.t(&format!("ui.ending.{id}"));
                let mine = v.g.story.picked("end8", i);
                let note = if mine {
                    v.t("ui.ending.mine")
                } else {
                    String::new()
                };
                entry(b, v, &format!("end_{id}"), title, note, |r| {
                    let color = if mine { ROOF_ORANGE } else { ROOF_BLUE };
                    button(r, &v.t("ui.watch"), Act::WatchEnding(i), color);
                });
            }
        })
    });
}

fn languages(r: &mut ChildSpawnerCommands, v: &View) {
    for (code, name) in crate::i18n::LANGUAGES {
        choice(r, Act::Language(code), name, v.loc.0.code == code);
    }
}

/// One of several settings side by side.
fn choice(r: &mut ChildSpawnerCommands, act: Act, name: &str, active: bool) {
    let node = Node {
        flex_grow: 1.0,
        padding: UiRect::all(px(4)),
        ..default()
    };
    let color = if active { ROOF_ORANGE } else { PLASTER_DARK };
    r.spawn(button_bundle(act, color, node)).with_children(|b| {
        let ink = if active { Color::WHITE } else { INK };
        text(b, name, 16.0, ink)
    });
}

fn guild(root: &mut ChildSpawnerCommands, v: &View) {
    sheet(root, v, &v.t("building.guild_hall"), true, |p| {
        body(p, |b| {
            for q in &v.g.quests {
                let main = q.kind == QuestKind::Main;
                let image = if main { "boss" } else { "guild" };
                let title = v.t(&format!("quest.{}", q.id));
                let note = v.t(&format!("quest.{}.note", q.id));
                entry(b, v, image, title, note, |r| match q.state {
                    QuestState::Completed => {
                        button(r, &v.t("ui.claim"), Act::ClaimQuests, HONEY.darker(0.12))
                    }
                    QuestState::TurnedIn if main => {
                        button(r, &v.t("ui.practice"), Act::Practice, ROOF_BLUE)
                    }
                    QuestState::TurnedIn => disabled(r, &v.t("ui.done")),
                    _ if main && v.g.story.active() => disabled(r, &v.t("ui.in_story")),
                    _ if main => button(r, &v.t("ui.set_out"), Act::AcceptMain, ROOF_ORANGE),
                    _ => disabled(r, &v.t("ui.in_progress")),
                });
            }
        })
    });
}

fn shop(root: &mut ChildSpawnerCommands, v: &View) {
    let now = v.ui.modal;
    sheet(root, v, &v.t("ui.nav.shop"), true, |p| {
        let tab = |key, m| (key, Act::Open(m), now == m);
        let list = [
            tab("smithy.tab.goods", Modal::Shop),
            tab("smithy.tab.weapons", Modal::Smithy),
            tab("smithy.tab.forge", Modal::Forge),
            tab("smithy.tab.armor", Modal::Armor),
        ];
        // Nobody works the forge before Baru has come.
        if v.g.story.smithy_open() {
            tabs(p, v, &list);
        }
        body(p, |b| match now {
            Modal::Smithy => smithy::shop(b, v),
            Modal::Forge => smithy::forge(b, v),
            Modal::Armor => smithy::armor(b, v),
            _ => goods(b, v),
        });
    });
}

fn goods(b: &mut ChildSpawnerCommands, v: &View) {
    let (inv, shop) = (&v.g.inventory, &v.g.shop);
    heading(b, v.t("shop.orders"));
    for o in &shop.orders {
        let have = inv.count(&o.item);
        let title = format!("{} ×{}", v.t(&format!("item.{}", o.item)), o.qty);
        let note = format!("{} {}　{} {have}", v.t("ui.gold"), o.reward, v.t("ui.have"));
        entry(b, v, item_icon(&o.item), title, note, |r| {
            if o.done {
                disabled(r, &v.t("ui.done"));
            } else if have >= o.qty {
                button(
                    r,
                    &v.t("ui.deliver"),
                    Act::Deliver(o.id.clone()),
                    ROOF_ORANGE,
                );
            } else {
                disabled(r, &v.t("ui.not_enough"));
            }
        });
    }
    heading(b, v.t("shop.make"));
    for (item, need) in [("potion", 2), ("medicinal_food", 1)] {
        let title = v.t(&format!("item.{item}"));
        let queued = shop.queue.iter().filter(|q| q.item == item).count();
        let mut note = format!("{} ×{need}", v.t("item.herb"));
        if queued > 0 {
            note += &format!("　{} ×{queued}", v.t("ui.brewing"));
        }
        entry(b, v, item_icon(item), title, note, |r| {
            if inv.count("herb") >= need {
                button(r, &v.t("ui.make"), Act::Brew(item.into()), LEAF);
            } else {
                disabled(r, &v.t("ui.not_enough"));
            }
        });
    }
    heading(b, v.t("shop.sell"));
    let goods: Vec<_> = shop
        .prices
        .iter()
        .filter(|(i, _)| inv.count(i) > 0)
        .collect();
    if goods.is_empty() {
        text(b, v.t("shop.empty"), 15.0, INK_SOFT);
    }
    for (item, price) in goods {
        let title = format!("{} ×{}", v.t(&format!("item.{item}")), inv.count(item));
        let note = format!("{} {price}", v.t("ui.gold"));
        entry(b, v, item_icon(item), title, note, |r| {
            button(r, &v.t("ui.sell"), Act::Sell(item.clone(), 1), ROOF_BLUE);
            let all = Act::Sell(item.clone(), inv.count(item));
            button(r, &v.t("ui.sell_all"), all, ROOF_ORANGE)
        });
    }
}

fn gate(root: &mut ChildSpawnerCommands, v: &View) {
    sheet(root, v, &v.t("building.dungeon"), true, |p| {
        body(p, |b| {
            text(b, v.t("dungeon.note"), 15.0, INK_SOFT);
            for floor in (1..=v.g.max_floor).rev().take(5) {
                let title = v.t("ui.dungeon_floor").replace("{n}", &floor.to_string());
                let note = if floor < v.g.max_floor {
                    v.t("ui.cleared")
                } else {
                    v.t("ui.not_cleared")
                };
                entry(b, v, "dungeon", title, note, |r| {
                    button(r, &v.t("ui.enter"), Act::EnterDungeon(floor), ROOF_ORANGE)
                });
            }
        })
    });
}

const TABS: [&str; 4] = ["tab.element", "tab.martial", "tab.merge", "tab.tree"];

/// Row of tabs under a sheet's title: label, what it does, whether it is open.
fn tabs(p: &mut ChildSpawnerCommands, v: &View, list: &[(&str, Act, bool)]) {
    // Words that do not fit next to each other get smaller.
    let wide: usize = list.iter().map(|(key, ..)| letters(&v.t(key))).sum();
    let room = v.w.min(560.0) - 40.0 - list.len() as f32 * 36.0;
    let size = 16.0 * (room / (wide as f32 * 9.5)).min(1.0);
    p.spawn(Node {
        padding: UiRect::axes(px(10), px(8)),
        flex_shrink: 0.0,
        ..row(6.0)
    })
    .with_children(|r| {
        for (key, act, open) in list {
            let node = Node {
                flex_grow: 1.0,
                padding: UiRect::all(px(4)),
                ..default()
            };
            let (color, ink) = if *open {
                (ROOF_ORANGE, Color::WHITE)
            } else {
                (PLASTER_DARK, INK)
            };
            r.spawn(button_bundle(act.clone(), color, node))
                .with_children(|b| text(b, v.t(key), size, ink));
        }
    });
}

fn skills(root: &mut ChildSpawnerCommands, v: &View) {
    sheet(root, v, &v.t("ui.nav.skills"), true, |p| {
        let list: Vec<_> = TABS
            .iter()
            .enumerate()
            .map(|(i, key)| (*key, Act::SkillTab(i), i == v.ui.tab))
            .collect();
        tabs(p, v, &list);
        body(p, |b| match v.ui.tab {
            0 => elements(b, v),
            1 => martial(b, v),
            2 => merge(b, v),
            _ => tree(b, v),
        });
    });
}

fn effect(v: &View, id: &str) -> String {
    let Some(d) = skill_def(id) else {
        return String::new();
    };
    v.t(match d.effect {
        EffectKind::Damage => "effect.damage",
        EffectKind::Heal => "effect.heal",
        EffectKind::Shield => "effect.shield",
        EffectKind::Control => "effect.control",
        EffectKind::Buff => "effect.buff",
    })
}

fn elements(b: &mut ChildSpawnerCommands, v: &View) {
    text(b, v.t("tab.element.note"), 14.0, INK_SOFT);
    let offers = v.g.evolution_offers();
    for (i, best) in best_skills(&v.g.skills).iter().enumerate() {
        let Some(best) = best else { continue };
        let title = format!("{} Lv{}", v.skill(&best.id), best.level);
        let offer = offers.iter().find(|o| o.0 as usize == i);
        let mut note = effect(v, &best.id);
        if let Some((_, from, to, need, _)) = offer {
            let from = format!("{} Lv{}/{need}", v.skill(from), v.g.skill_level_of(from));
            note += &format!(
                "\n{} {}{}",
                v.t("ui.next"),
                v.skill(to),
                v.t("ui.brackets").replace("{}", &from)
            );
        }
        entry(b, v, element_icon(i), title, note, |r| {
            if let Some((e, _, _, _, true)) = offer {
                button(r, &v.t("ui.evolve"), Act::Evolve(*e), ROOF_ORANGE);
            }
        });
    }
}

fn martial(b: &mut ChildSpawnerCommands, v: &View) {
    let pool = v.g.martial_exp;
    heading(b, format!("{} {pool}", v.t("ui.martial_exp")));
    text(b, v.t("tab.martial.note"), 14.0, INK_SOFT);
    for s in &v.g.skills {
        let trains = ["gymnastics", "body_art"].contains(&s.id.as_str())
            || v.g.chosen_weapon_art.as_deref() == Some(&s.id);
        if !trains {
            continue;
        }
        let cost = exp_for_next(s.level).saturating_sub(s.exp);
        let title = format!("{} Lv{}", v.skill(&s.id), s.level);
        let note = format!("{} {cost}", v.t("ui.cost"));
        entry(b, v, "smithy", title, note, |r| {
            if s.level >= 9 {
                disabled(r, &v.t("ui.max_level"));
            } else if pool >= cost {
                button(
                    r,
                    &v.t("ui.upgrade"),
                    Act::UpgradeMartial(s.id.clone()),
                    LEAF,
                );
            } else {
                disabled(r, &v.t("ui.not_enough"));
            }
        });
    }
    if v.g.skill_level_of("body_art") == 0 {
        let title = v.skill("body_art");
        entry(b, v, "smithy", title, v.t("martial.body.need"), |r| {
            if v.g.skill_level_of("gymnastics") >= 3 {
                button(r, &v.t("ui.evolve"), Act::EvolveMartial, ROOF_ORANGE);
            }
        });
    } else if v.g.chosen_weapon_art.is_none() {
        heading(b, v.t("ui.choose_weapon"));
        if v.g.skill_level_of("body_art") < 3 {
            text(b, v.t("martial.weapon.need"), 15.0, INK_SOFT);
            return;
        }
        b.spawn(Node {
            flex_wrap: FlexWrap::Wrap,
            row_gap: px(8),
            ..row(8.0)
        })
        .with_children(|r| {
            for art in WEAPON_ARTS {
                let act = Act::ChooseWeapon(art.into());
                button(r, &v.skill(art), act, ROOF_BLUE);
            }
        });
    }
}

fn merge(b: &mut ChildSpawnerCommands, v: &View) {
    text(b, v.t("tab.merge.note"), 14.0, INK_SOFT);
    let offers = v.g.merge_offers();
    if offers.is_empty() {
        text(b, v.t("merge.none"), 16.0, INK);
    }
    for (x, y, result, ready) in offers {
        let part = |id: &str| {
            let need = skill_def(id).map_or(4, |d| d.merge_threshold);
            format!("{} Lv{}/{need}", v.skill(id), v.g.skill_level_of(id))
        };
        let note = format!("{}\n{}＋{}", effect(v, &result), part(&x), part(&y));
        let image = skill_def(&result)
            .and_then(|d| d.element)
            .map_or("skill", |e| element_icon(e as usize));
        entry(b, v, image, v.skill(&result), note, |r| {
            if ready {
                button(
                    r,
                    &v.t("ui.merge"),
                    Act::Merge(x.clone(), y.clone()),
                    ROOF_ORANGE,
                );
            }
        });
    }
}

fn tree(b: &mut ChildSpawnerCommands, v: &View) {
    text(b, v.t("ui.tree_hint"), 14.0, INK_SOFT);
    let art = v.g.chosen_weapon_art.as_deref();
    let usable = |id: &str, kind: TreeKind| {
        kind == TreeKind::Element
            || id == "tree_body"
            || art == Some(&format!("{}_art", id.trim_start_matches("tree_")))
    };
    let shown = SKILL_TREES
        .get(v.ui.tree)
        .filter(|t| usable(t.id, t.kind))
        .or_else(|| SKILL_TREES.iter().find(|t| t.kind == TreeKind::Element));
    let Some(shown) = shown else { return };
    b.spawn(Node {
        flex_wrap: FlexWrap::Wrap,
        flex_shrink: 0.0,
        row_gap: px(6),
        ..row(6.0)
    })
    .with_children(|r| {
        for (i, t) in SKILL_TREES.iter().enumerate() {
            if !usable(t.id, t.kind) {
                continue; // other weapons' trees would only be dead ends
            }
            let color = if t.id == shown.id {
                ROOF_ORANGE
            } else {
                ROOF_BLUE
            };
            button(r, &v.t(&format!("tree.{}", t.id)), Act::Tree(i), color);
        }
    });
    for node in shown.nodes {
        let key = format!("tree.{}", node.id);
        let name = if v.loc.0.has(&key) {
            v.t(&key)
        } else {
            v.skill(node.id)
        };
        let level = v.g.skill_level_of(node.id);
        let title = if level > 0 {
            format!("{name} Lv{level}")
        } else {
            name
        };
        let mut note = node.skill_id.map(|id| effect(v, id)).unwrap_or_default();
        if node.cost > 0 {
            note = format!("{} {}", v.t("ui.cost"), node.cost);
        }
        let image = skill_def(node.id)
            .and_then(|d| d.element)
            .map_or("smithy", |e| element_icon(e as usize));
        entry(b, v, image, title, note, |r| {
            match v.g.node_status(node.id) {
                NodeStatus::Unlocked => disabled(r, &v.t("ui.unlocked")),
                NodeStatus::Available => {
                    button(r, &v.t("ui.unlock"), Act::Node(node.id.into()), LEAF)
                }
                NodeStatus::Locked => disabled(r, &v.t("ui.locked")),
            }
        });
    }
}

/// First screen: the village behind, the choice in front.
pub fn title(root: &mut ChildSpawnerCommands, v: &View) {
    // Low screens have no room for the languages below the buttons.
    let low = v.h <= 480.0;
    let mut name = v.t("game.title");
    if v.w < v.h {
        name = name.replace(": ", ":\n");
    }
    root.spawn((
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            justify_content: JustifyContent::SpaceEvenly,
            align_items: AlignItems::Center,
            padding: UiRect::all(px(16)),
            ..column(16.0)
        },
        BackgroundColor(Color::srgba(0.15, 0.09, 0.05, 0.30)),
        Solid,
    ))
    .with_children(|s| {
        s.spawn(plank(Node {
            padding: UiRect::axes(px(20), px(12)),
            ..default()
        }))
        .with_children(|p| text(p, name, (v.w * 0.062).clamp(20.0, 40.0), PLASTER));
        s.spawn(panel(Node {
            width: percent(100),
            max_width: px(380),
            padding: UiRect::all(px(16)),
            ..column(12.0)
        }))
        .with_children(|p| {
            match (&v.ui.saved, v.ui.modal) {
                (Some(_), Modal::NewGame) => {
                    text(p, v.t("title.new.warn"), 17.0, INK);
                    let ask = Act::AskName(Naming::NewGame);
                    button(p, &v.t("title.new.confirm"), ask, BERRY);
                    button(p, &v.t("ui.cancel"), Act::Open(Modal::Title), ROOF_BLUE);
                }
                (Some((name, level)), _) => {
                    let name = if name.is_empty() {
                        v.t("hero.default")
                    } else {
                        name.clone()
                    };
                    p.spawn(row(10.0)).with_children(|r| {
                        icon(r, v.art, v.hero_face(), 64.0);
                        text(r, format!("{name}　Lv {level}"), 19.0, INK);
                    });
                    button(p, &v.t("title.continue"), Act::Continue, ROOF_ORANGE);
                    button(p, &v.t("title.new"), Act::Open(Modal::NewGame), ROOF_BLUE);
                    text(p, v.t("title.hint"), 14.0, INK_SOFT);
                }
                _ => {
                    if let Some(why) = v.ui.save_problem {
                        let key = match why {
                            Problem::Newer => "title.save.newer",
                            Problem::Unreadable => "title.save.unreadable",
                        };
                        text(p, v.t(key), 17.0, INK);
                    }
                    let ask = Act::AskName(Naming::NewGame);
                    button(p, &v.t("title.new"), ask, ROOF_ORANGE);
                    text(p, v.t("title.hint"), 14.0, INK_SOFT);
                }
            }
            if !low {
                p.spawn(row(8.0)).with_children(|r| languages(r, v));
            }
        });
        if low {
            s.spawn(Node {
                position_type: PositionType::Absolute,
                left: px(12),
                bottom: px(12),
                width: px(190),
                ..row(8.0)
            })
            .with_children(|r| languages(r, v));
        }
        // In a corner of its own, so that no button moves when it appears.
        let news = matches!(
            v.ui.offline,
            Offline::New(_) | Offline::Updating(_) | Offline::Ready
        );
        let (wide, beside) = (v.w > v.h, (v.w - 380.0) / 2.0 - 16.0);
        // The menu has it as well, for screens without room beside the panel.
        if !news || wide && beside < 200.0 {
            return;
        }
        s.spawn(panel(Node {
            position_type: PositionType::Absolute,
            right: px(if wide { 8.0 } else { 16.0 }),
            bottom: px(if wide { 12.0 } else { 24.0 }),
            width: px(if wide {
                beside.min(300.0)
            } else {
                (v.w - 32.0).min(380.0)
            }),
            padding: UiRect::all(px(12)),
            ..column(8.0)
        }))
        .with_children(|p| crate::offline::update_row(p, v));
    });
}

pub fn outcome(root: &mut ChildSpawnerCommands, v: &View) {
    let won = v.g.last_outcome == Some(Outcome::Won);
    let key = if won { "outcome.won" } else { "outcome.home" };
    sheet(root, v, &v.t(key), false, |p| {
        body(p, |b| {
            b.spawn(row(12.0)).with_children(|r| {
                icon(
                    r,
                    v.art,
                    if won || !v.g.story.beside("lika") {
                        v.hero_face()
                    } else {
                        "face_lika"
                    },
                    96.0,
                );
                r.spawn(Node {
                    flex_grow: 1.0,
                    flex_basis: px(0),
                    ..default()
                })
                .with_children(|t| text(t, v.t(&format!("{key}.note")), 17.0, INK));
            });
            button(b, &v.t("ui.continue"), Act::Close, ROOF_ORANGE);
        })
    });
}

pub fn level_choice(root: &mut ChildSpawnerCommands, v: &View) {
    let Some(offer) = v.g.progression.pending_choices.first() else {
        return;
    };
    sheet(root, v, &v.t("ui.level_up_choice"), false, |p| {
        body(p, |b| {
            for (i, id) in offer.iter().enumerate() {
                let image = skill_def(id)
                    .and_then(|d| d.element)
                    .map_or("skill", |e| element_icon(e as usize));
                entry(b, v, image, v.skill(id), effect(v, id), |r| {
                    button(r, &v.t("ui.learn"), Act::ChooseSkill(i), ROOF_ORANGE)
                });
            }
        })
    });
}
