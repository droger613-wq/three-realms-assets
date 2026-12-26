//! Untimed orb-matching board: 6x5 (30 cells), match-3+ clearing.
//! Seven elements: Fire=red, Wood=green, Water=blue, Earth=yellow,
//! Light=white, Dark=black, Wind=cyan/teal (distinct from wood green).
//! Dead boards (no swap can match) reshuffle.
use crate::rng::Rng;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum OrbColor {
    Fire,
    Wood,
    Water,
    Earth,
    Light,
    Dark,
    Wind,
}

impl OrbColor {
    pub const COUNT: usize = 7;
    pub const ALL: [OrbColor; Self::COUNT] = [
        Self::Fire,
        Self::Wood,
        Self::Water,
        Self::Earth,
        Self::Light,
        Self::Dark,
        Self::Wind,
    ];
    /// i18n key for the element name (display text lives in language files).
    pub fn name_key(&self) -> &'static str {
        match self {
            Self::Fire => "element.fire",
            Self::Wood => "element.wood",
            Self::Water => "element.water",
            Self::Earth => "element.earth",
            Self::Light => "element.light",
            Self::Dark => "element.dark",
            Self::Wind => "element.wind",
        }
    }
    fn random(rng: &mut Rng) -> Self {
        Self::ALL[rng.below(Self::COUNT as u64) as usize]
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Board {
    pub width: usize,
    pub height: usize,
    pub cells: Vec<OrbColor>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClearResult {
    pub cleared: Vec<(usize, usize)>,
    pub counts: [u32; OrbColor::COUNT],
}

impl Board {
    pub const DEFAULT_WIDTH: usize = 6;
    pub const DEFAULT_HEIGHT: usize = 5;
    pub fn new(width: usize, height: usize, rng: &mut Rng) -> Self {
        // Start playable: no pre-made matches, at least one possible move.
        let mut board = Self {
            width,
            height,
            cells: vec![OrbColor::Fire; width * height],
        };
        for _ in 0..200 {
            board.cells = (0..width * height).map(|_| OrbColor::random(rng)).collect();
            if board.find_matches().is_empty() && board.has_possible_move() {
                return board;
            }
        }
        board.plant_move();
        board
    }
    pub fn get(&self, x: usize, y: usize) -> OrbColor {
        self.cells[y * self.width + x]
    }
    /// Find all horizontal/vertical runs of 3+ same color.
    pub fn find_matches(&self) -> Vec<(usize, usize)> {
        let mut hit = vec![false; self.cells.len()];
        for y in 0..self.height {
            let mut run = 1;
            for x in 1..=self.width {
                if x < self.width && self.get(x, y) == self.get(x - 1, y) {
                    run += 1;
                } else {
                    if run >= 3 {
                        for i in 0..run {
                            hit[y * self.width + x - 1 - i] = true;
                        }
                    }
                    run = 1;
                }
            }
        }
        for x in 0..self.width {
            let mut run = 1;
            for y in 1..=self.height {
                if y < self.height && self.get(x, y) == self.get(x, y - 1) {
                    run += 1;
                } else {
                    if run >= 3 {
                        for i in 0..run {
                            hit[(y - 1 - i) * self.width + x] = true;
                        }
                    }
                    run = 1;
                }
            }
        }
        hit.iter()
            .enumerate()
            .filter(|(_, h)| **h)
            .map(|(i, _)| (i % self.width, i / self.width))
            .collect()
    }
    fn idx(&self, x: usize, y: usize) -> usize {
        y * self.width + x
    }
    /// True if some adjacent swap creates a match (or a match already exists).
    pub fn has_possible_move(&self) -> bool {
        if !self.find_matches().is_empty() {
            return true;
        }
        let mut probe = self.clone();
        for y in 0..self.height {
            for x in 0..self.width {
                for (dx, dy) in [(1usize, 0usize), (0, 1)] {
                    let (nx, ny) = (x + dx, y + dy);
                    if nx >= self.width || ny >= self.height {
                        continue;
                    }
                    let (a, b) = (probe.idx(x, y), probe.idx(nx, ny));
                    if probe.cells[a] == probe.cells[b] {
                        continue;
                    }
                    probe.cells.swap(a, b);
                    let ok = !probe.find_matches().is_empty();
                    probe.cells.swap(a, b);
                    if ok {
                        return true;
                    }
                }
            }
        }
        false
    }
    /// Swap adjacent orbs; revert and return false if it makes no match.
    pub fn try_swap(&mut self, x: usize, y: usize, nx: usize, ny: usize) -> bool {
        if nx >= self.width || ny >= self.height || x.abs_diff(nx) + y.abs_diff(ny) != 1 {
            return false;
        }
        let (a, b) = (self.idx(x, y), self.idx(nx, ny));
        self.cells.swap(a, b);
        if self.find_matches().is_empty() {
            self.cells.swap(a, b);
            false
        } else {
            true
        }
    }
    /// Guarantee a possible move: Fire Fire _ / _ _ Fire pattern (swap up).
    fn plant_move(&mut self) {
        if self.width < 3 || self.height < 2 {
            return;
        }
        let w = self.width;
        self.cells[0] = OrbColor::Fire;
        self.cells[1] = OrbColor::Fire;
        self.cells[2] = OrbColor::Water;
        self.cells[w + 2] = OrbColor::Fire;
    }
    /// Reshuffle a dead board until playable. Preserves the orb multiset
    /// when possible; regenerates if the mix can never match (all counts < 3).
    pub fn reshuffle(&mut self, rng: &mut Rng) {
        for _ in 0..200 {
            for i in (1..self.cells.len()).rev() {
                let j = rng.below(i as u64 + 1) as usize;
                self.cells.swap(i, j);
            }
            if self.find_matches().is_empty() && self.has_possible_move() {
                return;
            }
        }
        *self = Self::new(self.width, self.height, rng);
    }
    /// Clear matches, drop orbs down, refill from RNG. Returns per-color counts.
    /// A board left with no possible move is reshuffled automatically.
    pub fn resolve(&mut self, rng: &mut Rng) -> ClearResult {
        let cleared = self.find_matches();
        let mut counts = [0u32; OrbColor::COUNT];
        for &(x, y) in &cleared {
            counts[self.get(x, y) as usize] += 1;
        }
        if cleared.is_empty() {
            if !self.has_possible_move() {
                self.reshuffle(rng);
            }
            return ClearResult::default();
        }
        let gone: std::collections::HashSet<_> = cleared.iter().copied().collect();
        for x in 0..self.width {
            let mut stack: Vec<OrbColor> = (0..self.height)
                .rev()
                .filter(|y| !gone.contains(&(x, *y)))
                .map(|y| self.get(x, y))
                .collect();
            while stack.len() < self.height {
                stack.push(OrbColor::random(rng));
            }
            for (i, c) in stack.into_iter().enumerate() {
                let y = self.height - 1 - i;
                self.cells[y * self.width + x] = c;
            }
        }
        if !self.has_possible_move() {
            self.reshuffle(rng);
        }
        ClearResult { cleared, counts }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn match_three_clears() {
        let mut b = Board::new(6, 4, &mut Rng::new(7));
        b.cells[0] = OrbColor::Fire;
        b.cells[1] = OrbColor::Fire;
        b.cells[2] = OrbColor::Fire;
        let r = b.resolve(&mut Rng::new(7));
        assert!(r.counts[OrbColor::Fire as usize] >= 3);
        assert_eq!(b.cells.len(), 24);
    }
    #[test]
    fn seven_elements() {
        assert_eq!(OrbColor::ALL.len(), 7);
        let keys: Vec<_> = OrbColor::ALL.iter().map(|c| c.name_key()).collect();
        assert_eq!(
            keys,
            [
                "element.fire",
                "element.wood",
                "element.water",
                "element.earth",
                "element.light",
                "element.dark",
                "element.wind"
            ]
        );
        let mut b = Board::new(6, 4, &mut Rng::new(11));
        for (i, c) in OrbColor::ALL.iter().enumerate() {
            b.cells[i] = *c;
        }
        let r = b.resolve(&mut Rng::new(11)); // counts array covers all seven
        assert_eq!(r.counts.len(), 7);
    }
    #[test]
    fn new_board_playable() {
        for seed in 0..50 {
            let b = Board::new(
                Board::DEFAULT_WIDTH,
                Board::DEFAULT_HEIGHT,
                &mut Rng::new(seed),
            );
            assert!(b.find_matches().is_empty(), "seed {seed} starts matched");
            assert!(b.has_possible_move(), "seed {seed} starts dead");
        }
    }
    #[test]
    fn dead_board_reshuffles() {
        // Latin pattern: no matches and no swap can create one.
        let mut b = Board::new(6, 5, &mut Rng::new(1));
        for y in 0..5 {
            for x in 0..6 {
                b.cells[y * 6 + x] = OrbColor::ALL[(x + 2 * y) % 7];
            }
        }
        assert!(b.find_matches().is_empty() && !b.has_possible_move());
        b.reshuffle(&mut Rng::new(5));
        assert!(b.has_possible_move());
        assert!(b.find_matches().is_empty());
    }
    #[test]
    fn resolve_reshuffles_dead_board() {
        let mut b = Board::new(6, 5, &mut Rng::new(1));
        for y in 0..5 {
            for x in 0..6 {
                b.cells[y * 6 + x] = OrbColor::ALL[(x + 2 * y) % 7];
            }
        }
        let r = b.resolve(&mut Rng::new(9));
        assert!(r.cleared.is_empty());
        assert!(b.has_possible_move(), "dead board must auto-reshuffle");
    }
    #[test]
    fn try_swap_rules() {
        let mut b = Board::new(6, 5, &mut Rng::new(1));
        for y in 0..5 {
            for x in 0..6 {
                b.cells[y * 6 + x] = OrbColor::ALL[(x + 2 * y) % 7];
            }
        }
        b.plant_move();
        assert!(b.try_swap(2, 0, 2, 1));
        assert!(!b.find_matches().is_empty());
    }
    #[test]
    fn board_sizes() {
        assert_eq!((Board::DEFAULT_WIDTH, Board::DEFAULT_HEIGHT), (6, 5));
        assert_eq!(Board::new(6, 5, &mut Rng::new(1)).cells.len(), 30);
    }
}
