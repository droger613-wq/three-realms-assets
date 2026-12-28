//! Horizontal lane defense x orb matching against the clock.
//! Enemies advance right-to-left; the weapon sets the basic attack; dragging
//! orbs fills one rune channel per element, and a full channel casts that
//! element's equipped skill. ReleaseMode picks cast-now or store-for-later.
use crate::{
    form::{Form, SECOND_WIND},
    level::Stats,
    orb::{Board, OrbColor},
    rng::Rng,
    rune::{ReleaseMode, RuneChannel},
    skill::Skill,
    skill_catalog::{skill_def, EffectKind},
    skill_tree::BranchBonus,
};
use serde::{Deserialize, Serialize};

pub use crate::weapon::WeaponKind;

/// Orbs needed to fill a channel.
pub const CHANNEL_THRESHOLD: u32 = 5;
/// Battle speed while the player holds an orb: thinking is never punished.
pub const DRAG_TIME_SCALE: f32 = 0.1;
/// Seconds to move an orb around, counted from its first step.
pub const DRAG_SECONDS: f32 = 5.0;
/// Damage every cast deals on top of its skill effect, at attack 10.
const CAST_HIT: f32 = 12.0;
const SPLASH_RANGE: f32 = 2.0;
/// Share of the weapon's dps dealt without matching: buys time, never wins alone.
const BASIC_SHARE: f32 = 0.4;
/// Shield granted to a rested player.
pub const RESTED_SHIELD: f32 = 30.0;

/// An opponent that charges does so this often, this long and this fast.
const CHARGE_EVERY: f32 = 8.0;
const CHARGE_SECONDS: f32 = 1.3;
const CHARGE_SPEED: f32 = 4.0;
/// One that should be asleep takes big steps and nods off in between.
pub const DOZE_AFTER: f32 = 4.0;
const DOZE_SECONDS: f32 = 2.6;
const WIDE_AWAKE: f32 = 2.9;
/// How much more a chain does to one that has stopped to think.
const SEEKING_OPEN: f32 = 1.5;

/// What the ice of the frost king can take. A chain chips off one piece for
/// its first link, two for its second and so on.
pub const ICE: f32 = 12.0;
/// Seconds it is bare once the ice has cracked.
const BARE_SECONDS: f32 = 6.0;
const THROUGH_ICE: f32 = 0.6;
const WITHOUT_ICE: f32 = 1.7;

/// The white shape makes a few orbs forget their colour every so often.
pub const FORGET_FIRST: f32 = 5.0;
const FORGET_EVERY: f32 = 9.0;
const FORGOTTEN_ORBS: usize = 3;
/// More would leave too little to play with.
const MOST_FORGOTTEN: usize = 8;
/// What each further chain adds to the damage.
const CHAIN: f32 = 0.15;
/// What a leaning scale lets through, and a level one that has just moved.
const TILTED: [f32; 3] = [0.7, 0.45, 0.3];
const LEVEL_HIT: f32 = 1.35;

/// Small miracles of the god, each paid for with faith.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wonder {
    /// Health comes back.
    Warm,
    /// Opponents get slower.
    Bright,
    /// Everybody stands still for a moment.
    Calm,
}
impl Wonder {
    pub const ALL: [Self; 3] = [Self::Warm, Self::Bright, Self::Calm];
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Enemy {
    pub id: String,
    pub x: f32,
    pub hp: f32,
    #[serde(default)]
    pub max_hp: f32,
    pub speed: f32,
    pub calmed: bool,
}

/// Skill cast by one element's channel, copied from the player at battle start.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct EquippedSkill {
    pub id: String,
    pub level: u8,
}

