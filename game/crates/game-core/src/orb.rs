//! Untimed orb-matching board: 6x4 or 6x5, match-3+ clearing.
use crate::rng::Rng;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum OrbColor { Fire, Water, Nature, Light, Dark }

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Board { pub width: usize, pub height: usize, pub cells: Vec<OrbColor> }

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClearResult { pub cleared: Vec<(usize, usize)>, pub counts: [u32; 5] }

impl Board {
    pub fn new(width: usize, height: usize, rng: &mut Rng) -> Self {
        let colors = [OrbColor::Fire, OrbColor::Water, OrbColor::Nature, OrbColor::Light, OrbColor::Dark];
        let cells = (0..width * height).map(|_| colors[rng.below(5) as usize]).collect();
        Self { width, height, cells }
    }
    pub fn get(&self, x: usize, y: usize) -> OrbColor { self.cells[y * self.width + x] }
    /// Find all horizontal/vertical runs of 3+ same color.
    pub fn find_matches(&self) -> Vec<(usize, usize)> {
        let mut hit = vec![false; self.cells.len()];
        for y in 0..self.height { let mut run = 1;
            for x in 1..=self.width {
                if x < self.width && self.get(x, y) == self.get(x - 1, y) { run += 1; }
                else { if run >= 3 { for i in 0..run { hit[y * self.width + x - 1 - i] = true; } } run = 1; }
            } }
        for x in 0..self.width { let mut run = 1;
            for y in 1..=self.height {
                if y < self.height && self.get(x, y) == self.get(x, y - 1) { run += 1; }
                else { if run >= 3 { for i in 0..run { hit[(y - 1 - i) * self.width + x] = true; } } run = 1; }
            } }
        hit.iter().enumerate().filter(|(_, h)| **h)
            .map(|(i, _)| (i % self.width, i / self.width)).collect()
    }
    /// Clear matches, drop orbs down, refill from RNG. Returns per-color counts.
    pub fn resolve(&mut self, rng: &mut Rng) -> ClearResult {
        let cleared = self.find_matches();
        let mut counts = [0u32; 5];
        for &(x, y) in &cleared { counts[self.get(x, y) as usize] += 1; }
        if cleared.is_empty() { return ClearResult::default(); }
        let gone: std::collections::HashSet<_> = cleared.iter().copied().collect();
        let colors = [OrbColor::Fire, OrbColor::Water, OrbColor::Nature, OrbColor::Light, OrbColor::Dark];
        for x in 0..self.width {
            let mut stack: Vec<OrbColor> = (0..self.height).rev()
                .filter(|y| !gone.contains(&(x, *y))).map(|y| self.get(x, y)).collect();
            while stack.len() < self.height { stack.push(colors[rng.below(5) as usize]); }
            for (i, c) in stack.into_iter().enumerate() {
                let y = self.height - 1 - i; self.cells[y * self.width + x] = c;
            }
        }
        ClearResult { cleared, counts }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn match_three_clears() {
        let mut b = Board::new(6, 4, &mut Rng::new(7));
        b.cells[0] = OrbColor::Fire; b.cells[1] = OrbColor::Fire; b.cells[2] = OrbColor::Fire;
        let r = b.resolve(&mut Rng::new(7));
        assert!(r.counts[OrbColor::Fire as usize] >= 3);
        assert_eq!(b.cells.len(), 24);
    }
    #[test] fn board_sizes() {
        assert_eq!(Board::new(6, 5, &mut Rng::new(1)).cells.len(), 30);
    }
}
