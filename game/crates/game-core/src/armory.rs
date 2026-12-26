//! Weapon shop and forge: weapons owned, the one in hand, strengthening them.
//! Any owned weapon may be used at any time; the weapon art specialized in
//! only adds its level while a matching weapon is in hand. Weapons with an
//! element are never sold: they are forged from what the settlement makes.
use crate::{inventory::Inventory, orb::OrbColor, weapon::WeaponKind};
use serde::{Deserialize, Serialize};

/// Weapons on sale with their price in gold.
pub const FOR_SALE: [(WeaponKind, u32); 6] = [
    (WeaponKind::Shield, 120),
    (WeaponKind::Bow, 160),
    (WeaponKind::Spear, 180),
    (WeaponKind::Staff, 200),
    (WeaponKind::Axe, 240),
    (WeaponKind::Hammer, 260),
];
/// Gold, material and amount for each strengthening: ore first, ingots later.
pub const STRENGTHEN: [(u32, &str, u32); 5] = [
    (40, "ore", 4),
    (80, "ore", 8),
    (140, "ingot", 2),
    (220, "ingot", 4),
    (320, "ingot", 6),
];
/// Attack gained per strengthening.
const PLUS_ATTACK: f32 = 0.08;
/// Attack of a forged weapon compared with the one on sale.
pub const FORGED_ATTACK: f32 = 1.2;
/// Strength of skills that share the element of the weapon in hand.
pub const SAME_ELEMENT: f32 = 1.3;

pub struct Recipe {
    pub element: OrbColor,
    pub kind: WeaponKind,
    pub materials: &'static [(&'static str, u32)],
}
const fn recipe(
    element: OrbColor,
    kind: WeaponKind,
    materials: &'static [(&'static str, u32)],
) -> Recipe {
    Recipe {
        element,
        kind,
        materials,
    }
}
/// One weapon for each element. All need ingots, so a smelter comes first.
#[rustfmt::skip]
pub const RECIPES: [Recipe; OrbColor::COUNT] = [
    recipe(OrbColor::Fire, WeaponKind::Hammer, &[("ingot", 6), ("stew", 3)]),
    recipe(OrbColor::Wood, WeaponKind::Staff, &[("ingot", 3), ("wood", 40), ("herb", 15)]),
    recipe(OrbColor::Water, WeaponKind::Spear, &[("ingot", 4), ("potion", 5)]),
    recipe(OrbColor::Earth, WeaponKind::Shield, &[("ingot", 5), ("ore", 30)]),
    recipe(OrbColor::Light, WeaponKind::Bow, &[("ingot", 4), ("bread", 6), ("potion", 2)]),
    recipe(OrbColor::Dark, WeaponKind::Sword, &[("ingot", 6), ("meat", 12)]),
    recipe(OrbColor::Wind, WeaponKind::Axe, &[("ingot", 4), ("wood", 25), ("pumpkin", 10)]),
];

