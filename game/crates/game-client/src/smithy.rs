//! The smithy tabs of the shop sheet: weapons bought with gold, and elemental
//! weapons and armour forged from what settlement and harvest bring in.
use crate::{
    act::Act,
    board::element_icon,
    modals::{entry, heading},
    theme::*,
    ui::View,
};
use bevy::prelude::*;
use game_core::{
    armor::Slot,
    armory::{Make, Weapon, FOR_SALE},
    harvest::Area,
    metal::{Metal, Source},
    orb::OrbColor,
    weapon::WeaponKind,
};

fn weapon_icon(make: Make) -> String {
    match make.forged {
        Some((e, _)) => forged_icon(make.kind, e),
        None => make.kind.name_key().replace('.', "_"),
    }
}
/// Name in the player's language; `t` looks a key up.
pub fn name(t: impl Fn(&str) -> String, make: Make) -> String {
    let kind = t(&make.kind.name_key());
    match make.forged {
        None => kind,
        Some((e, m)) => t("smithy.forged_name")
            .replace("{m}", &t(m.name_key()))
            .replace("{e}", &t(e.name_key()))
            .replace("{k}", &kind),
    }
}
fn title(v: &View, w: &Weapon) -> String {
    let mut s = name(|k| v.t(k), w.make);
    if w.plus > 0 {
        s += &format!(" +{}", w.plus);
    }
    if v.g.specialty() == Some(w.make.kind) {
        s += &v.t("smithy.specialty");
    }
    s
}
/// What it is good at, in words and numbers.
fn about(v: &View, w: &Weapon) -> String {
    let make = w.make;
    let mut s = v.t(&format!("{}.note", make.kind.name_key()));
    if let Some((e, more)) = make.boost() {
        s = format!(
            "{} +{:.0}%",
            v.t("smithy.element").replace("{}", &v.t(e.name_key())),
            (more - 1.0) * 100.0
        );
    }
    format!(
        "{s}\n{} {:.0}　{} {:.0}",
        v.t("smithy.attack"),
        w.attack(),
        v.t("smithy.range"),
        make.kind.stats().1
    )
}
/// Name, amount owned and amount needed.
fn need(v: &View, item: &str, n: u32) -> String {
    let have = v.g.inventory.count(item);
    format!("{} {have}/{n}", v.t(&format!("item.{item}")))
}
fn owned(b: &mut ChildSpawnerCommands, v: &View, w: &Weapon) {
    entry(b, v, &weapon_icon(w.make), title(v, w), about(v, w), |r| {
        button(r, &v.t("smithy.equip"), Act::Equip(w.make), ROOF_BLUE)
    });
}

/// The weapon in hand with its strengthening, the others owned, what is sold.
pub fn shop(b: &mut ChildSpawnerCommands, v: &View) {
    let armory = &v.g.armory;
    heading(b, v.t("smithy.in_hand"));
    if let Some(w) = armory.weapon(armory.in_hand) {
        let mut note = about(v, w);
        let cost = armory.next_cost(w.make);
        if let Some((gold, item, n)) = cost {
            note += &format!("\n{} {gold}　{}", v.t("ui.gold"), need(v, item, n));
        }
        entry(
            b,
            v,
            &weapon_icon(w.make),
            title(v, w),
            note,
            |r| match cost {
                None => disabled(r, &v.t("ui.max_level")),
                Some((gold, item, n))
                    if v.g.inventory.gold >= gold && v.g.inventory.count(item) >= n =>
                {
                    button(r, &v.t("smithy.strengthen"), Act::Strengthen(w.make), LEAF)
                }
                Some(_) => disabled(r, &v.t("ui.not_enough")),
            },
        );
        text(b, v.t("smithy.note"), 14.0, INK_SOFT);
    }
    if armory.owned.len() > 1 {
        heading(b, v.t("smithy.owned"));
    }
    for w in armory.owned.iter().filter(|w| w.make != armory.in_hand) {
        owned(b, v, w);
    }
    let on_sale: Vec<_> = FOR_SALE
        .iter()
        .filter(|(kind, _)| armory.weapon(Make::plain(*kind)).is_none())
        .collect();
    if !on_sale.is_empty() {
        heading(b, v.t("smithy.sale"));
    }
    for (kind, price) in on_sale {
        let make = Make::plain(*kind);
        let new = Weapon { make, plus: 0 };
        entry(
            b,
            v,
            &weapon_icon(make),
            title(v, &new),
            about(v, &new),
            |r| {
                let price = v.g.weapon_price(*price);
                let label = format!("{} {price}", v.t("ui.gold"));
                if v.g.inventory.gold >= price {
                    button(r, &label, Act::BuyWeapon(*kind), ROOF_ORANGE);
                } else {
                    disabled(r, &label);
                }
            },
        );
    }
}

