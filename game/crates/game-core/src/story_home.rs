//! The settlement in the story: who stands around there, and what Fio's favour
//! is worth in the smithy.
use super::{Side, Story};
use crate::{
    armory::{Refusal, FOR_SALE},
    state::GameState,
    weapon::WeaponKind,
    world::Npc,
};

/// Percent off the next weapon after the taxman stayed for soup.
const FIO_DISCOUNT: u32 = 20;

impl Story {
    /// Those who stand in the settlement, in its own coordinates.
    pub fn town_guests(&self) -> Vec<Npc> {
        match self.side() {
            Side::Human => {}
            Side::Beast => return self.nest_guests(),
            Side::God => return self.yard_guests(),
        }
        let mut out = vec![];
        let mut add = |id, x, z| out.push(Npc::new(id, x, z));
        if self.gathered_at_home() {
            add("baru", -1.3, 0.1);
            add("lika", -2.5, 0.2);
            add("villager", 1.3, 0.1);
            if !self.reached("build") || self.reached("pole") {
                add("chief", 2.5, 0.2);
                add("fio", 3.8, 0.1);
            } else if self.step != "build" {
                add("taxman", 2.6, 0.2);
                add("ryan", 3.9, 0.1);
            }
        }
        if self.town_open() && self.picks.contains_key("beast") {
            let (x, z) = if self.picked("beast", 0) {
                (-9.4, 6.0)
            } else {
                (9.6, 0.4)
            };
            // Set free, it only comes to watch the flag go up.
            if !self.picked("beast", 1) || self.step == "home" {
                add("beast", x, z);
            }
        }
        if self.town_open() && self.picked("water", 1) {
            add("slime0", -9.6, 0.2);
            add("slime1", -9.0, 1.2);
        }
        if self.lives_here() {
            add(self.lodger(), 9.4, 6.2);
        }
        out.extend(self.town_winter());
        out
    }
}
impl GameState {
    pub fn buy_weapon(&mut self, kind: WeaponKind) -> Result<(), Refusal> {
        let list = FOR_SALE.iter().find(|o| o.0 == kind);
        let price = self.weapon_price(list.map_or(0, |o| o.1));
        self.armory.buy_at(&mut self.inventory, kind, price)?;
        self.story.discount = false;
        Ok(())
    }
    /// List price of a weapon with Fio's favour taken off.
    pub fn weapon_price(&self, list: u32) -> u32 {
        if self.story.discount {
            list * (100 - FIO_DISCOUNT) / 100
        } else {
            list
        }
    }
}