/// What the player brings into battle.
#[derive(Clone, Debug)]
pub struct Loadout {
    pub skills: [Option<EquippedSkill>; OrbColor::COUNT],
    pub weapon: WeaponKind,
    /// Element of a forged weapon, and how much stronger it makes its skills.
    pub boost: Option<(OrbColor, f32)>,
    /// Slept, bathed or ate before the fight: starts with a shield.
    pub rested: bool,
    /// Level of the martial art that matches the weapon (0 = none).
    pub weapon_level: u8,
    pub stats: Stats,
    pub bonuses: BranchBonus,
    /// Of the hero in the monster story.
    pub form: Option<Form>,
    /// Share of the health that comes back every second.
    pub mending: f32,
}

/// Size of an encounter, independent of who fights it.
#[derive(Clone, Copy, Debug)]
pub struct EncounterDef {
    pub count: usize,
    pub hp: f32,
    /// The last enemy to arrive can be a tougher leader.
    pub leader_hp: Option<f32>,
    pub source_level: u32,
    pub reward_exp: u32,
    pub boss: bool,
    pub colors: usize,
}
impl EncounterDef {
    /// Chapter 1 teaches with four colours.
    pub const CHAPTER1: Self = Self {
        count: 5,
        hp: 60.0,
        leader_hp: Some(110.0),
        source_level: 3,
        reward_exp: 60,
        boss: false,
        colors: 4,
    };
    /// The first fight of the story: one wolf that is not itself.
    pub const WOLF: Self = Self {
        count: 1,
        hp: 90.0,
        leader_hp: None,
        source_level: 1,
        reward_exp: 20,
        boss: false,
        colors: 4,
    };
    /// A friendly test of strength with a hunter.
    pub const DUEL: Self = Self {
        count: 1,
        hp: 120.0,
        leader_hp: None,
        source_level: 2,
        reward_exp: 30,
        boss: false,
        colors: 4,
    };
    /// Robbers on the road, first in the cloaks of the kingdom and then with
    /// horns on their heads.
    pub const CLOAKS: Self = Self {
        count: 6,
        hp: 78.0,
        leader_hp: None,
        source_level: 5,
        reward_exp: 70,
        boss: false,
        colors: 5,
    };
    pub const HORNS: Self = Self {
        hp: 92.0,
        ..Self::CLOAKS
    };
    /// The big boar of the caravan.
    pub const MOCHI: Self = Self {
        count: 1,
        hp: 720.0,
        leader_hp: None,
        source_level: 7,
        reward_exp: 180,
        boss: false,
        colors: 5,
    };
    /// Wolves that came too close to the black coal.
    pub const EYES: Self = Self {
        count: 6,
        hp: 140.0,
        leader_hp: None,
        source_level: 8,
        reward_exp: 110,
        boss: false,
        colors: 5,
    };
    /// The old tree, half asleep.
    pub const TREE: Self = Self {
        count: 1,
        hp: 1700.0,
        leader_hp: None,
        source_level: 10,
        reward_exp: 260,
        boss: false,
        colors: 5,
    };
    /// Small shadows on the stairs.
    pub const SHADES: Self = Self {
        count: 6,
        hp: 178.0,
        leader_hp: None,
        source_level: 11,
        reward_exp: 150,
        boss: false,
        colors: 5,
    };
    /// The one from the past life, who only wants to go home.
    pub const SHADOW: Self = Self {
        count: 1,
        hp: 5200.0,
        leader_hp: None,
        source_level: 13,
        reward_exp: 340,
        boss: false,
        colors: 5,
    };
    /// Contestants in the city.
    pub const TOURNEY: Self = Self {
        count: 5,
        hp: 230.0,
        leader_hp: Some(360.0),
        source_level: 13,
        reward_exp: 200,
        boss: false,
        colors: 5,
    };
    /// Stone knights: fewer and harder.
    pub const STATUES: Self = Self {
        count: 4,
        hp: 275.0,
        leader_hp: Some(360.0),
        ..Self::TOURNEY
    };
    /// The armour with nobody in it.
    pub const ARMOR: Self = Self {
        count: 1,
        hp: 3800.0,
        leader_hp: None,
        source_level: 15,
        reward_exp: 460,
        boss: false,
        colors: 5,
    };
    /// The guard of the palace makes a show of it.
    pub const GUARDS: Self = Self {
        count: 5,
        hp: 290.0,
        leader_hp: Some(420.0),
        source_level: 15,
        reward_exp: 260,
        boss: false,
        colors: 5,
    };
    /// Drafts in the shape of small shadows.
    pub const CHILLS: Self = Self {
        count: 7,
        hp: 230.0,
        leader_hp: None,
        ..Self::GUARDS
    };
    /// The chair that stood up.
    pub const FROST: Self = Self {
        count: 1,
        hp: 5200.0,
        leader_hp: None,
        source_level: 17,
        reward_exp: 560,
        boss: false,
        colors: 5,
    };
    /// Things that fell from the sky and do not know what they are.
    pub const FORGOTTEN: Self = Self {
        count: 6,
        hp: 300.0,
        leader_hp: None,
        source_level: 17,
        reward_exp: 320,
        boss: false,
        colors: 5,
    };
    /// The white shape that would rather forget.
    pub const BLANK: Self = Self {
        count: 1,
        hp: 8000.0,
        leader_hp: None,
        source_level: 19,
        reward_exp: 680,
        boss: false,
        colors: 5,
    };
    /// Stamps on foot: heavy, slow and never angry.
    pub const STAMPS: Self = Self {
        count: 6,
        hp: 328.0,
        leader_hp: None,
        source_level: 19,
        reward_exp: 380,
        boss: false,
        colors: 5,
    };
    /// The great scale.
    pub const SCALE: Self = Self {
        count: 1,
        hp: 10_500.0,
        leader_hp: None,
        source_level: 21,
        reward_exp: 800,
        boss: false,
        colors: 5,
    };
    pub fn dungeon(floor: u32, level: u32, boss: bool) -> Self {
        let (count, hp) = if boss { (3, 110.0) } else { (4, 45.0) };
        Self {
            count,
            hp: hp + level as f32 * 8.0,
            leader_hp: None,
            source_level: level,
            reward_exp: if boss { 150 } else { 45 },
            boss,
            // One more element per floor until all seven are in play.
            colors: (4 + floor as usize).min(OrbColor::COUNT),
        }
    }
}

