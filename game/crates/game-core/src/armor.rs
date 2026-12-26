//! Armour: four pieces, each forged from one of the four metals. Unlike
//! weapons it has no element; a better metal simply replaces the old piece.
use crate::{armory::Refusal, inventory::Inventory, level::Stats, metal::Metal};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Slot {
    Helm,
    Chest,
    Shoulders,
    Boots,
}
impl Slot {
    pub const ALL: [Self; 4] = [Self::Helm, Self::Chest, Self::Shoulders, Self::Boots];
    pub fn name_key(self) -> &'static str {
        [
            "armor.helm",
            "armor.chest",
            "armor.shoulders",
            "armor.boots",
        ][self as usize]
    }
    /// (max hp, defense) this piece adds.
    pub fn bonus(self, metal: Metal) -> (f32, f32) {
        let (hp, defense) = [(10.0, 2.0), (16.0, 3.0), (4.0, 2.0), (10.0, 1.0)][self as usize];
        let better = [1.0, 1.5, 2.25, 3.0][metal as usize];
        (f32::round(hp * better), f32::round(defense * better))
    }
    pub fn materials(self, metal: Metal) -> [(&'static str, u32); 2] {
        let (ore, ingots) = [(3, 2), (5, 3), (3, 2), (2, 2)][self as usize];
        [(metal.ore(), ore), ("ingot", ingots)]
    }
}

/// What the player wears.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Armor {
    worn: [Option<Metal>; 4],
}
impl Armor {
    pub fn worn(&self, slot: Slot) -> Option<Metal> {
        self.worn[slot as usize]
    }
    /// (max hp, defense) of everything worn.
    pub fn bonus(&self) -> (f32, f32) {
        let pieces = Slot::ALL
            .into_iter()
            .filter_map(|s| Some(s.bonus(self.worn(s)?)));
        pieces.fold((0.0, 0.0), |sum, b| (sum.0 + b.0, sum.1 + b.1))
    }
    pub fn protect(&self, stats: &mut Stats) {
        let (hp, defense) = self.bonus();
        stats.max_hp += hp;
        stats.defense += defense;
    }
    /// Only something better than what is worn is worth forging.
    pub fn improves(&self, slot: Slot, metal: Metal) -> bool {
        self.worn(slot).is_none_or(|m| (m as u8) < metal as u8)
    }
    /// Forge a piece and put it on.
    pub fn forge(&mut self, inv: &mut Inventory, slot: Slot, metal: Metal) -> Result<(), Refusal> {
        if !self.improves(slot, metal) {
            return Err(Refusal::Impossible);
        }
        inv.pay(&slot.materials(metal))?;
        self.worn[slot as usize] = Some(metal);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn better_metal_replaces_worse_and_never_the_other_way() {
        let (mut a, mut inv) = (Armor::default(), Inventory::default());
        let chest = Slot::Chest;
        assert_eq!(
            a.forge(&mut inv, chest, Metal::Iron),
            Err(Refusal::Material)
        );
        for (item, n) in [("ore_iron", 5), ("ore_copper", 5), ("ore_mithril", 5)] {
            inv.add(item, n);
        }
        inv.add("ingot", 6);
        assert_eq!(a.forge(&mut inv, chest, Metal::Iron), Ok(()));
        let copper = a.forge(&mut inv, chest, Metal::Copper);
        assert_eq!(copper, Err(Refusal::Impossible));
        assert_eq!((inv.count("ore_copper"), inv.count("ingot")), (5, 3));
        let iron = a.bonus();
        assert_eq!(a.forge(&mut inv, chest, Metal::Mithril), Ok(()));
        assert!(a.bonus().0 > iron.0 && a.bonus().1 > iron.1);
        assert_eq!(a.bonus(), chest.bonus(Metal::Mithril));
    }
    #[test]
    fn every_piece_gets_better_with_the_metal() {
        for s in Slot::ALL {
            for w in Metal::ALL.windows(2) {
                let (old, new) = (s.bonus(w[0]), s.bonus(w[1]));
                assert!(new.0 > old.0 && new.1 >= old.1, "{s:?} {w:?}");
            }
        }
    }
}
