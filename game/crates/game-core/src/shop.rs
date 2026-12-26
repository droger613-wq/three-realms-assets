//! First small shop: orders, player pricing, production queue.
use crate::inventory::Inventory;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Order {
    pub id: String,
    pub item: String,
    pub qty: u32,
    pub reward: u32,
    pub done: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Production {
    pub item: String,
    pub input: String,
    pub input_qty: u32,
    pub seconds_left: f32,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Shop {
    pub prices: BTreeMap<String, u32>,
    pub orders: Vec<Order>,
    pub queue: Vec<Production>,
    pub reputation: u32,
}
impl Default for Shop {
    fn default() -> Self {
        Self {
            prices: [
                ("herb".into(), 5),
                ("wood".into(), 3),
                ("ore".into(), 8),
                ("medicinal_food".into(), 30),
                ("potion".into(), 25),
            ]
            .into_iter()
            .collect(),
            orders: vec![
                Order {
                    id: "order_herb".into(),
                    item: "herb".into(),
                    qty: 3,
                    reward: 40,
                    done: false,
                },
                Order {
                    id: "order_food".into(),
                    item: "medicinal_food".into(),
                    qty: 1,
                    reward: 80,
                    done: false,
                },
            ],
            queue: vec![],
            reputation: 0,
        }
    }
}
impl Shop {
    pub fn set_price(&mut self, item: &str, price: u32) {
        self.prices.insert(item.into(), price.max(1));
    }
    pub fn sell(&mut self, inv: &mut Inventory, item: &str, qty: u32) -> u32 {
        let price = self.prices.get(item).copied().unwrap_or(1);
        if inv.take(item, qty) {
            let g = price * qty;
            inv.gold += g;
            g
        } else {
            0
        }
    }
    pub fn fulfill(&mut self, inv: &mut Inventory, order_id: &str) -> bool {
        let Some(o) = self.orders.iter_mut().find(|o| o.id == order_id && !o.done) else {
            return false;
        };
        if inv.take(&o.item.clone(), o.qty) {
            o.done = true;
            inv.gold += o.reward;
            self.reputation += 1;
            true
        } else {
            false
        }
    }
    pub fn enqueue(&mut self, inv: &mut Inventory, item: &str) -> bool {
        let (input, qty, secs) = match item {
            "potion" => ("herb", 2, 5.0),
            "medicinal_food" => ("herb", 1, 8.0),
            _ => return false,
        };
        if inv.take(input, qty) {
            self.queue.push(Production {
                item: item.into(),
                input: input.into(),
                input_qty: qty,
                seconds_left: secs,
            });
            true
        } else {
            false
        }
    }
    pub fn tick(&mut self, inv: &mut Inventory, dt: f32) -> Vec<String> {
        let mut done = vec![];
        for p in &mut self.queue {
            p.seconds_left -= dt;
            if p.seconds_left <= 0.0 {
                done.push(p.item.clone());
            }
        }
        self.queue.retain(|p| p.seconds_left > 0.0);
        for item in &done {
            inv.add(item, 1);
        }
        done
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn order_and_production() {
        let mut s = Shop::default();
        let mut i = Inventory::default();
        i.add("herb", 6);
        assert!(s.enqueue(&mut i, "potion"));
        assert_eq!(s.tick(&mut i, 6.0), vec!["potion"]);
        assert!(s.fulfill(&mut i, "order_herb"));
        assert!(i.gold >= 40);
    }
}
