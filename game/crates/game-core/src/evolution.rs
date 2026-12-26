//! Universal merge/evolution tree shared by skills, weapons, items.
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Recipe {
    pub a: String,
    pub b: String,
    pub result: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct EvolutionTree {
    pub recipes: Vec<Recipe>,
    pub discovered: Vec<String>,
}

impl EvolutionTree {
    pub fn lookup(&self, a: &str, b: &str) -> Option<&str> {
        self.recipes
            .iter()
            .find(|r| (r.a == a && r.b == b) || (r.a == b && r.b == a))
            .map(|r| r.result.as_str())
    }
    pub fn merge(&mut self, a: &str, b: &str) -> Option<String> {
        let result = self.lookup(a, b)?.to_string();
        if !self.discovered.contains(&result) {
            self.discovered.push(result.clone());
        }
        Some(result)
    }
    pub fn index(&self) -> HashMap<String, usize> {
        self.recipes
            .iter()
            .enumerate()
            .map(|(i, r)| (r.result.clone(), i))
            .collect()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn merge_order_free() {
        let mut t = EvolutionTree {
            recipes: vec![Recipe {
                a: "cooking".into(),
                b: "heal".into(),
                result: "medicinal_food".into(),
            }],
            discovered: vec![],
        };
        assert_eq!(
            t.merge("heal", "cooking").as_deref(),
            Some("medicinal_food")
        );
        assert_eq!(t.merge("cooking", "fire"), None);
    }
}