/// One of a row of choices that share the width.
fn chip(open: bool, act: Act) -> impl Bundle {
    let color = if open { ROOF_ORANGE } else { PLASTER_DARK };
    let node = Node {
        flex_grow: 1.0,
        flex_basis: px(0),
        min_width: px(1),
        flex_direction: FlexDirection::Column,
        ..default()
    };
    button_bundle(act, color, node)
}
fn line() -> Node {
    Node {
        flex_shrink: 0.0,
        ..row(4.0)
    }
}
fn metals(b: &mut ChildSpawnerCommands, v: &View, element: OrbColor, metal: Metal) {
    b.spawn(line()).with_children(|r| {
        for m in Metal::ALL {
            let ink = if m == metal { Color::WHITE } else { INK };
            r.spawn(chip(m == metal, Act::ForgeTab(element, m)))
                .with_children(|b| {
                    icon(b, v.art, m.ore(), 30.0);
                    // Names may be wider than the padded button on small phones.
                    b.spawn(text_bundle(v.t(m.name_key()), 13.0, ink))
                        .insert(TextLayout {
                            linebreak: LineBreak::NoWrap,
                            ..default()
                        });
                });
        }
    });
}
fn chosen(v: &View) -> (OrbColor, Metal) {
    let (e, m) = v.ui.forge;
    (
        OrbColor::ALL[e % OrbColor::COUNT],
        Metal::ALL[m % Metal::ALL.len()],
    )
}
/// Every material with what is owned and needed, and whether it is enough.
fn needs(v: &View, list: &[(&str, u32)]) -> (String, bool) {
    // Break lines between materials, never inside one.
    let per_line = if v.w < 420.0 { 1 } else { 2 };
    let words: Vec<_> = list.iter().map(|(i, n)| need(v, i, *n)).collect();
    let lines: Vec<_> = words.chunks(per_line).map(|c| c.join("　")).collect();
    let enough = list.iter().all(|(i, n)| v.g.inventory.count(i) >= *n);
    (lines.join("\n"), enough)
}

/// Every kind of weapon in the chosen element and metal, never sold.
pub fn forge(b: &mut ChildSpawnerCommands, v: &View) {
    let (element, metal) = chosen(v);
    b.spawn(line()).with_children(|r| {
        for (i, e) in OrbColor::ALL.into_iter().enumerate() {
            r.spawn(chip(e == element, Act::ForgeTab(e, metal)))
                .with_children(|b| icon(b, v.art, element_icon(i), 32.0));
        }
    });
    metals(b, v, element, metal);
    let found = Area::ALL.iter().find(|a| a.elements().contains(&element));
    let place = found.map_or(String::new(), |a| v.t(&format!("area.{}", a.id())));
    let note = v
        .t("smithy.forge.note")
        .replace("{ore}", &v.t(&format!("item.{}", element.ore())))
        .replace("{place}", &place)
        .replace("{metal}", &v.t(&format!("item.{}", metal.ore())))
        .replace("{chance}", &metal.chance(Source::Rock).to_string());
    text(b, note, 14.0, INK_SOFT);
    for kind in WeaponKind::ALL {
        let make = Make::forged(kind, element, metal);
        if let Some(w) = v.g.armory.weapon(make) {
            if make == v.g.armory.in_hand {
                entry(b, v, &weapon_icon(make), title(v, w), about(v, w), |r| {
                    disabled(r, &v.t("smithy.using"))
                });
            } else {
                owned(b, v, w);
            }
            continue;
        }
        let new = Weapon { make, plus: 0 };
        let (needs, ready) = needs(v, &v.g.armory.materials(kind, element, metal));
        let note = format!("{}\n{needs}", about(v, &new));
        entry(b, v, &weapon_icon(make), title(v, &new), note, |p| {
            if ready {
                button(
                    p,
                    &v.t("smithy.make"),
                    Act::Forge(kind, element, metal),
                    ROOF_ORANGE,
                );
            } else {
                disabled(p, &v.t("ui.not_enough"));
            }
        });
    }
}

pub fn armor_name(t: impl Fn(&str) -> String, slot: Slot, metal: Metal) -> String {
    t("armor.name")
        .replace("{m}", &t(metal.name_key()))
        .replace("{s}", &t(slot.name_key()))
}
/// The four pieces of armour in the chosen metal, next to what is worn.
pub fn armor(b: &mut ChildSpawnerCommands, v: &View) {
    let armor = &v.g.armory.armor;
    let (element, metal) = chosen(v);
    let numbers = |(hp, defense): (f32, f32)| {
        let (life, guard) = (v.t("armor.hp"), v.t("armor.defense"));
        format!("{life} +{hp:.0}　{guard} +{defense:.0}")
    };
    metals(b, v, element, metal);
    text(b, v.t("armor.note"), 14.0, INK_SOFT);
    heading(
        b,
        format!("{}　{}", v.t("armor.total"), numbers(armor.bonus())),
    );
    for slot in Slot::ALL {
        let worn = armor.worn(slot);
        let mut note = numbers(slot.bonus(metal));
        let better = armor.improves(slot, metal);
        let (needs, ready) = needs(v, &slot.materials(metal));
        if better {
            if let Some(old) = worn {
                let now = numbers(slot.bonus(old));
                note += &format!("\n{}{}　{now}", v.t("armor.now"), v.t(old.name_key()));
            }
            note += &format!("\n{needs}");
        }
        let title = armor_name(|k| v.t(k), slot, metal);
        entry(b, v, &armor_icon(slot, metal), title, note, |p| {
            if better && ready {
                let act = Act::ForgeArmor(slot, metal);
                button(p, &v.t("smithy.make"), act, ROOF_ORANGE);
            } else {
                disabled(
                    p,
                    &v.t(match (better, worn == Some(metal)) {
                        (true, _) => "ui.not_enough",
                        (_, true) => "armor.wearing",
                        _ => "armor.have_better",
                    }),
                );
            }
        });
    }
}