/// Which weapon: its kind, and its element if it was forged.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Make {
    pub kind: WeaponKind,
    pub element: Option<OrbColor>,
}
impl Make {
    pub const fn plain(kind: WeaponKind) -> Self {
        Self {
            kind,
            element: None,
        }
    }
    pub fn name_key(self) -> String {
        match self.element {
            None => self.kind.name_key(),
            Some(e) => e.name_key().replace("element.", "forged."),
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Weapon {
    pub make: Make,
    /// Times strengthened.
    pub plus: u8,
}
impl Weapon {
    /// Attack multiplier over a plain weapon of the same kind.
    fn mult(&self) -> f32 {
        let forged = self.make.element.map_or(1.0, |_| FORGED_ATTACK);
        forged * (1.0 + PLUS_ATTACK * self.plus as f32)
    }
    pub fn attack(&self) -> f32 {
        self.make.kind.stats().0 * self.mult()
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Armory {
    pub owned: Vec<Weapon>,
    pub in_hand: Make,
}
impl Default for Armory {
    fn default() -> Self {
        let make = Make::plain(WeaponKind::Sword);
        Self {
            owned: vec![Weapon { make, plus: 0 }],
            in_hand: make,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    Gold,
    Material,
    /// Already owned, not owned, or as strong as it gets.
    Impossible,
}

impl Armory {
    pub fn weapon(&self, make: Make) -> Option<&Weapon> {
        self.owned.iter().find(|w| w.make == make)
    }
    /// Attack multiplier of the weapon in hand over a plain one of its kind.
    pub fn attack_mult(&self) -> f32 {
        self.weapon(self.in_hand).map_or(1.0, Weapon::mult)
    }
    /// What the next strengthening costs; None at the maximum.
    pub fn next_cost(&self, make: Make) -> Option<(u32, &'static str, u32)> {
        STRENGTHEN.get(self.weapon(make)?.plus as usize).copied()
    }
    /// Get a weapon and take it in hand.
    fn receive(&mut self, make: Make) {
        self.owned.push(Weapon { make, plus: 0 });
        self.in_hand = make;
    }
    /// Take a weapon of this kind in hand, a new one if there is none.
    pub fn receive_kind(&mut self, kind: WeaponKind) {
        if self.in_hand.kind == kind {
            return;
        }
        match self.owned.iter().find(|w| w.make.kind == kind) {
            Some(w) => self.in_hand = w.make,
            None => self.receive(Make::plain(kind)),
        }
    }
    /// Take an owned weapon in hand.
    pub fn equip(&mut self, make: Make) -> bool {
        let owned = self.weapon(make).is_some();
        if owned {
            self.in_hand = make;
        }
        owned
    }
    /// Buy a weapon and take it in hand.
    pub fn buy(&mut self, inv: &mut Inventory, kind: WeaponKind) -> Result<(), Refusal> {
        let make = Make::plain(kind);
        let offer = FOR_SALE.iter().find(|o| o.0 == kind);
        let Some((_, price)) = offer.filter(|_| self.weapon(make).is_none()) else {
            return Err(Refusal::Impossible);
        };
        if inv.gold < *price {
            return Err(Refusal::Gold);
        }
        inv.gold -= price;
        self.receive(make);
        Ok(())
    }
    /// Forge the weapon of an element and take it in hand.
    pub fn forge(&mut self, inv: &mut Inventory, element: OrbColor) -> Result<(), Refusal> {
        let r = &RECIPES[element as usize];
        let make = Make {
            kind: r.kind,
            element: Some(element),
        };
        if self.weapon(make).is_some() {
            return Err(Refusal::Impossible);
        }
        if r.materials.iter().any(|(item, n)| inv.count(item) < *n) {
            return Err(Refusal::Material);
        }
        for (item, n) in r.materials {
            inv.take(item, *n);
        }
        self.receive(make);
        Ok(())
    }
    pub fn strengthen(&mut self, inv: &mut Inventory, make: Make) -> Result<(), Refusal> {
        let (gold, item, n) = self.next_cost(make).ok_or(Refusal::Impossible)?;
        if inv.gold < gold {
            return Err(Refusal::Gold);
        }
        if !inv.take(item, n) {
            return Err(Refusal::Material);
        }
        inv.gold -= gold;
        if let Some(w) = self.owned.iter_mut().find(|w| w.make == make) {
            w.plus += 1;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const SWORD: Make = Make::plain(WeaponKind::Sword);

    #[test]
    fn buying_takes_the_price_once() {
        let (mut a, mut inv) = (Armory::default(), Inventory::default());
        inv.gold = 200;
        assert_eq!(a.buy(&mut inv, WeaponKind::Axe), Err(Refusal::Gold));
        assert_eq!(a.buy(&mut inv, WeaponKind::Bow), Ok(()));
        assert_eq!((inv.gold, a.in_hand.kind), (40, WeaponKind::Bow));
        assert_eq!(a.buy(&mut inv, WeaponKind::Bow), Err(Refusal::Impossible));
        assert_eq!(a.buy(&mut inv, WeaponKind::Whip), Err(Refusal::Impossible));
        assert!(a.equip(SWORD) && !a.equip(Make::plain(WeaponKind::Axe)));
        assert_eq!(a.in_hand, SWORD);
    }
    #[test]
    fn strengthening_needs_gold_and_material_and_ends() {
        let (mut a, mut inv) = (Armory::default(), Inventory::default());
        inv.gold = 40;
        assert_eq!(a.strengthen(&mut inv, SWORD), Err(Refusal::Material));
        assert_eq!(inv.gold, 40, "nothing is lost when material is missing");
        inv.add("ore", 4);
        assert_eq!(a.strengthen(&mut inv, SWORD), Ok(()));
        assert_eq!((inv.gold, inv.count("ore")), (0, 0));
        assert_eq!(a.strengthen(&mut inv, SWORD), Err(Refusal::Gold));
        inv.gold = 9999;
        inv.add("ore", 99);
        inv.add("ingot", 99);
        while a.strengthen(&mut inv, SWORD).is_ok() {}
        assert_eq!(a.weapon(SWORD).unwrap().plus as usize, STRENGTHEN.len());
        assert!((a.attack_mult() - 1.4).abs() < 1e-5);
        a.receive_kind(WeaponKind::Whip);
        assert_eq!(a.attack_mult(), 1.0, "each weapon has its own strength");
    }
    #[test]
    fn forging_uses_settlement_goods_and_no_gold() {
        let (mut a, mut inv) = (Armory::default(), Inventory::default());
        inv.add("ingot", 6);
        let dark = OrbColor::Dark;
        assert_eq!(a.forge(&mut inv, dark), Err(Refusal::Material));
        assert_eq!(inv.count("ingot"), 6, "nothing is lost");
        inv.add("meat", 13);
        assert_eq!(a.forge(&mut inv, dark), Ok(()));
        assert_eq!((inv.count("ingot"), inv.count("meat")), (0, 1));
        assert_eq!(a.in_hand.element, Some(dark));
        assert!(a.weapon(SWORD).is_some(), "the plain sword is kept");
        assert_eq!(a.attack_mult(), FORGED_ATTACK);
        inv.add("ingot", 6);
        inv.add("meat", 13);
        assert_eq!(a.forge(&mut inv, dark), Err(Refusal::Impossible));
    }
    #[test]
    fn every_recipe_can_be_gathered_or_made() {
        for (i, r) in RECIPES.iter().enumerate() {
            assert_eq!(r.element as usize, i);
            for (item, _) in r.materials {
                assert!(crate::shop::GOODS.iter().any(|g| g.0 == *item), "{item}");
            }
        }
    }
}
