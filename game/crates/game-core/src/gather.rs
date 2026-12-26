//! Mowing/gathering: auto-attack nodes in range, drops fly to inventory.
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum NodeKind {
    Tree,
    Rock,
    Herb,
    Beast,
}
impl NodeKind {
    pub fn drop_item(&self) -> &'static str {
        match self {
            Self::Tree => "wood",
            Self::Rock => "ore",
            Self::Herb => "herb",
            Self::Beast => "meat",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GatherNode {
    pub id: String,
    pub kind: NodeKind,
    pub x: f32,
    pub z: f32,
    pub hp: i32,
    pub respawn: f32,
}
/// A drop flying from node to player (client animates; core tracks arrival).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FlyingDrop {
    pub item: String,
    pub x: f32,
    pub z: f32,
    pub t: f32,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct GatherField {
    pub nodes: Vec<GatherNode>,
    pub drops: Vec<FlyingDrop>,
}
impl GatherField {
    pub fn starter() -> Self {
        Self {
            drops: vec![],
            nodes: vec![
                node("tree1", NodeKind::Tree, -6.0, -4.0),
                node("tree2", NodeKind::Tree, -7.0, 2.0),
                node("rock1", NodeKind::Rock, 6.0, -5.0),
                node("herb1", NodeKind::Herb, 3.0, 5.0),
                node("herb2", NodeKind::Herb, -3.0, 6.0),
                node("beast1", NodeKind::Beast, 7.0, 4.0),
            ],
        }
    }
    /// Auto-attack nearest node within `range`; returns items arrived this tick.
    pub fn tick(&mut self, px: f32, pz: f32, dt: f32, range: f32, dps: f32) -> Vec<String> {
        for n in &mut self.nodes {
            if n.hp <= 0 {
                n.respawn -= dt;
                if n.respawn <= 0.0 {
                    n.hp = 30;
                }
            }
        }
        if let Some(n) = self
            .nodes
            .iter_mut()
            .filter(|n| n.hp > 0)
            .min_by(|a, b| dist2(a, px, pz).partial_cmp(&dist2(b, px, pz)).unwrap())
        {
            if dist2(n, px, pz) <= range * range {
                n.hp -= (dps * dt).ceil() as i32;
                if n.hp <= 0 {
                    n.respawn = 20.0;
                    self.drops.push(FlyingDrop {
                        item: n.kind.drop_item().into(),
                        x: n.x,
                        z: n.z,
                        t: 0.0,
                    });
                }
            }
        }
        let mut arrived = vec![];
        for d in &mut self.drops {
            d.t += dt * 2.0;
            d.x += (px - d.x) * dt * 4.0;
            d.z += (pz - d.z) * dt * 4.0;
            if d.t >= 1.0 {
                arrived.push(d.item.clone());
            }
        }
        self.drops.retain(|d| d.t < 1.0);
        arrived
    }
}
fn node(id: &str, kind: NodeKind, x: f32, z: f32) -> GatherNode {
    GatherNode {
        id: id.into(),
        kind,
        x,
        z,
        hp: 30,
        respawn: 0.0,
    }
}
fn dist2(n: &GatherNode, px: f32, pz: f32) -> f32 {
    (n.x - px).powi(2) + (n.z - pz).powi(2)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn auto_gather_drop_arrives() {
        let mut f = GatherField::starter();
        let mut got = vec![];
        for _ in 0..200 {
            got.extend(f.tick(-6.0, -4.0, 0.1, 3.0, 20.0));
        }
        assert!(got.contains(&"wood".to_string()));
    }
}
