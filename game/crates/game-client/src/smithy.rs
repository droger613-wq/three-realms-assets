//! The two smithy tabs of the shop sheet: weapons bought with gold, and
//! elemental weapons forged from what the settlement and the harvest bring in.
use crate::{
    act::Act,
    board::element_icon,
    modals::{entry, heading},
    theme::*,
    ui::View,
};
use bevy::prelude::*;
use game_core::{
    armory::{materials, Make, Weapon, FOR_SALE, SAME_ELEMENT},
    harvest::Area,
    orb::OrbColor,
    weapon::WeaponKind,
};

fn weapon_icon(make: Make) -> String {
    match make.element {
        Some(e) => forged_icon(make.kind, e),
        None => make.kind.name_key().replace('.', "_"),
    }
}
/// Name in the player's language; `t` looks a key up.
pub fn name(t: impl Fn(&str) -> String, make: Make) -> String {
    let kind = t(&make.kind.name_key());
    match make.element {
        None => kind,
        Some(e) => t("smithy.forged_name")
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
    if let Some(e) = make.element {
        s = format!(
            "{} +{:.0}%",
            v.t("smithy.element").replace("{}", &v.t(e.name_key())),
            (SAME_ELEMENT - 1.0) * 100.0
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
                let label = format!("{} {price}", v.t("ui.gold"));
                if v.g.inventory.gold >= *price {
                    button(r, &label, Act::BuyWeapon(*kind), ROOF_ORANGE);
                } else {
                    disabled(r, &label);
                }
            },
        );
    }
}

/// Every kind of weapon in the chosen element, never sold.
pub fn forge(b: &mut ChildSpawnerCommands, v: &View) {
    let element = OrbColor::ALL[v.ui.forge % OrbColor::COUNT];
    b.spawn(Node {
        justify_content: JustifyContent::SpaceBetween,
        flex_shrink: 0.0,
        ..row(4.0)
    })
    .with_children(|r| {
        for (i, e) in OrbColor::ALL.into_iter().enumerate() {
            let color = if e == element {
                ROOF_ORANGE
            } else {
                PLASTER_DARK
            };
            let node = Node {
                flex_grow: 1.0,
                flex_basis: px(0),
                min_width: px(1),
                ..default()
            };
            r.spawn(button_bundle(Act::ForgeTab(e), color, node))
                .with_children(|b| icon(b, v.art, element_icon(i), 32.0));
        }
    });
    let found = Area::ALL.iter().find(|a| a.elements().contains(&element));
    let place = found.map_or(String::new(), |a| v.t(&format!("area.{}", a.id())));
    let note = v
        .t("smithy.forge.note")
        .replace("{ore}", &v.t(&format!("item.{}", element.ore())))
        .replace("{place}", &place);
    text(b, note, 14.0, INK_SOFT);
    for kind in WeaponKind::ALL {
        let make = Make::forged(kind, element);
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
        let needs = materials(kind, element);
        let ready = needs.iter().all(|(i, n)| v.g.inventory.count(i) >= *n);
        let needs = needs.map(|(i, n)| need(v, i, n)).join("　");
        let note = format!("{}\n{needs}", about(v, &new));
        entry(b, v, &weapon_icon(make), title(v, &new), note, |p| {
            if ready {
                button(
                    p,
                    &v.t("smithy.make"),
                    Act::Forge(kind, element),
                    ROOF_ORANGE,
                );
            } else {
                disabled(p, &v.t("ui.not_enough"));
            }
        });
    }
}