/// How the great scale stands: every further hit of the same colour makes it
/// lean more, another colour brings it back.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Tilt {
    last: Option<usize>,
    /// Hits of the same colour after the first one, up to `MOST_TILT`.
    pub lean: u8,
}
pub const MOST_TILT: u8 = 3;
impl Tilt {
    /// A hit of this colour; returns what is left of its damage.
    fn hit(&mut self, element: usize) -> f32 {
        match self.last.replace(element) {
            None => 1.0,
            Some(e) if e == element => {
                self.lean = (self.lean + 1).min(MOST_TILT);
                TILTED[self.lean as usize - 1]
            }
            Some(_) => {
                self.lean = 0;
                LEVEL_HIT
            }
        }
    }
    /// From -1 (left) to 1 (right): each colour has its own side.
    pub fn side(&self) -> f32 {
        let way = if self.last.unwrap_or(0) % 2 == 0 {
            -1.0
        } else {
            1.0
        };
        way * self.lean as f32 / MOST_TILT as f32
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Battle {
    pub board: Board,
    pub channels: Vec<RuneChannel>,
    pub enemies: Vec<Enemy>,
    pub weapon: WeaponKind,
    #[serde(default)]
    pub boost: Option<(OrbColor, f32)>,
    pub base_hp: f32,
    #[serde(default = "default_base_hp")]
    pub base_max_hp: f32,
    /// Absorbs base damage before `base_hp`.
    #[serde(default)]
    pub shield: f32,
    #[serde(default)]
    pub skills: [Option<EquippedSkill>; OrbColor::COUNT],
    #[serde(default = "one")]
    pub attack_mult: f32,
    #[serde(default = "one")]
    pub base_damage_mult: f32,
    #[serde(default = "one")]
    pub basic_mult: f32,
    #[serde(default)]
    pub buff_left: f32,
    #[serde(default = "one")]
    pub buff_mult: f32,
    #[serde(default)]
    pub slow_left: f32,
    /// Feedback for the last drag or release.
    #[serde(default)]
    pub last_combo: u32,
    #[serde(default)]
    pub last_casts: Vec<String>,
    /// Skills cast so far this battle; the newest are at the end of `last_casts`.
    #[serde(default)]
    pub cast_count: usize,
    pub skill_exp: [u32; OrbColor::COUNT],
    /// Shared martial exp pool: any orb clear of any color feeds it;
    /// player later chooses which weapon art to spend it on.
    #[serde(default, alias = "body_exp")]
    pub martial_exp: u32,
    #[serde(default)]
    pub bonuses: BranchBonus,
    /// A skeleton that falls stands up once more.
    #[serde(default)]
    pub second_wind: bool,
    /// Share of the health that comes back with every calmed opponent.
    #[serde(default)]
    pub snack: f32,
    /// Share of the health that comes back every second.
    #[serde(default)]
    pub mending: f32,
    /// Seconds for which nobody moves.
    #[serde(default)]
    pub still_left: f32,
    /// Seconds to move an orb around.
    #[serde(default = "default_drag")]
    pub drag_seconds: f32,
    /// Every chain lights a lamp, and the opponent slows down for it.
    #[serde(default)]
    pub lantern: bool,
    /// Seconds to the next run of an opponent that charges.
    #[serde(default)]
    pub charge: Option<f32>,
    /// Seconds until an opponent nods off; below zero it is dozing.
    #[serde(default)]
    pub doze: Option<f32>,
    /// The opponent stops to look for its orders, and is open while it does.
    #[serde(default)]
    pub seeking: bool,
    /// Ice around the opponent; below zero it has cracked and grows back.
    #[serde(default)]
    pub ice: Option<f32>,
    /// Seconds until a few more orbs forget their colour, and which ones.
    #[serde(default)]
    pub forget: Option<(f32, Rng)>,
    /// A scale that leans when only one colour hits it.
    #[serde(default)]
    pub tilt: Option<Tilt>,
    /// What each further chain adds to the damage.
    #[serde(default = "default_chain")]
    pub chain: f32,
    /// Damage of the first chain of the fight.
    #[serde(default = "one")]
    pub opening: f32,
    /// Opponents that were already counted for it.
    #[serde(default)]
    fed: usize,
    pub finished: bool,
    pub won: bool,
    pub reward_exp: u32,
    pub source_level: u32,
    pub boss: bool,
}
fn one() -> f32 {
    1.0
}
fn default_chain() -> f32 {
    CHAIN
}
fn default_drag() -> f32 {
    DRAG_SECONDS
}
fn default_base_hp() -> f32 {
    100.0
}

impl Battle {
    pub fn new(rng: &mut Rng, def: EncounterDef, player: &Loadout) -> Self {
        let name = if def.boss { "boss" } else { "slime" };
        Self {
            board: Board::with_colors(Board::DEFAULT_WIDTH, Board::DEFAULT_HEIGHT, def.colors, rng),
            channels: (0..OrbColor::COUNT)
                .map(|_| RuneChannel::new(CHANNEL_THRESHOLD, ReleaseMode::Instant))
                .collect(),
            enemies: (0..def.count)
                .map(|i| {
                    let leader = def.leader_hp.filter(|_| i + 1 == def.count);
                    let hp = leader.unwrap_or(def.hp);
                    Enemy {
                        id: format!("{name}{i}"),
                        x: 10.0 + i as f32 * 3.0,
                        hp,
                        max_hp: hp,
                        speed: 0.5,
                        calmed: false,
                    }
                })
                .collect(),
            weapon: player.weapon,
            boost: player.boost,
            base_hp: player.stats.max_hp,
            base_max_hp: player.stats.max_hp,
            shield: if player.rested { RESTED_SHIELD } else { 0.0 },
            skills: player.skills.clone(),
            // Level 1 has attack 10 and defense 5: both multipliers start at 1.
            attack_mult: player.stats.attack / 10.0,
            base_damage_mult: 100.0 / (95.0 + player.stats.defense)
                * player.form.map_or(1.0, Form::softness),
            basic_mult: 1.0 + 0.08 * player.weapon_level.saturating_sub(1) as f32,
            buff_left: 0.0,
            buff_mult: 1.0,
            slow_left: 0.0,
            last_combo: 0,
            last_casts: vec![],
            cast_count: 0,
            skill_exp: [0; OrbColor::COUNT],
            martial_exp: 0,
            bonuses: player.bonuses,
            second_wind: player.form == Some(Form::Skeleton),
            snack: player.form.map_or(0.0, Form::snack),
            mending: player.mending,
            still_left: 0.0,
            drag_seconds: DRAG_SECONDS,
            lantern: false,
            charge: None,
            doze: None,
            seeking: false,
            ice: None,
            forget: None,
            tilt: None,
            chain: CHAIN,
            opening: 1.0,
            fed: 0,
            finished: false,
            won: false,
            reward_exp: def.reward_exp,
            source_level: def.source_level,
            boss: def.boss,
        }
    }
    pub fn magazine(&self) -> bool {
        matches!(self.channels[0].mode, ReleaseMode::Magazine { .. })
    }
    pub fn stored_charges(&self) -> u32 {
        self.channels.iter().map(|c| c.charges as u32).sum()
    }
    pub fn set_mode(&mut self, mode: ReleaseMode) {
        // Switching back to Instant must not strand stored charges.
        if mode == ReleaseMode::Instant {
            self.release_stored();
        }
        for c in &mut self.channels {
            c.mode = mode;
        }
    }
    /// Player let go of the orb: a new combo starts.
    pub fn begin_resolve(&mut self) {
        // The bell from the city rings only for the first chain.
        if self.cast_count > 0 {
            self.opening = 1.0;
        }
        self.last_combo = 0;
        self.last_casts.clear();
    }
    /// Clear one round of matches, gain exp, cast skills. The client calls this
    /// once per falling animation; false means the board has settled.
    /// Exp depends only on orbs cleared, so both release modes train equally.
    pub fn resolve_pass(&mut self, rng: &mut Rng) -> bool {
        let Some(pass) = self.board.resolve_pass(rng) else {
            return false;
        };
        self.last_combo += pass.combos;
        if self.finished {
            return true;
        }
        if let Some(ice) = self.ice.as_mut().filter(|i| **i > 0.0) {
            *ice -= self.last_combo as f32;
            if *ice <= 0.0 {
                *ice = -BARE_SECONDS;
            }
        }
        let combo_mult = 1.0 + self.chain * self.last_combo.saturating_sub(1) as f32;
        if self.lantern {
            self.slow_left = self.slow_left.max(0.9 * self.last_combo as f32);
        }
        for (i, n) in pass.counts.iter().enumerate() {
            self.skill_exp[i] += n;
            self.martial_exp += n;
            for _ in 0..self.channels[i].feed(*n) {
                self.cast(i, combo_mult);
            }
        }
        true
    }
    /// Resolve everything at once (tests, simulations).
    pub fn resolve_board(&mut self, rng: &mut Rng) -> u32 {
        self.begin_resolve();
        while self.resolve_pass(rng) {}
        self.last_combo
    }
    /// Cast everything stored in Magazine mode; returns casts made.
    pub fn release_stored(&mut self) -> u32 {
        self.last_casts.clear();
        let mut total = 0;
        for i in 0..self.channels.len() {
            for _ in 0..self.channels[i].release() {
                self.cast(i, 1.0);
                total += 1;
            }
        }
        total
    }
    /// One full channel: a small hit, plus what the equipped skill does.
    fn cast(&mut self, element: usize, combo_mult: f32) {
        let combo_mult = match self.boost {
            Some((e, more)) if e as usize == element => combo_mult * more,
            _ => combo_mult,
        };
        let open = match self.ice {
            Some(ice) if ice > 0.0 => THROUGH_ICE,
            Some(_) => WITHOUT_ICE,
            None if self.seeking && self.dozing() => SEEKING_OPEN,
            None => 1.0,
        };
        let open = open * self.tilt.as_mut().map_or(1.0, |t| t.hit(element));
        let mult =
            combo_mult * self.attack_mult * self.bonuses.skill_damage_mult * self.opening * open;
        let mut hit = CAST_HIT * mult;
        let mut splash = 0.0;
        if let Some(skill) = self.skills[element].clone() {
            if let Some(def) = skill_def(&skill.id) {
                let power = def.power * (1.0 + 0.1 * skill.level.saturating_sub(1) as f32);
                match def.effect {
                    EffectKind::Damage => {
                        hit += power * mult;
                        splash = power * mult * 0.4;
                    }
                    EffectKind::Heal => {
                        self.base_hp = (self.base_hp + power * combo_mult).min(self.base_max_hp);
                    }
                    EffectKind::Shield => {
                        self.shield = (self.shield + power * combo_mult).min(self.base_max_hp);
                    }
                    EffectKind::Control => {
                        self.slow_left = self.slow_left.max(2.0 + power / 20.0);
                        for e in self.enemies.iter_mut().filter(|e| e.hp > 0.0) {
                            e.x += 0.4 + power / 60.0;
                        }
                    }
                    EffectKind::Buff => {
                        self.buff_left = 5.0;
                        self.buff_mult = self.buff_mult.max(1.3 + power / 100.0);
                    }
                }
                self.last_casts.push(skill.id);
                self.cast_count += 1;
            }
        }
        let Some(front) = self.front_enemy() else {
            return;
        };
        let front_x = self.enemies[front].x;
        let push = 0.8 + self.bonuses.knockback_add;
        for (i, e) in self.enemies.iter_mut().enumerate() {
            if e.hp <= 0.0 {
                continue;
            }
            if i == front {
                e.hp -= hit;
                e.x += push;
            } else if e.x - front_x <= SPLASH_RANGE {
                e.hp -= splash;
            }
            e.calmed = e.hp <= 0.0;
        }
    }
    /// A small miracle, paid for by the caller.
    pub fn work(&mut self, wonder: Wonder) {
        match wonder {
            Wonder::Warm => {
                let more = self.base_max_hp * 0.35;
                self.base_hp = (self.base_hp + more).min(self.base_max_hp);
            }
            Wonder::Bright => self.slow_left = self.slow_left.max(10.0),
            Wonder::Calm => {
                self.still_left = 5.0;
                self.charge = self.charge.map(|_| CHARGE_EVERY);
            }
        }
    }
    /// The charging opponent is on the run right now.
    pub fn charging(&self) -> bool {
        self.charge.is_some_and(|c| c < CHARGE_SECONDS)
    }
    fn front_enemy(&self) -> Option<usize> {
        (0..self.enemies.len())
            .filter(|i| self.enemies[*i].hp > 0.0)
            .min_by(|a, b| self.enemies[*a].x.total_cmp(&self.enemies[*b].x))
    }
    /// It has nodded off for a moment.
    pub fn dozing(&self) -> bool {
        self.doze.is_some_and(|d| d < 0.0)
    }
    /// The ice has cracked, for a moment.
    pub fn bare(&self) -> bool {
        self.ice.is_some_and(|i| i <= 0.0)
    }
    pub fn tick(&mut self, dt: f32) {
        if self.finished {
            return;
        }
        if let Some(ice) = self.ice.as_mut().filter(|i| **i <= 0.0) {
            *ice += dt;
            if *ice >= 0.0 {
                *ice = ICE;
            }
        }
        if let Some((left, rng)) = &mut self.forget {
            *left -= dt;
            if *left <= 0.0 {
                *left = FORGET_EVERY;
                let room = MOST_FORGOTTEN.saturating_sub(self.board.blanks());
                self.board.forget(FORGOTTEN_ORBS.min(room), rng);
            }
        }
        let (dps, range, kb) = self.weapon.stats();
        let buff = if self.buff_left > 0.0 {
            self.buff_mult
        } else {
            1.0
        };
        let dps = dps
            * BASIC_SHARE
            * self.attack_mult
            * self.basic_mult
            * self.bonuses.basic_dps_mult
            * buff;
        let kb = kb + self.bonuses.knockback_add;
        if let Some(i) = self.front_enemy() {
            let e = &mut self.enemies[i];
            if e.x <= range {
                e.hp -= dps * dt;
                e.x += kb * dt;
                e.calmed = e.hp <= 0.0;
            }
        }
        let mut slow = if self.slow_left > 0.0 { 0.4 } else { 1.0 };
        if self.still_left > 0.0 {
            self.still_left -= dt;
            slow = 0.0;
        } else if let Some(c) = &mut self.charge {
            *c -= dt;
            if *c <= 0.0 {
                *c = CHARGE_EVERY;
            } else if *c < CHARGE_SECONDS {
                slow *= CHARGE_SPEED;
            }
        }
        if let Some(d) = &mut self.doze {
            *d -= dt;
            if *d <= -DOZE_SECONDS {
                *d = DOZE_AFTER;
            }
            slow *= if *d < 0.0 { 0.0 } else { WIDE_AWAKE };
        }
        let still = slow == 0.0;
        let mut damage = 0.0;
        for e in self.enemies.iter_mut().filter(|e| e.hp > 0.0) {
            e.x -= e.speed * self.bonuses.enemy_speed_mult * slow * dt;
            if e.x <= 0.0 && !still {
                e.x = 0.0;
                damage += 10.0 * self.bonuses.base_damage_mult * self.base_damage_mult * dt;
            }
        }
        let absorbed = damage.min(self.shield);
        self.shield -= absorbed;
        self.base_hp -= damage - absorbed;
        self.slow_left = (self.slow_left - dt).max(0.0);
        self.buff_left = (self.buff_left - dt).max(0.0);
        if self.buff_left == 0.0 {
            self.buff_mult = 1.0;
        }
        let calm = self.enemies.iter().filter(|e| e.hp <= 0.0).count();
        let bites = calm.saturating_sub(self.fed) as f32;
        self.fed = calm;
        if self.base_hp > 0.0 {
            let more = self.base_max_hp * (self.snack * bites + self.mending * dt);
            self.base_hp = (self.base_hp + more).min(self.base_max_hp);
        }
        if self.front_enemy().is_none() {
            self.finished = true;
            self.won = true;
        } else if self.base_hp <= 0.0 && std::mem::take(&mut self.second_wind) {
            self.base_hp = self.base_max_hp * SECOND_WIND;
        } else if self.base_hp <= 0.0 {
            self.base_hp = 0.0;
            self.finished = true;
        }
    }
}

/// Strongest owned skill of each element (tier first, then power).
pub fn best_skills(owned: &[Skill]) -> [Option<EquippedSkill>; OrbColor::COUNT] {
    OrbColor::ALL.map(|color| {
        owned
            .iter()
            .filter_map(|s| skill_def(&s.id).map(|d| (s, d)))
            .filter(|(_, d)| d.element == Some(color))
            .max_by(|(_, a), (_, b)| (a.tier, a.power).partial_cmp(&(b.tier, b.power)).unwrap())
            .map(|(s, _)| EquippedSkill {
                id: s.id.clone(),
                level: s.level,
            })
    })
}

#[cfg(test)]
#[path = "battle_tests.rs"]
mod tests;
