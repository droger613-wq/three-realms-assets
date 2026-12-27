//! Untimed orb-matching board: 6x5 (30 cells), match-3+ clearing.
//! Seven elements: Fire=red, Wood=green, Water=blue, Earth=yellow,
//! Light=white, Dark=black, Wind=cyan/teal (distinct from wood green).
//! New boards always start with an easy match.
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
    pub fn id(&self) -> &'static str {
        self.name_key().trim_start_matches("element.")
    }
    /// Ore that carries this element, found on harvest runs.
    pub fn ore(&self) -> &'static str {
        match self {
            Self::Fire => "ore_fire",
            Self::Wood => "ore_wood",
            Self::Water => "ore_water",
            Self::Earth => "ore_earth",
            Self::Light => "ore_light",
            Self::Dark => "ore_dark",
            Self::Wind => "ore_wind",
        }
    }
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
    /// Random orb among the first `colors` elements.
    fn random(rng: &mut Rng, colors: usize) -> Self {
        Self::ALL[rng.below(colors.clamp(3, Self::COUNT) as u64) as usize]
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Board {
    pub width: usize,
    pub height: usize,
    pub cells: Vec<OrbColor>,
    /// How many elements appear (early battles use fewer so runs are easy to line up).
    #[serde(default = "all_colors")]
    pub colors: usize,
    /// Orbs that have forgotten their colour, by cell; empty if there are none.
    #[serde(default)]
    blank: Vec<bool>,
}

fn all_colors() -> usize {
    OrbColor::COUNT
}

/// What one clearing pass (or a whole drag) removed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ChainResult {
    pub counts: [u32; OrbColor::COUNT],
    /// Separate groups cleared.
    pub combos: u32,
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
        Self::with_colors(width, height, OrbColor::COUNT, rng)
    }
    pub fn with_colors(width: usize, height: usize, colors: usize, rng: &mut Rng) -> Self {
        // Start playable: no pre-made matches, at least one possible move.
        let mut board = Self {
            width,
            height,
            cells: vec![OrbColor::Fire; width * height],
            colors,
            blank: vec![],
        };
        for _ in 0..200 {
            board.cells = (0..width * height)
                .map(|_| OrbColor::random(rng, colors))
                .collect();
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
    /// This orb has forgotten its colour and matches nothing.
    pub fn is_blank(&self, cell: usize) -> bool {
        self.blank.get(cell).copied().unwrap_or(false)
    }
    pub fn blanks(&self) -> usize {
        self.blank.iter().filter(|b| **b).count()
    }
    /// Takes the colour of a few orbs, wherever they are.
    pub fn forget(&mut self, count: usize, rng: &mut Rng) {
        let mut known: Vec<_> = (0..self.cells.len())
            .filter(|i| !self.is_blank(*i))
            .collect();
        self.blank.resize(self.cells.len(), false);
        for _ in 0..count.min(known.len()) {
            let i = known.swap_remove(rng.below(known.len() as u64) as usize);
            self.blank[i] = true;
        }
    }
    /// Orbs beside those that go remember what they were.
    fn remind(&mut self, cleared: &[(usize, usize)]) {
        if self.blanks() == 0 {
            return;
        }
        for &(x, y) in cleared {
            let near = [
                (x + 1, y),
                (x.wrapping_sub(1), y),
                (x, y + 1),
                (x, y.wrapping_sub(1)),
            ];
            for (x, y) in near {
                if x < self.width && y < self.height {
                    let i = self.idx(x, y);
                    self.blank[i] = false;
                }
            }
        }
    }
    fn alike(&self, a: usize, b: usize) -> bool {
        self.cells[a] == self.cells[b] && !self.is_blank(a) && !self.is_blank(b)
    }
    /// Find all horizontal/vertical runs of 3+ same color.
    pub fn find_matches(&self) -> Vec<(usize, usize)> {
        let mut hit = vec![false; self.cells.len()];
        for y in 0..self.height {
            let mut run = 1;
            for x in 1..=self.width {
                if x < self.width && self.alike(self.idx(x, y), self.idx(x - 1, y)) {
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
                if y < self.height && self.alike(self.idx(x, y), self.idx(x, y - 1)) {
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
    /// Free drag: the held orb trades places with a neighbour. No match needed;
    /// clearing waits until the player lets go (`resolve_pass`).
    pub fn drag_step(&mut self, from: usize, to: usize) -> bool {
        if from >= self.cells.len() || to >= self.cells.len() {
            return false;
        }
        let (x, y) = (from % self.width, from / self.width);
        let (nx, ny) = (to % self.width, to / self.width);
        if x.abs_diff(nx) + y.abs_diff(ny) != 1 {
            return false;
        }
        self.cells.swap(from, to);
        if !self.blank.is_empty() {
            self.blank.swap(from, to);
        }
        true
    }
    /// Drag the held orb towards `target` one neighbour at a time, so a fast
    /// finger that skips cells still moves it. Returns its final cell.
    pub fn drag_towards(&mut self, mut held: usize, target: usize) -> usize {
        if held >= self.cells.len() || target >= self.cells.len() {
            return held;
        }
        while held != target {
            let next = self.step_towards(held, target);
            if next == held {
                break;
            }
            held = next;
        }
        held
    }
    /// One neighbour step of `drag_towards`; returns the orb's new cell.
    pub fn step_towards(&mut self, held: usize, target: usize) -> usize {
        if held == target || held >= self.cells.len() || target >= self.cells.len() {
            return held;
        }
        {
            let (x, y) = (held % self.width, held / self.width);
            let (tx, ty) = (target % self.width, target / self.width);
            let next = if x.abs_diff(tx) >= y.abs_diff(ty) {
                if tx > x {
                    held + 1
                } else {
                    held - 1
                }
            } else if ty > y {
                held + self.width
            } else {
                held - self.width
            };
            if self.drag_step(held, next) {
                next
            } else {
                held
            }
        }
    }
    /// Same-colour connected groups among the matched cells.
    fn count_groups(&self, matched: &[(usize, usize)]) -> u32 {
        let mut left: std::collections::HashSet<(usize, usize)> = matched.iter().copied().collect();
        let mut groups = 0;
        for &start in matched {
            if !left.remove(&start) {
                continue;
            }
            groups += 1;
            let mut stack = vec![start];
            while let Some((x, y)) = stack.pop() {
                let near = [
                    (x + 1, y),
                    (x.wrapping_sub(1), y),
                    (x, y + 1),
                    (x, y.wrapping_sub(1)),
                ];
                for n in near {
                    if left.contains(&n) && self.get(n.0, n.1) == self.get(x, y) {
                        left.remove(&n);
                        stack.push(n);
                    }
                }
            }
        }
        groups
    }
    /// One clearing pass: returns its counts, or None when nothing matches.
    pub fn resolve_pass(&mut self, rng: &mut Rng) -> Option<ChainResult> {
        let combos = self.count_groups(&self.find_matches());
        if combos == 0 {
            return None;
        }
        let counts = self.resolve(rng).counts;
        Some(ChainResult { counts, combos })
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
    /// Clear matches, drop orbs down, refill from RNG. Returns per-color counts.
    /// Never reshuffles: an orb can be dragged anywhere, so three of a kind can
    /// always be lined up (30 cells, 7 colours).
    pub fn resolve(&mut self, rng: &mut Rng) -> ClearResult {
        let cleared = self.find_matches();
        let mut counts = [0u32; OrbColor::COUNT];
        for &(x, y) in &cleared {
            counts[self.get(x, y) as usize] += 1;
        }
        if cleared.is_empty() {
            return ClearResult::default();
        }
        self.remind(&cleared);
        let gone: std::collections::HashSet<_> = cleared.iter().copied().collect();
        for x in 0..self.width {
            let mut stack: Vec<(OrbColor, bool)> = (0..self.height)
                .rev()
                .filter(|y| !gone.contains(&(x, *y)))
                .map(|y| (self.get(x, y), self.is_blank(self.idx(x, y))))
                .collect();
            while stack.len() < self.height {
                stack.push((OrbColor::random(rng, self.colors), false));
            }
            for (i, (c, blank)) in stack.into_iter().enumerate() {
                let cell = (self.height - 1 - i) * self.width + x;
                self.cells[cell] = c;
                if let Some(b) = self.blank.get_mut(cell) {
                    *b = blank;
                }
            }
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
    fn a_blank_orb_matches_nothing_until_a_neighbour_goes() {
        let mut b = Board::new(6, 5, &mut Rng::new(3));
        b.cells = (0..30).map(|i| OrbColor::ALL[(i + i / 6) % 5]).collect();
        b.blank = vec![false; 30];
        for i in [0, 1, 2] {
            b.cells[i] = OrbColor::Fire;
        }
        b.blank[1] = true;
        assert!(!b.find_matches().contains(&(1, 0)));
        // It moves like any other and falls with the rest.
        assert!(b.drag_step(1, 7));
        assert!(b.is_blank(7) && !b.is_blank(1));
        for i in [12, 13, 14] {
            b.cells[i] = OrbColor::Light;
        }
        b.resolve(&mut Rng::new(1));
        assert_eq!(b.blanks(), 0);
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
    fn letting_go_without_a_match_changes_nothing() {
        // No single step can match here; the player's arrangement must survive.
        let mut b = Board::new(6, 5, &mut Rng::new(1));
        for i in 0..30 {
            b.cells[i] = OrbColor::ALL[(i % 6 + 2 * (i / 6)) % 7];
        }
        assert!(!b.has_possible_move());
        let before = b.cells.clone();
        assert!(b.resolve_pass(&mut Rng::new(9)).is_none());
        assert_eq!(b.cells, before);
    }
    #[test]
    fn board_sizes() {
        assert_eq!((Board::DEFAULT_WIDTH, Board::DEFAULT_HEIGHT), (6, 5));
        assert_eq!(Board::new(6, 5, &mut Rng::new(1)).cells.len(), 30);
    }
    #[test]
    fn drag_moves_orb_and_shifts_neighbours() {
        let mut b = Board::new(6, 5, &mut Rng::new(3));
        let before = b.cells.clone();
        assert_eq!(b.drag_towards(0, 14), 14);
        assert_eq!(b.cells[14], before[0]);
        let sorted = |cells: &[OrbColor]| {
            let mut v: Vec<_> = cells.iter().map(|c| *c as usize).collect();
            v.sort();
            v
        };
        assert_eq!(sorted(&b.cells), sorted(&before));
        assert!(!b.drag_step(5, 6), "row ends are not neighbours");
    }
    #[test]
    fn limited_colors_stay_limited() {
        let mut rng = Rng::new(9);
        let mut b = Board::with_colors(6, 5, 4, &mut rng);
        for _ in 0..50 {
            b.drag_towards(0, 29);
            while b.resolve_pass(&mut rng).is_some() {}
            assert!(b.cells.iter().all(|c| (*c as usize) < 4));
            assert!(b.find_matches().is_empty(), "cascades finish");
        }
    }
}
