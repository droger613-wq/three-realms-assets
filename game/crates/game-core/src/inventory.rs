//! Item inventory with quality/trait-ready stacks (Phase 1 minimal).
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Inventory {
    pub items: BTreeMap<String, u32>,
    pub gold: u32,
}
impl Inventory {
    pub fn add(&mut self, id: &str, n: u32) {
        *self.items.entry(id.into()).or_default() += n;
    }
    pub fn count(&self, id: &str) -> u32 {
        self.items.get(id).copied().unwrap_or(0)
    }
    pub fn take(&mut self, id: &str, n: u32) -> bool {
        if self.count(id) < n {
            return false;
        }
        let v = self.items.get_mut(id).unwrap();
        *v -= n;
        if *v == 0 {
            self.items.remove(id);
        }
        true
    }
    pub fn total(&self) -> u32 {
        self.items.values().sum()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn add_take() {
        let mut i = Inventory::default();
        i.add("herb", 3);
        assert!(i.take("herb", 2));
        assert_eq!(i.count("herb"), 1);
        assert!(!i.take("herb", 5));
    }
}
