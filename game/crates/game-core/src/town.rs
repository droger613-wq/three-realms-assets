//! The player's own settlement: build on plots, let residents work, turn
//! harvested material into goods and fill orders for gold and fame.
use crate::{inventory::Inventory, rng::Rng, shop::base_price};
use serde::{Deserialize, Serialize};

pub const PLOTS: usize = 12;
pub const MAX_LEVEL: u8 = 5;
/// Fame needed for settlement level 1, 2, 3...
const FAME: [u32; 5] = [0, 6, 18, 40, 75];
const PLOTS_OPEN: [usize; 5] = [4, 6, 8, 10, PLOTS];
const ORDERS: usize = 3;
const NEXT_ORDER_AFTER: f32 = 20.0;
/// Percent of the customers who come for the goods the settlement is known for.
const KNOWN_FOR: u64 = 45;
/// Pace of the fields under snow, and of work beside a good stove.
const SNOWED_IN: f32 = 0.7;
const STOVE: f32 = 1.2;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Kind {
    House,
    Farm,
    HerbGarden,
    Mill,
    Apothecary,
    Restaurant,
    Smelter,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cost {
    pub gold: u32,
    pub wood: u32,
    pub ore: u32,
}
/// The wall around the settlement.
pub const WALL: Cost = Cost {
    gold: 20,
    wood: 12,
    ore: 6,
};
/// What a workplace makes. Without inputs it never stops until full.
#[derive(Clone, Copy, Debug)]
pub struct Work {
    pub inputs: &'static [(&'static str, u32)],
    pub output: &'static str,
    pub seconds: f32,
}
impl Kind {
    pub const ALL: [Self; 7] = [
        Self::House,
        Self::Farm,
        Self::HerbGarden,
        Self::Mill,
        Self::Apothecary,
        Self::Restaurant,
        Self::Smelter,
    ];
    pub fn id(self) -> &'static str {
        match self {
            Self::House => "house",
            Self::Farm => "farm",
            Self::HerbGarden => "garden",
            Self::Mill => "mill",
            Self::Apothecary => "apothecary",
            Self::Restaurant => "restaurant",
            Self::Smelter => "smelter",
        }
    }
    /// Settlement level that allows building it.
    pub fn unlock(self) -> usize {
        match self {
            Self::House | Self::Farm | Self::HerbGarden => 1,
            Self::Mill | Self::Apothecary => 2,
            Self::Restaurant | Self::Smelter => 3,
        }
    }
    /// Price of reaching `level` (1 = building it).
    pub fn cost(self, level: u8) -> Cost {
        let (gold, wood, ore) = match self {
            Self::House => (80, 15, 0),
            Self::Farm => (50, 10, 0),
            Self::HerbGarden => (60, 10, 4),
            Self::Mill => (150, 25, 10),
            Self::Apothecary => (180, 20, 15),
            Self::Restaurant => (260, 30, 20),
            Self::Smelter => (300, 20, 40),
        };
        let l = level as u32;
        // Upgrades always need some ore as well.
        let ore = ore * l + if l > 1 { 4 * (l - 1) } else { 0 };
        Cost {
            gold: gold * l,
            wood: wood * l,
            ore,
        }
    }
    pub fn work(self) -> Option<Work> {
        let (inputs, output, seconds): (&'static [_], _, _) = match self {
            Self::House => return None,
            Self::Farm => (&[], "pumpkin", 12.0),
            Self::HerbGarden => (&[], "herb", 15.0),
            Self::Mill => (&[("pumpkin", 2)], "bread", 10.0),
            Self::Apothecary => (&[("herb", 2)], "potion", 10.0),
            Self::Restaurant => (&[("meat", 1), ("pumpkin", 1)], "stew", 14.0),
            Self::Smelter => (&[("ore", 2), ("wood", 1)], "ingot", 16.0),
        };
        Some(Work {
            inputs,
            output,
            seconds,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Building {
    pub kind: Kind,
    pub level: u8,
    /// Finished goods waiting to be picked up.
    pub stock: u32,
    /// Paid-for batches still to be made (workplaces with inputs).
    pub jobs: u32,
    /// Seconds spent on the current piece.
    pub progress: f32,
}
impl Building {
    pub fn new(kind: Kind) -> Self {
        Self {
            kind,
            level: 1,
            stock: 0,
            jobs: 0,
            progress: 0.0,
        }
    }
    /// How much can wait here, finished or ordered.
    pub fn cap(&self) -> u32 {
        5 + 5 * self.level as u32
    }
    pub fn seconds(&self) -> f32 {
        self.kind
            .work()
            .map_or(0.0, |w| w.seconds / (1.0 + 0.3 * (self.level - 1) as f32))
    }
    pub fn working(&self) -> bool {
        match self.kind.work() {
            Some(w) if w.inputs.is_empty() => self.stock < self.cap(),
            Some(_) => self.jobs > 0,
            None => false,
        }
    }
    fn tick(&mut self, dt: f32) {
        let seconds = self.seconds();
        if self.working() {
            self.progress += dt;
        }
        while self.working() && self.progress >= seconds {
            self.progress -= seconds;
            self.stock += 1;
            self.jobs = self.jobs.saturating_sub(1);
        }
        if !self.working() {
            self.progress = 0.0;
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TownOrder {
    pub item: String,
    pub qty: u32,
    pub gold: u32,
    pub fame: u32,
    /// Seconds until this customer arrives; 0 = waiting at the counter.
    pub wait: f32,
}

/// Why something cannot be done yet, so the client can say it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    Material,
    NoResident,
    Locked,
    Full,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Town {
    pub plots: Vec<Option<Building>>,
    pub fame: u32,
    pub orders: Vec<TownOrder>,
    /// A fence all around, just to feel safe.
    #[serde(default)]
    pub wall: bool,
    /// The very first pumpkins are twice as many (clean water).
    #[serde(default)]
    pub first_crop: bool,
    /// The road beast pulls the cart: customers pay a little more.
    #[serde(default)]
    pub cart: bool,
    /// Residents who came because of the story, on top of those in houses.
    #[serde(default)]
    pub newcomers: u32,
    /// Known for food (1), tools (2) or medicine (3); 0 = for nothing yet.
    #[serde(default)]
    pub ware: u8,
    /// The road is safe: the next customer comes sooner.
    #[serde(default)]
    pub busy: bool,
    /// Customers pay a little more.
    #[serde(default)]
    pub tips: bool,
    /// Building takes less material.
    #[serde(default)]
    pub thrift: bool,
    /// Fields rest under the snow, unless something grows indoors.
    #[serde(default)]
    pub snow: bool,
    #[serde(default)]
    pub greenhouse: bool,
    /// Every third stew costs nothing.
    #[serde(default)]
    pub pickles: bool,
    #[serde(default)]
    pickled: u32,
    /// Kitchens and workshops are a little quicker.
    #[serde(default)]
    pub stove: bool,
}
impl Default for Town {
    fn default() -> Self {
        let mut plots = vec![None; PLOTS];
        plots[0] = Some(Building::new(Kind::House));
        let first = |item: &str, qty, gold| TownOrder {
            item: item.into(),
            qty,
            gold,
            fame: 1,
            wait: 0.0,
        };
        Self {
            plots,
            fame: 0,
            orders: vec![
                first("herb", 6, 50),
                first("wood", 6, 35),
                first("pumpkin", 3, 40),
            ],
            wall: false,
            first_crop: false,
            cart: false,
            newcomers: 0,
            ware: 0,
            busy: false,
            tips: false,
            thrift: false,
            snow: false,
            greenhouse: false,
            pickles: false,
            pickled: 0,
            stove: false,
        }
    }
}
impl Town {
    /// 1..=5
    pub fn level(&self) -> usize {
        FAME.iter().filter(|f| self.fame >= **f).count()
    }
    /// What building something, or its next level, takes here.
    pub fn price(&self, cost: Cost) -> Cost {
        let less = |n: u32| if self.thrift { n - n / 5 } else { n };
        Cost {
            gold: cost.gold,
            wood: less(cost.wood),
            ore: less(cost.ore),
        }
    }
    /// Everything built so far, every level counted.
    pub(crate) fn standing(&self) -> u32 {
        self.buildings().map(|b| b.level as u32).sum::<u32>() + self.wall as u32
    }
    /// Nothing is left to build or improve for now.
    pub(crate) fn complete(&self) -> bool {
        let done = |p: &Option<Building>| p.as_ref().is_some_and(|b| b.level >= MAX_LEVEL);
        self.wall && self.plots[..self.open_plots()].iter().all(done)
    }
    /// How fast this kind of building works at the moment.
    fn pace(&self, kind: Kind) -> f32 {
        match kind {
            Kind::House => 1.0,
            Kind::Farm | Kind::HerbGarden if self.snow && !self.greenhouse => SNOWED_IN,
            Kind::Farm | Kind::HerbGarden => 1.0,
            _ if self.stove => STOVE,
            _ => 1.0,
        }
    }
    /// Seconds that one piece takes there.
    pub fn seconds(&self, b: &Building) -> f32 {
        b.seconds() / self.pace(b.kind)
    }
    fn pause(&self) -> f32 {
        if self.busy {
            NEXT_ORDER_AFTER * 0.6
        } else {
            NEXT_ORDER_AFTER
        }
    }
    /// Fame that brings the next level, if there is one.
    pub fn next_level_at(&self) -> Option<u32> {
        FAME.get(self.level()).copied()
    }
    pub fn open_plots(&self) -> usize {
        PLOTS_OPEN[self.level() - 1]
    }
    pub fn residents(&self) -> u32 {
        self.buildings()
            .filter(|b| b.kind == Kind::House)
            .map(|b| 2 * b.level as u32)
            .sum::<u32>()
            + self.newcomers
    }
    /// Every workplace employs one resident.
    pub fn workers(&self) -> u32 {
        self.buildings().filter(|b| b.kind != Kind::House).count() as u32
    }
    fn buildings(&self) -> impl Iterator<Item = &Building> {
        self.plots.iter().flatten()
    }
    pub fn can_build(&self, inv: &Inventory, plot: usize, kind: Kind) -> Result<(), Refusal> {
        if plot >= self.open_plots() || self.level() < kind.unlock() {
            Err(Refusal::Locked)
        } else if self.plots[plot].is_some() {
            Err(Refusal::Full)
        } else if kind != Kind::House && self.workers() >= self.residents() {
            Err(Refusal::NoResident)
        } else if !affords(inv, self.price(kind.cost(1))) {
            Err(Refusal::Material)
        } else {
            Ok(())
        }
    }
    pub fn build(&mut self, inv: &mut Inventory, plot: usize, kind: Kind) -> Result<(), Refusal> {
        self.can_build(inv, plot, kind)?;
        pay(inv, self.price(kind.cost(1)));
        self.plots[plot] = Some(Building::new(kind));
        self.fame += 1;
        Ok(())
    }
    /// A building the villagers put up themselves, on the first free plot.
    pub fn gift(&mut self, kind: Kind) {
        let open = self.open_plots();
        if let Some(free) = self.plots[..open].iter_mut().find(|p| p.is_none()) {
            *free = Some(Building::new(kind));
            self.fame += 1;
        }
    }
    pub fn build_wall(&mut self, inv: &mut Inventory) -> Result<(), Refusal> {
        if self.wall {
            return Err(Refusal::Full);
        }
        if !affords(inv, self.price(WALL)) {
            return Err(Refusal::Material);
        }
        pay(inv, self.price(WALL));
        self.wall = true;
        self.fame += 1;
        Ok(())
    }
    pub fn upgrade(&mut self, inv: &mut Inventory, plot: usize) -> Result<(), Refusal> {
        let less = self.clone();
        let b = self.building_mut(plot)?;
        if b.level >= MAX_LEVEL {
            return Err(Refusal::Full);
        }
        let cost = less.price(b.kind.cost(b.level + 1));
        if !affords(inv, cost) {
            return Err(Refusal::Material);
        }
        pay(inv, cost);
        b.level += 1;
        self.fame += 1;
        Ok(())
    }
    /// How many batches could start now.
    pub fn startable(&self, inv: &Inventory, plot: usize) -> u32 {
        let Some(b) = self.plots.get(plot).and_then(|b| b.as_ref()) else {
            return 0;
        };
        let Some(w) = b.kind.work().filter(|w| !w.inputs.is_empty()) else {
            return 0;
        };
        w.inputs
            .iter()
            .map(|(i, n)| inv.count(i) / n)
            .min()
            .unwrap_or(0)
            .min(b.cap().saturating_sub(b.stock + b.jobs))
    }
    /// Hand over material for up to `n` batches; returns how many started.
    pub fn start(&mut self, inv: &mut Inventory, plot: usize, n: u32) -> u32 {
        let n = n.min(self.startable(inv, plot));
        let Ok(b) = self.building_mut(plot) else {
            return 0;
        };
        if let Some(w) = b.kind.work() {
            for (item, each) in w.inputs {
                inv.take(item, each * n);
            }
        }
        b.jobs += n;
        let kind = b.kind;
        if kind == Kind::Restaurant && self.pickles {
            self.pickled += n;
            let free = self.pickled / 3;
            self.pickled %= 3;
            for (item, each) in kind.work().iter().flat_map(|w| w.inputs) {
                inv.add(item, each * free);
            }
        }
        n
    }
    pub fn collect(&mut self, inv: &mut Inventory, plot: usize) -> Option<(&'static str, u32)> {
        let b = self.building_mut(plot).ok()?;
        let item = b.kind.work()?.output;
        let farm = b.kind == Kind::Farm;
        let mut n = std::mem::take(&mut b.stock);
        if n == 0 {
            return None;
        }
        if farm && std::mem::take(&mut self.first_crop) {
            n *= 2;
        }
        inv.add(item, n);
        Some((item, n))
    }
    pub fn collect_all(&mut self, inv: &mut Inventory) -> u32 {
        (0..PLOTS)
            .filter_map(|i| self.collect(inv, i))
            .map(|(_, n)| n)
            .sum()
    }
    pub fn deliver(&mut self, inv: &mut Inventory, i: usize) -> Option<(u32, u32)> {
        let pause = self.pause();
        let o = self.orders.get_mut(i).filter(|o| o.wait <= 0.0)?;
        if !inv.take(&o.item, o.qty) {
            return None;
        }
        let more = 10 + self.cart as u32 + self.tips as u32;
        let gold = o.gold * more / 10;
        inv.gold += gold;
        self.fame += o.fame;
        o.wait = pause;
        o.qty = 0; // the next customer is drawn on arrival
        Some((gold, o.fame))
    }
    /// Turn a customer away; someone else comes a little later.
    pub fn decline(&mut self, i: usize) {
        let pause = self.pause();
        if let Some(o) = self.orders.get_mut(i).filter(|o| o.wait <= 0.0) {
            o.wait = pause;
            o.qty = 0;
        }
    }
    pub fn tick(&mut self, dt: f32, rng: &mut Rng) {
        for i in 0..self.plots.len() {
            let Some(kind) = self.plots[i].as_ref().map(|b| b.kind) else {
                continue;
            };
            let dt = dt * self.pace(kind);
            self.plots[i].iter_mut().for_each(|b| b.tick(dt));
        }
        for i in 0..ORDERS.min(self.orders.len()) {
            if self.orders[i].wait <= 0.0 {
                continue;
            }
            self.orders[i].wait = (self.orders[i].wait - dt).max(0.0);
            if self.orders[i].wait == 0.0 {
                self.orders[i] = self.new_order(rng);
            }
        }
    }
    /// Customers only ask for things that can be had right now.
    fn new_order(&self, rng: &mut Rng) -> TownOrder {
        let raw = ["herb", "wood", "ore", "meat"].map(|i| (i, false));
        let made = self
            .buildings()
            .filter_map(|b| b.kind.work())
            .filter(|w| w.output != "herb")
            .map(|w| (w.output, true));
        let taken = |item: &str| self.orders.iter().any(|o| o.qty > 0 && o.item == item);
        let mut wanted: Vec<_> = raw.into_iter().chain(made).collect();
        wanted.dedup();
        wanted.retain(|(i, _)| !taken(i));
        let known: &[&str] = match self.ware {
            1 => &["stew", "bread", "pumpkin", "meat"],
            2 => &["ingot", "wood", "ore"],
            3 => &["potion", "herb"],
            _ => &[],
        };
        let fits: Vec<_> = wanted
            .iter()
            .copied()
            .filter(|w| known.contains(&w.0))
            .collect();
        // Nothing is rolled for a settlement without a name for something.
        let special = !fits.is_empty() && rng.below(100) < KNOWN_FOR;
        if special {
            wanted = fits;
        }
        let (item, made) = wanted[rng.below(wanted.len() as u64) as usize];
        let level = self.level() as u32;
        let qty = if made { 2 } else { 5 } + rng.below(3 + level as u64) as u32;
        TownOrder {
            item: item.into(),
            qty,
            // Always better than selling the same goods in the shop.
            gold: (base_price(item) * qty * 8 / 5 + 5) * if special { 6 } else { 5 } / 5,
            fame: if made { 2 } else { 1 },
            wait: 0.0,
        }
    }
    fn building_mut(&mut self, plot: usize) -> Result<&mut Building, Refusal> {
        self.plots
            .get_mut(plot)
            .and_then(|b| b.as_mut())
            .ok_or(Refusal::Locked)
    }
}
pub fn affords(inv: &Inventory, c: Cost) -> bool {
    inv.gold >= c.gold && inv.count("wood") >= c.wood && inv.count("ore") >= c.ore
}
fn pay(inv: &mut Inventory, c: Cost) {
    inv.gold -= c.gold;
    inv.take("wood", c.wood);
    inv.take("ore", c.ore);
}

#[cfg(test)]
mod tests {
    use super::*;
    fn rich() -> Inventory {
        let mut i = Inventory {
            gold: 9999,
            ..Default::default()
        };
        for item in ["wood", "ore", "herb", "meat", "pumpkin"] {
            i.add(item, 500);
        }
        i
    }
    #[test]
    fn residents_limit_workplaces() {
        let (mut t, mut inv) = (Town::default(), rich());
        assert_eq!(t.build(&mut inv, 1, Kind::Farm), Ok(()));
        assert_eq!(t.build(&mut inv, 2, Kind::HerbGarden), Ok(()));
        assert_eq!(t.build(&mut inv, 3, Kind::Farm), Err(Refusal::NoResident));
        assert_eq!(t.upgrade(&mut inv, 0), Ok(()));
        assert_eq!(t.build(&mut inv, 3, Kind::Farm), Ok(()));
        assert_eq!(t.build(&mut inv, 3, Kind::House), Err(Refusal::Full));
        assert_eq!(t.build(&mut inv, 11, Kind::House), Err(Refusal::Locked));
    }
    #[test]
    fn farm_fills_up_and_is_collected() {
        let (mut t, mut inv) = (Town::default(), Inventory::default());
        t.plots[1] = Some(Building::new(Kind::Farm));
        t.tick(12.5, &mut Rng::new(1));
        assert_eq!(t.collect(&mut inv, 1), Some(("pumpkin", 1)));
        assert_eq!(t.collect(&mut inv, 1), None);
        t.tick(9999.0, &mut Rng::new(1));
        assert_eq!(t.collect_all(&mut inv), 10);
    }
    #[test]
    fn processing_uses_material_once() {
        let (mut t, mut inv) = (Town::default(), Inventory::default());
        t.plots[1] = Some(Building::new(Kind::Smelter));
        inv.add("ore", 5);
        inv.add("wood", 9);
        assert_eq!(t.startable(&inv, 1), 2);
        assert_eq!(t.start(&mut inv, 1, 99), 2);
        assert_eq!((inv.count("ore"), inv.count("wood")), (1, 7));
        t.tick(999.0, &mut Rng::new(1));
        assert_eq!(t.collect(&mut inv, 1), Some(("ingot", 2)));
        t.tick(999.0, &mut Rng::new(1));
        assert_eq!(t.collect(&mut inv, 1), None);
    }
    #[test]
    fn orders_pay_and_are_replaced() {
        let (mut t, mut inv) = (Town::default(), rich());
        assert_eq!(t.deliver(&mut inv, 0), Some((50, 1)));
        assert_eq!(t.deliver(&mut inv, 0), None);
        t.decline(1);
        t.tick(21.0, &mut Rng::new(3));
        for o in &t.orders {
            assert!(o.wait == 0.0 && o.qty > 0);
            assert!(o.gold > base_price(&o.item) * o.qty);
        }
        let mut items: Vec<_> = t.orders.iter().map(|o| &o.item).collect();
        items.dedup();
        assert_eq!(items.len(), 3, "three different wishes");
    }
    #[test]
    fn making_goods_is_worth_more_than_the_material() {
        for w in Kind::ALL.iter().filter_map(|k| k.work()) {
            let cost: u32 = w.inputs.iter().map(|(i, n)| base_price(i) * n).sum();
            assert!(base_price(w.output) > cost, "{}", w.output);
        }
    }
}
