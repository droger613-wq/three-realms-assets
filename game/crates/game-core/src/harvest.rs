//! Harvest runs: a timed field where the player only steers. Weapon and learned
//! skills strike by themselves, mowing grass, gathering and calming monsters.
use crate::{
    battle::{EquippedSkill, Loadout},
    level::Stats,
    metal::{Metal, Source},
    orb::OrbColor,
    rng::Rng,
    skill_catalog::{skill_def, EffectKind},
    skill_tree::BranchBonus,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Half the side of the square field.
pub const ARENA: f32 = 20.0;
pub const RUN_SECONDS: f32 = 120.0;
pub const MAX_POWER: u8 = 5;
const WALK_SPEED: f32 = 5.6;
const MAX_FOES: usize = 50;
const TOUCH_RANGE: f32 = 0.95;
const MAGNET: f32 = 5.0;
const NODE_REGROW: f32 = 45.0;
const SWING_EVERY: f32 = 0.6;
/// Percent of mined rocks that also hold an element's ore.
const ORE_CHANCE: u64 = 30;
const ELITE_EVERY: f32 = 35.0;
fn every() -> f32 {
    ELITE_EVERY
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Area {
    Meadow,
    Woods,
    Quarry,
}
impl Area {
    pub const ALL: [Self; 3] = [Self::Meadow, Self::Woods, Self::Quarry];
    pub fn id(self) -> &'static str {
        match self {
            Self::Meadow => "meadow",
            Self::Woods => "woods",
            Self::Quarry => "quarry",
        }
    }
    /// What this area is rich in.
    pub fn specialty(self) -> &'static str {
        match self {
            Self::Meadow => "herb",
            Self::Woods => "wood",
            Self::Quarry => "ore",
        }
    }
    /// Elements whose ore turns up here.
    pub fn elements(self) -> &'static [OrbColor] {
        match self {
            Self::Meadow => &[OrbColor::Water, OrbColor::Light],
            Self::Woods => &[OrbColor::Wood, OrbColor::Wind],
            Self::Quarry => &[OrbColor::Fire, OrbColor::Earth, OrbColor::Dark],
        }
    }
    pub fn level(self) -> u32 {
        [1, 3, 5][self as usize]
    }
    /// (herbs, trees, rocks) growing here.
    fn growth(self) -> [usize; 3] {
        match self {
            Self::Meadow => [14, 8, 5],
            Self::Woods => [5, 20, 5],
            Self::Quarry => [4, 7, 18],
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Growth {
    Herb,
    Tree,
    Rock,
}
impl Growth {
    pub fn item(self) -> &'static str {
        ["herb", "wood", "ore"][self as usize]
    }
    fn hp(self) -> f32 {
        [12.0, 34.0, 44.0][self as usize]
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Plant {
    pub growth: Growth,
    pub x: f32,
    pub z: f32,
    pub hp: f32,
    regrow: f32,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Tuft {
    pub x: f32,
    pub z: f32,
    pub cut: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Foe {
    pub id: u32,
    pub x: f32,
    pub z: f32,
    pub hp: f32,
    pub speed: f32,
    pub elite: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Drop {
    pub id: u32,
    pub item: String,
    pub x: f32,
    pub z: f32,
}
/// Something struck an area; the client shows it once.
#[derive(Clone, Copy, Debug)]
pub struct Strike {
    /// None: the plain weapon swing.
    pub element: Option<OrbColor>,
    pub x: f32,
    pub z: f32,
    pub radius: f32,
}
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct HarvestReport {
    pub items: BTreeMap<String, u32>,
    pub kills: u32,
    pub grass: u32,
    /// Stayed until the bell instead of being carried home or leaving early.
    pub full_time: bool,
    /// Carried home by companions.
    #[serde(default)]
    pub down: bool,
    /// A new area opened because of this run.
    pub opened: bool,
    /// The road beast left something beside the path.
    #[serde(default)]
    pub gift: bool,
    /// The young dragon picked up a few things as well.
    #[serde(default)]
    pub dragon: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Harvest {
    pub area: Area,
    pub x: f32,
    pub z: f32,
    /// Facing, unit length.
    pub face: (f32, f32),
    pub walking: bool,
    pub hp: f32,
    pub max_hp: f32,
    pub shield: f32,
    pub time_left: f32,
    pub level: u32,
    pub exp: u32,
    /// Elements to pick from; the run waits while this is not empty.
    pub offer: Vec<OrbColor>,
    pub skills: [Option<EquippedSkill>; OrbColor::COUNT],
    /// Run strength of each element's skill; 0 = still asleep.
    pub power: [u8; OrbColor::COUNT],
    cooldown: [f32; OrbColor::COUNT],
    pub casts: [u32; OrbColor::COUNT],
    pub swings: u32,
    swing: f32,
    slow_left: f32,
    buff_left: f32,
    weapon_hit: f32,
    knock: f32,
    /// How far swings reach; 1 = sword.
    pub reach: f32,
    /// Element of a forged weapon, and how much stronger it makes its skills.
    pub boost: Option<(OrbColor, f32)>,
    stats: Stats,
    bonuses: BranchBonus,
    /// Health that comes back with every calmed monster.
    #[serde(default)]
    snack: f32,
    pub plants: Vec<Plant>,
    pub tufts: Vec<Tuft>,
    pub foes: Vec<Foe>,
    pub drops: Vec<Drop>,
    pub report: HarvestReport,
    spawn: f32,
    elite: f32,
    #[serde(default = "every")]
    lookout: f32,
    next_id: u32,
    pub finished: bool,
    /// Things looked for on this run, still to be found.
    #[serde(default)]
    pub errand: Vec<String>,
    #[serde(skip)]
    pub strikes: Vec<Strike>,
}

pub fn exp_for_next(level: u32) -> u32 {
    20 + level * 14
}
fn unit(rng: &mut Rng) -> f32 {
    rng.below(10_000) as f32 / 10_000.0
}
fn dist2(ax: f32, az: f32, bx: f32, bz: f32) -> f32 {
    (ax - bx).powi(2) + (az - bz).powi(2)
}

/// How an element's skill reaches its targets.
struct Shape {
    /// Centred on the player instead of on a target.
    around: bool,
    targets: usize,
    radius: f32,
    every: f32,
    damage: f32,
    /// Pushes monsters away (or pulls them in when negative).
    push: f32,
}
#[rustfmt::skip]
fn shape(e: OrbColor) -> Shape {
    match e {
        OrbColor::Fire => Shape { around: false, targets: 1, radius: 2.4, every: 1.5, damage: 1.3, push: 0.2 },
        OrbColor::Water => Shape { around: false, targets: 1, radius: 2.8, every: 2.2, damage: 1.0, push: 1.6 },
        OrbColor::Light => Shape { around: false, targets: 3, radius: 1.4, every: 1.9, damage: 1.0, push: 0.0 },
        OrbColor::Dark => Shape { around: false, targets: 1, radius: 3.4, every: 2.9, damage: 1.2, push: -1.4 },
        OrbColor::Wood => Shape { around: true, targets: 1, radius: 3.2, every: 2.6, damage: 1.0, push: 0.3 },
        OrbColor::Earth => Shape { around: true, targets: 1, radius: 3.0, every: 3.0, damage: 1.5, push: 2.0 },
        OrbColor::Wind => Shape { around: true, targets: 1, radius: 2.7, every: 1.1, damage: 0.55, push: 0.4 },
    }
}

fn element_ore(area: Area, rng: &mut Rng) -> &'static str {
    let all = area.elements();
    all[rng.below(all.len() as u64) as usize].ore()
}

impl Harvest {
    pub fn new(area: Area, player: &Loadout, rng: &mut Rng) -> Self {
        let mut run = Self {
            area,
            x: 0.0,
            z: 0.0,
            face: (0.0, 1.0),
            walking: false,
            hp: player.stats.max_hp,
            max_hp: player.stats.max_hp,
            shield: if player.rested {
                crate::battle::RESTED_SHIELD
            } else {
                0.0
            },
            time_left: RUN_SECONDS,
            level: 1,
            exp: 0,
            offer: vec![],
            skills: player.skills.clone(),
            power: [0; OrbColor::COUNT],
            cooldown: [0.0; OrbColor::COUNT],
            casts: [0; OrbColor::COUNT],
            swings: 0,
            swing: 0.0,
            slow_left: 0.0,
            buff_left: 0.0,
            knock: 0.18 + 0.3 * player.weapon.stats().2,
            reach: player.weapon.reach(),
            boost: player.boost,
            weapon_hit: player.weapon.stats().0
                * 0.8
                * (1.0 + 0.1 * player.weapon_level.saturating_sub(1) as f32),
            stats: player.stats,
            bonuses: player.bonuses,
            // There are many more of them than in a battle.
            snack: player.form.map_or(0.0, |f| f.snack() * 0.05) * player.stats.max_hp,
            plants: vec![],
            tufts: vec![],
            foes: vec![],
            drops: vec![],
            report: HarvestReport::default(),
            spawn: 0.5,
            elite: ELITE_EVERY,
            lookout: ELITE_EVERY,
            next_id: 0,
            finished: false,
            errand: vec![],
            strikes: vec![],
        };
        run.grow(rng);
        run.make_offer(rng); // the first skill to wake
        run
    }
    /// Big ones are found this often.
    pub fn look_out(&mut self, seconds: f32) {
        self.lookout = seconds;
        self.elite = self.elite.min(seconds);
    }
    fn grow(&mut self, rng: &mut Rng) {
        let kinds = [Growth::Herb, Growth::Tree, Growth::Rock];
        for (growth, n) in kinds.into_iter().zip(self.area.growth()) {
            for _ in 0..n {
                // A few tries for a free spot: never on the player or another plant.
                for _ in 0..20 {
                    let at = |rng: &mut Rng| (unit(rng) * 2.0 - 1.0) * (ARENA - 1.0);
                    let (x, z) = (at(rng), at(rng));
                    let free = self.plants.iter().all(|p| dist2(p.x, p.z, x, z) > 4.0);
                    if free && dist2(0.0, 0.0, x, z) > 9.0 {
                        self.plants.push(Plant {
                            growth,
                            x,
                            z,
                            hp: growth.hp(),
                            regrow: 0.0,
                        });
                        break;
                    }
                }
            }
        }
        let step = 1.7;
        let side = (ARENA * 2.0 / step) as usize;
        for i in 0..side * side {
            let x = (i % side) as f32 * step - ARENA + 0.8 + unit(rng) * 0.9;
            let z = (i / side) as f32 * step - ARENA + 0.8 + unit(rng) * 0.9;
            if self.plants.iter().all(|p| dist2(p.x, p.z, x, z) > 1.0) {
                self.tufts.push(Tuft { x, z, cut: false });
            }
        }
    }
    fn make_offer(&mut self, rng: &mut Rng) {
        let mut pool: Vec<OrbColor> = OrbColor::ALL
            .into_iter()
            .filter(|e| self.skills[*e as usize].is_some())
            .filter(|e| self.power[*e as usize] < MAX_POWER)
            .collect();
        while self.offer.len() < 3 && !pool.is_empty() {
            let i = rng.below(pool.len() as u64) as usize;
            self.offer.push(pool.swap_remove(i));
        }
    }
    /// Wake or strengthen one of the offered skills.
    pub fn choose(&mut self, i: usize) -> bool {
        let Some(e) = self.offer.get(i).copied() else {
            return false;
        };
        self.offer.clear();
        self.power[e as usize] += 1;
        self.cooldown[e as usize] = 0.0;
        true
    }
    /// (dx, dz) is where the player steers; zero stands still.
    pub fn tick(&mut self, dt: f32, dx: f32, dz: f32, rng: &mut Rng) {
        if self.finished || !self.offer.is_empty() {
            return;
        }
        self.time_left -= dt;
        self.walk(dt, dx, dz);
        self.regrow(dt);
        self.spawn_foes(dt, rng);
        self.move_foes(dt);
        self.strike_with_weapon(dt, rng);
        self.cast_skills(dt, rng);
        self.collect(dt);
        self.slow_left = (self.slow_left - dt).max(0.0);
        self.buff_left = (self.buff_left - dt).max(0.0);
        if self.exp >= exp_for_next(self.level) {
            self.exp -= exp_for_next(self.level);
            self.level += 1;
            self.make_offer(rng);
        }
        if self.time_left <= 0.0 || self.hp <= 0.0 {
            self.report.full_time = self.hp > 0.0;
            self.report.down = self.hp <= 0.0;
            self.finish();
        }
    }
    /// Ends the run; everything still lying around comes along.
    pub fn finish(&mut self) {
        for d in std::mem::take(&mut self.drops) {
            *self.report.items.entry(d.item).or_default() += 1;
        }
        self.offer.clear();
        self.finished = true;
    }
    fn walk(&mut self, dt: f32, dx: f32, dz: f32) {
        let len = (dx * dx + dz * dz).sqrt();
        self.walking = len > 0.01;
        if !self.walking {
            return;
        }
        self.face = (dx / len, dz / len);
        let step = WALK_SPEED * dt * len.min(1.0);
        self.x = (self.x + self.face.0 * step).clamp(-ARENA, ARENA);
        self.z = (self.z + self.face.1 * step).clamp(-ARENA, ARENA);
    }
    fn regrow(&mut self, dt: f32) {
        for p in self.plants.iter_mut().filter(|p| p.hp <= 0.0) {
            p.regrow -= dt;
            if p.regrow <= 0.0 {
                p.hp = p.growth.hp();
            }
        }
    }
    fn spawn_foes(&mut self, dt: f32, rng: &mut Rng) {
        self.spawn -= dt;
        self.elite -= dt;
        let gone = (1.0 - self.time_left / RUN_SECONDS).max(0.0);
        let elite = self.elite <= 0.0;
        if !elite && (self.spawn > 0.0 || self.foes.len() >= MAX_FOES) {
            return;
        }
        let depth = self.area.level() as f32;
        let mut hp = (7.0 + depth * 4.0) * (1.0 + gone * 1.6);
        if elite {
            self.elite = self.lookout;
            hp *= 11.0;
        } else {
            self.spawn = 0.75 - gone * 0.5;
        }
        let a = unit(rng) * std::f32::consts::TAU;
        let limit = ARENA + 2.0;
        self.next_id += 1;
        self.foes.push(Foe {
            id: self.next_id,
            x: (self.x + a.cos() * 11.0).clamp(-limit, limit),
            z: (self.z + a.sin() * 11.0).clamp(-limit, limit),
            hp,
            speed: if elite { 2.6 } else { 2.6 + unit(rng) * 1.8 },
            elite,
        });
    }
    fn move_foes(&mut self, dt: f32) {
        let slow = if self.slow_left > 0.0 { 0.45 } else { 1.0 };
        let mut touching = 0.0;
        for f in &mut self.foes {
            let d = dist2(f.x, f.z, self.x, self.z).sqrt();
            if d <= TOUCH_RANGE {
                touching += if f.elite { 2.0 } else { 1.0 };
            } else {
                let step = f.speed * self.bonuses.enemy_speed_mult * slow * dt / d;
                f.x += (self.x - f.x) * step;
                f.z += (self.z - f.z) * step;
            }
        }
        // Keep the crowd from standing inside each other.
        for i in 0..self.foes.len() {
            for j in 0..i {
                let (dx, dz) = (
                    self.foes[i].x - self.foes[j].x,
                    self.foes[i].z - self.foes[j].z,
                );
                let d = (dx * dx + dz * dz).sqrt();
                if d < 1.0 && d > 0.001 {
                    let k = (1.0 - d) / d * (dt * 5.0).min(0.5);
                    self.foes[i].x += dx * k;
                    self.foes[i].z += dz * k;
                    self.foes[j].x -= dx * k;
                    self.foes[j].z -= dz * k;
                }
            }
        }
        let guard = 15.0 / (10.0 + self.stats.defense) * self.bonuses.base_damage_mult;
        let depth = 1.0 + 0.12 * (self.area.level() - 1) as f32;
        let hurt = 5.0 * f32::min(touching, 4.0) * guard * depth * dt;
        let absorbed = hurt.min(self.shield);
        self.shield -= absorbed;
        self.hp -= hurt - absorbed;
    }
    fn attack(&self) -> f32 {
        self.stats.attack / 10.0 * if self.buff_left > 0.0 { 1.4 } else { 1.0 }
    }
    fn strike_with_weapon(&mut self, dt: f32, rng: &mut Rng) {
        self.swing -= dt;
        if self.swing > 0.0 {
            return;
        }
        // Face what is close when standing still.
        if !self.walking {
            if let Some((x, z)) = self.targets(1, 3.0 * self.reach).first().copied() {
                let d = dist2(x, z, self.x, self.z).sqrt();
                if d > 0.05 {
                    self.face = ((x - self.x) / d, (z - self.z) / d);
                }
            }
        }
        self.swing = SWING_EVERY;
        self.swings += 1;
        let (x, z) = (
            self.x + self.face.0 * 0.9 * self.reach,
            self.z + self.face.1 * 0.9 * self.reach,
        );
        let damage = self.weapon_hit * self.attack() * self.bonuses.basic_dps_mult;
        self.hit(
            None,
            x,
            z,
            1.9 * self.reach,
            damage,
            self.knock + self.bonuses.knockback_add,
            rng,
        );
    }
    fn cast_skills(&mut self, dt: f32, rng: &mut Rng) {
        for e in OrbColor::ALL {
            let i = e as usize;
            let run = self.power[i];
            let Some(skill) = self.skills[i].clone().filter(|_| run > 0) else {
                continue;
            };
            self.cooldown[i] -= dt;
            let Some(def) = skill_def(&skill.id).filter(|_| self.cooldown[i] <= 0.0) else {
                continue;
            };
            let s = shape(e);
            let more = (run - 1) as f32;
            let same = match self.boost {
                Some((own, more)) if own == e => more,
                _ => 1.0,
            };
            let grown = same * (1.0 + 0.1 * skill.level.saturating_sub(1) as f32);
            let power = def.power * grown;
            // Every kind of skill mows; stronger ones do it harder.
            let damage = (13.0
                + power
                    * if def.effect == EffectKind::Damage {
                        1.0
                    } else {
                        0.5
                    })
                * s.damage
                * (1.0 + 0.35 * more)
                * self.attack()
                * self.bonuses.skill_damage_mult;
            let radius = s.radius * (1.0 + 0.12 * more) + def.tier as f32 * 0.12;
            let spots = if s.around {
                vec![(self.x, self.z)]
            } else {
                self.targets(s.targets, 9.0)
            };
            if spots.is_empty() {
                continue; // stays ready until something comes near
            }
            self.cooldown[i] = s.every * 0.92f32.powi(run as i32 - 1);
            self.casts[i] += 1;
            for (x, z) in spots {
                self.hit(Some(e), x, z, radius, damage, s.push, rng);
            }
            match def.effect {
                EffectKind::Damage => {}
                EffectKind::Heal => self.hp = (self.hp + 2.0 + power * 0.25).min(self.max_hp),
                EffectKind::Shield => {
                    self.shield = (self.shield + 2.0 + power * 0.3).min(self.max_hp * 0.5)
                }
                EffectKind::Control => self.slow_left = 1.5,
                EffectKind::Buff => self.buff_left = 1.5,
            }
        }
    }
    /// Nearest monsters first, then things to gather.
    fn targets(&self, n: usize, reach: f32) -> Vec<(f32, f32)> {
        let near = |x: f32, z: f32| dist2(x, z, self.x, self.z);
        let foes = self.foes.iter().map(|f| (f.x, f.z, 0.0));
        let plants = self
            .plants
            .iter()
            .filter(|p| p.hp > 0.0)
            .map(|p| (p.x, p.z, 1000.0));
        let mut all: Vec<_> = foes
            .chain(plants)
            .filter(|(x, z, _)| near(*x, *z) <= reach * reach)
            .map(|(x, z, later)| (near(x, z) + later, x, z))
            .collect();
        all.sort_by(|a, b| a.0.total_cmp(&b.0));
        all.into_iter().take(n).map(|(_, x, z)| (x, z)).collect()
    }
    fn hit(
        &mut self,
        element: Option<OrbColor>,
        x: f32,
        z: f32,
        radius: f32,
        damage: f32,
        push: f32,
        rng: &mut Rng,
    ) {
        self.strikes.push(Strike {
            element,
            x,
            z,
            radius,
        });
        let r2 = radius * radius;
        let mut fallen = vec![];
        for t in &mut self.tufts {
            if !t.cut && dist2(t.x, t.z, x, z) <= r2 {
                t.cut = true;
                self.exp += 1;
                self.report.grass += 1;
                if rng.below(100) < 4 {
                    fallen.push(("herb", t.x, t.z));
                }
            }
        }
        for p in &mut self.plants {
            if p.hp > 0.0 && dist2(p.x, p.z, x, z) <= (radius + 0.4).powi(2) {
                p.hp -= damage;
                if p.hp <= 0.0 {
                    p.regrow = NODE_REGROW;
                    self.exp += 3;
                    fallen.push((p.growth.item(), p.x, p.z));
                    if rng.below(100) < 25 {
                        fallen.push((p.growth.item(), p.x + 0.4, p.z + 0.3));
                    }
                    if p.growth == Growth::Rock {
                        if rng.below(100) < ORE_CHANCE {
                            fallen.push((element_ore(self.area, rng), p.x - 0.4, p.z + 0.3));
                        }
                        if let Some(metal) = Metal::find(Source::Rock, rng) {
                            fallen.push((metal.ore(), p.x, p.z - 0.5));
                        }
                    }
                }
            }
        }
        let from = (self.x, self.z);
        for f in &mut self.foes {
            if dist2(f.x, f.z, x, z) > (radius + 0.3).powi(2) {
                continue;
            }
            f.hp -= damage;
            let push = if f.elite { push * 0.3 } else { push };
            // Pushes go away from the player; pulls gather at the centre.
            let (ox, oz) = if push < 0.0 { (x, z) } else { from };
            let d = dist2(f.x, f.z, ox, oz).sqrt();
            if d > 0.3 {
                let k = push.max(-d) / d;
                f.x += (f.x - ox) * k;
                f.z += (f.z - oz) * k;
            }
            if f.hp <= 0.0 {
                self.report.kills += 1;
                self.hp = (self.hp + self.snack).min(self.max_hp);
                self.exp += if f.elite {
                    // Like a chest: always brings the next choice.
                    exp_for_next(self.level)
                } else {
                    2
                };
                if f.elite {
                    let rich = self.area.specialty();
                    let ore = element_ore(self.area, rng);
                    let metal = Metal::find(Source::Elite, rng).map(Metal::ore);
                    let bag = [rich, rich, rich, "meat", "meat", ore];
                    for (i, item) in bag.into_iter().chain(metal).enumerate() {
                        let a = i as f32 * 0.9;
                        fallen.push((item, f.x + a.cos() * 0.8, f.z + a.sin() * 0.8));
                    }
                } else if rng.below(100) < 9 {
                    fallen.push(("meat", f.x, f.z));
                }
            }
        }
        // Whatever is cut down can hold the next thing on the list.
        let mut found: Vec<_> = fallen.iter().map(|f| (f.1, f.2)).collect();
        found.extend(self.foes.iter().filter(|f| f.hp <= 0.0).map(|f| (f.x, f.z)));
        found.truncate(self.errand.len());
        let errand: Vec<_> = self.errand.drain(..found.len()).zip(found).collect();
        self.foes.retain(|f| f.hp > 0.0);
        let fallen = fallen.into_iter().map(|(i, x, z)| (i.to_string(), x, z));
        let errand = errand.into_iter().map(|(i, (x, z))| (i, x + 0.3, z - 0.3));
        for (item, x, z) in fallen.chain(errand) {
            self.next_id += 1;
            self.drops.push(Drop {
                id: self.next_id,
                item,
                x,
                z,
            });
        }
    }
    /// Everything on the list is in the bag, nothing of it is left lying around.
    pub fn errand_done(&self) -> bool {
        let lying = |d: &Drop| crate::story::for_errand(&d.item);
        self.errand.is_empty() && !self.drops.iter().any(lying)
    }
    fn collect(&mut self, dt: f32) {
        let (x, z) = (self.x, self.z);
        for d in &mut self.drops {
            let far = dist2(d.x, d.z, x, z).sqrt();
            if far < MAGNET && far > 0.01 {
                let step = (11.0 * dt / far).min(1.0);
                d.x += (x - d.x) * step;
                d.z += (z - d.z) * step;
            }
        }
        let items = &mut self.report.items;
        self.drops.retain(|d| {
            let here = dist2(d.x, d.z, x, z) < 0.25;
            if here {
                *items.entry(d.item.clone()).or_default() += 1;
            }
            !here
        });
    }
}

#[cfg(test)]
#[path = "harvest_tests.rs"]
mod tests;
