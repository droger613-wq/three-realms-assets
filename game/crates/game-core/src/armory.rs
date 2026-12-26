//! Weapon shop and forge: weapons owned, the one in hand, strengthening them.
//! Any owned weapon may be used at any time; the weapon art specialized in
//! only adds its level while a matching weapon is in hand. Weapons with an
//! element are never sold: they are forged from what the settlement makes.
use crate::{armor::Armor, inventory::Inventory, metal::Metal, orb::OrbColor, weapon::WeaponKind};
use serde::{Deserialize, Serialize};

/// Weapons on sale with their price in gold.
pub const FOR_SALE: [(WeaponKind, u32); 9] = [
    (WeaponKind::Fist, 100),
    (WeaponKind::Dagger, 110),
    (WeaponKind::Shield, 120),
    (WeaponKind::Whip, 140),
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

/// What forging takes: ore of the metal, more for heavier weapons; ore of the
/// element; and ingots and goods from the settlement.
pub fn materials(kind: WeaponKind, element: OrbColor, metal: Metal) -> [(&'static str, u32); 4] {
    let weight = match kind {
        WeaponKind::Fist | WeaponKind::Dagger => 2,
        WeaponKind::Bow | WeaponKind::Staff | WeaponKind::Whip | WeaponKind::Shield => 3,
        WeaponKind::Sword | WeaponKind::Spear => 4,
        WeaponKind::Axe | WeaponKind::Hammer => 5,
    };
    let goods = match element {
        OrbColor::Fire => ("stew", 2),
        OrbColor::Wood => ("wood", 25),
        OrbColor::Water => ("potion", 3),
        OrbColor::Earth => ("ore", 15),
        OrbColor::Light => ("bread", 4),
        OrbColor::Dark => ("meat", 10),
        OrbColor::Wind => ("pumpkin", 8),
    };
    [
        (metal.ore(), weight),
        (element.ore(), 5),
        ("ingot", 2),
        goods,
    ]
}

/// Which weapon: its kind, and what it was forged from unless it was bought.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Make {
    pub kind: WeaponKind,
    pub forged: Option<(OrbColor, Metal)>,
}
impl Make {
    pub const fn plain(kind: WeaponKind) -> Self {
        Self { kind, forged: None }
    }
    pub const fn forged(kind: WeaponKind, element: OrbColor, metal: Metal) -> Self {
        Self {
            kind,
            forged: Some((element, metal)),
        }
    }
    /// Element whose skills it strengthens, and how much.
    pub fn boost(self) -> Option<(OrbColor, f32)> {
        self.forged.map(|(e, m)| (e, m.skill()))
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
        let forged = self.make.forged.map_or(1.0, |(_, m)| m.attack());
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
    #[serde(default)]
    pub armor: Armor,
    /// The smith knows how to forge old blades anew.
    #[serde(default)]
    pub recast: bool,
}
impl Default for Armory {
    fn default() -> Self {
        let make = Make::plain(WeaponKind::Sword);
        Self {
            owned: vec![Weapon { make, plus: 0 }],
            in_hand: make,
            armor: Armor::default(),
            recast: false,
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
        let offer = FOR_SALE.iter().find(|o| o.0 == kind);
        let (_, price) = offer.ok_or(Refusal::Impossible)?;
        self.buy_at(inv, kind, *price)
    }
    /// Buy for another price than the list's.
    pub fn buy_at(
        &mut self,
        inv: &mut Inventory,
        kind: WeaponKind,
        price: u32,
    ) -> Result<(), Refusal> {
        let make = Make::plain(kind);
        if self.weapon(make).is_some() || !FOR_SALE.iter().any(|o| o.0 == kind) {
            return Err(Refusal::Impossible);
        }
        if inv.gold < price {
            return Err(Refusal::Gold);
        }
        inv.gold -= price;
        self.receive(make);
        Ok(())
    }
    /// What forging takes from this smith.
    pub fn materials(
        &self,
        kind: WeaponKind,
        element: OrbColor,
        metal: Metal,
    ) -> [(&'static str, u32); 4] {
        // One who can recast old blades wastes little.
        let less = |n: u32| {
            if self.recast {
                n - n.div_ceil(5).min(n - 1)
            } else {
                n
            }
        };
        materials(kind, element, metal).map(|(item, n)| (item, less(n)))
    }
    /// Forge an elemental weapon and take it in hand.
    pub fn forge(
        &mut self,
        inv: &mut Inventory,
        kind: WeaponKind,
        element: OrbColor,
        metal: Metal,
    ) -> Result<(), Refusal> {
        let make = Make::forged(kind, element, metal);
        if self.weapon(make).is_some() {
            return Err(Refusal::Impossible);
        }
        inv.pay(&self.materials(kind, element, metal))?;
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
        assert_eq!(a.buy(&mut inv, WeaponKind::Sword), Err(Refusal::Impossible));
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
    fn forging_uses_goods_and_no_gold() {
        let (mut a, mut inv) = (Armory::default(), Inventory::default());
        let (sword, dark) = (WeaponKind::Sword, OrbColor::Dark);
        for (item, n) in [("ore_iron", 9), ("ore_dark", 11), ("ingot", 4)] {
            inv.add(item, n);
        }
        let iron = Metal::Iron;
        let before = inv.total();
        assert_eq!(a.forge(&mut inv, sword, dark, iron), Err(Refusal::Material));
        assert_eq!(inv.total(), before, "nothing is lost");
        inv.add("meat", 20);
        assert_eq!(a.forge(&mut inv, sword, dark, iron), Ok(()));
        assert_eq!((inv.count("ore_iron"), inv.count("ore_dark")), (5, 6));
        assert_eq!(a.in_hand, Make::forged(sword, dark, iron));
        assert!(a.weapon(SWORD).is_some(), "the plain sword is kept");
        assert_eq!(a.attack_mult(), iron.attack());
        let again = a.forge(&mut inv, sword, dark, iron);
        assert_eq!(again, Err(Refusal::Impossible));
        // The same weapon in a better metal is another, stronger weapon.
        inv.add("ore_mithril", 4);
        assert_eq!(a.forge(&mut inv, sword, dark, Metal::Mithril), Ok(()));
        assert_eq!((a.owned.len(), a.attack_mult()), (3, 1.35));
        assert_eq!(a.in_hand.boost(), Some((dark, 1.45)));
    }
    #[test]
    fn everything_forging_needs_can_be_found() {
        use crate::{harvest::Area, shop::GOODS};
        for e in OrbColor::ALL {
            assert!(Area::ALL.iter().any(|a| a.elements().contains(&e)));
            for m in Metal::ALL {
                for (item, _) in materials(WeaponKind::Sword, e, m) {
                    assert!(GOODS.iter().any(|g| g.0 == item), "{item}");
                }
            }
        }
    }
}
