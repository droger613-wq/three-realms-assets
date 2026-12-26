//! The two smithy tabs of the shop sheet: weapons bought with gold, and
//! elemental weapons forged from what the settlement and the harvest bring in.
use crate::{
    act::Act,
    modals::{entry, heading},
    theme::*,
    ui::View,
};
use bevy::prelude::*;
use game_core::{
    armory::{Make, Weapon, FOR_SALE, RECIPES, SAME_ELEMENT},
    weapon::WeaponKind,
};

fn weapon_icon(make: Make) -> String {
    match (make.element, make.kind) {
        (Some(e), _) => e.name_key().replace("element.", "forged_"),
        // Not modelled yet, so neither sold nor forged.
        (_, WeaponKind::Fist | WeaponKind::Whip | WeaponKind::Dagger) => "smithy".into(),
        (_, kind) => kind.name_key().replace('.', "_"),
    }
}
fn name(v: &View, make: Make, plus: u8) -> String {
    let mut s = v.t(&make.name_key());
    if plus > 0 {
        s += &format!(" +{plus}");
    }
    if v.g.specialty() == Some(make.kind) {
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
    let title = name(v, w.make, w.plus);
    entry(b, v, &weapon_icon(w.make), title, about(v, w), |r| {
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
        let title = name(v, w.make, w.plus);
        entry(b, v, &weapon_icon(w.make), title, note, |r| match cost {
            None => disabled(r, &v.t("ui.max_level")),
            Some((gold, item, n))
                if v.g.inventory.gold >= gold && v.g.inventory.count(item) >= n =>
            {
                button(r, &v.t("smithy.strengthen"), Act::Strengthen(w.make), LEAF)
            }
            Some(_) => disabled(r, &v.t("ui.not_enough")),
        });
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
        .map(|(kind, price)| (Make::plain(*kind), *price))
        .filter(|(make, _)| armory.weapon(*make).is_none())
        .collect();
    if !on_sale.is_empty() {
        heading(b, v.t("smithy.sale"));
    }
    for (make, price) in on_sale {
        let title = name(v, make, 0);
        entry(
            b,
            v,
            &weapon_icon(make),
            title,
            about(v, &Weapon { make, plus: 0 }),
            |r| {
                let label = format!("{} {price}", v.t("ui.gold"));
                if v.g.inventory.gold >= price {
                    button(r, &label, Act::BuyWeapon(make.kind), ROOF_ORANGE);
                } else {
                    disabled(r, &label);
                }
            },
        );
    }
}

/// One weapon for each element, never sold.
pub fn forge(b: &mut ChildSpawnerCommands, v: &View) {
    text(b, v.t("smithy.forge.note"), 14.0, INK_SOFT);
    for r in &RECIPES {
        let make = Make {
            kind: r.kind,
            element: Some(r.element),
        };
        if let Some(w) = v.g.armory.weapon(make) {
            if make == v.g.armory.in_hand {
                let title = name(v, make, w.plus);
                entry(b, v, &weapon_icon(make), title, about(v, w), |r| {
                    disabled(r, &v.t("smithy.using"))
                });
            } else {
                owned(b, v, w);
            }
            continue;
        }
        let needs: Vec<_> = r.materials.iter().map(|(i, n)| need(v, i, *n)).collect();
        let note = format!(
            "{}\n{}",
            about(v, &Weapon { make, plus: 0 }),
            needs.join("　")
        );
        let ready = |(i, n): &(&str, u32)| v.g.inventory.count(i) >= *n;
        let ready = r.materials.iter().all(ready);
        entry(b, v, &weapon_icon(make), name(v, make, 0), note, |p| {
            if ready {
                button(p, &v.t("smithy.make"), Act::Forge(r.element), ROOF_ORANGE);
            } else {
                disabled(p, &v.t("ui.not_enough"));
            }
        });
    }
}
