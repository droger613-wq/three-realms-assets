//! Horizontal lane defense x untimed orb matching (Phase 1).
//! Enemies advance right-to-left; weapon sets basic attack; orb clears
//! feed seven rune channels (fire/wood/water/earth/light/dark/wind); ReleaseMode Instant/Magazine per channel.
use crate::{
    orb::{Board, OrbColor},
    rng::Rng,
    rune::{ReleaseMode, RuneChannel},
    skill_catalog::{skill_def, usable_with},
    skill_tree::BranchBonus,
};
use serde::{Deserialize, Serialize};

pub use crate::weapon::WeaponKind;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Enemy {
    pub id: String,
    pub x: f32,
    pub hp: f32,
    pub speed: f32,
    pub calmed: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Battle {
    pub board: Board,
    pub channels: Vec<RuneChannel>,
    pub enemies: Vec<Enemy>,
    pub weapon: WeaponKind,
    pub base_hp: f32,
    pub skill_exp: [u32; OrbColor::COUNT],
    /// Shared martial exp pool: any orb clear of any color feeds it;
    /// player later chooses which weapon art to spend it on.
    #[serde(default, alias = "body_exp")]
    pub martial_exp: u32,
    /// Skill-tree branch bonuses snapshot at battle start.
    #[serde(default)]
    pub bonuses: BranchBonus,
    pub finished: bool,
    pub won: bool,
    pub reward_exp: u32,
    pub source_level: u32,
    pub boss: bool,
}
impl Battle {
    pub fn chapter1(rng: &mut Rng) -> Self {
        Self::encounter(rng, 5, 40.0, 3, 60, false)
    }
    /// Dungeon/field encounter: enemy count/hp and exp reward scale by level.
    pub fn encounter(
        rng: &mut Rng,
        count: usize,
        hp: f32,
        source_level: u32,
        reward_exp: u32,
        boss: bool,
    ) -> Self {
        Self {
            board: Board::new(Board::DEFAULT_WIDTH, Board::DEFAULT_HEIGHT, rng),
            channels: (0..OrbColor::COUNT)
                .map(|_| RuneChannel::new(5, ReleaseMode::Instant))
                .collect(),
            enemies: (0..count)
                .map(|i| Enemy {
                    id: format!("{}{i}", if boss { "boss" } else { "slime" }),
                    x: 10.0 + i as f32 * 3.0,
                    hp,
                    speed: 0.5,
                    calmed: false,
                })
                .collect(),
            weapon: WeaponKind::Sword,
            base_hp: 100.0,
            skill_exp: [0; OrbColor::COUNT],
            martial_exp: 0,
            bonuses: BranchBonus::default(),
            finished: false,
            won: false,
            reward_exp,
            source_level,
            boss,
        }
    }
    /// Equip a basic weapon: sets basic-attack baseline and usable martial skills.
    pub fn equip_weapon(&mut self, weapon: WeaponKind) {
        self.weapon = weapon;
    }
    pub fn can_use_skill(&self, skill_id: &str) -> bool {
        skill_def(skill_id).map_or(false, |d| usable_with(d, self.weapon))
    }
    /// Skill power with equipped weapon: martial match boosts 20%,
    /// wrong weapon cannot use it (None), plain skills unchanged.
    pub fn martial_skill_power(&self, skill_id: &str) -> Option<f32> {
        let d = skill_def(skill_id)?;
        if !usable_with(d, self.weapon) {
            return None;
        }
        Some(if d.weapon.is_some() {
            d.power * 1.2
        } else {
            d.power
        })
    }
    pub fn set_mode(&mut self, mode: ReleaseMode) {
        for c in &mut self.channels {
            c.mode = mode;
        }
    }
    /// Player swapped orbs: resolve clears, feed channels, fire skills.
    pub fn resolve_board(&mut self, rng: &mut Rng) -> u32 {
        let r = self.board.resolve(rng);
        let mut fires = 0;
        let mut cleared = 0;
        for (i, color) in OrbColor::ALL.iter().enumerate() {
            let n = r.counts[*color as usize];
            cleared += n;
            self.skill_exp[i] += n;
            fires += self.channels[i].feed(n);
        }
        // Body art is basic: any connected clear, any color, grants exp.
        self.martial_exp += cleared;
        for _ in 0..fires {
            self.skill_hit(25.0);
        }
        fires
    }
    pub fn release_stored(&mut self) -> u32 {
        let mut total = 0;
        for i in 0..self.channels.len() {
            let c = self.channels[i].release();
            self.skill_exp[i] += c as u32;
            total += c as u32;
            for _ in 0..c {
                self.skill_hit(25.0);
            }
        }
        total
    }
    fn skill_hit(&mut self, dmg: f32) {
        if let Some(e) = self
            .enemies
            .iter_mut()
            .filter(|e| e.hp > 0.0)
            .min_by(|a, b| a.x.partial_cmp(&b.x).unwrap())
        {
            e.hp -= dmg * self.bonuses.skill_damage_mult;
            e.x += 0.8 + self.bonuses.knockback_add;
            if e.hp <= 0.0 {
                e.calmed = true;
            }
        }
    }
    pub fn tick(&mut self, dt: f32) {
        if self.finished {
            return;
        }
        let (dps, range, kb) = self.weapon.stats();
        let dps = dps * self.bonuses.basic_dps_mult;
        let kb = kb + self.bonuses.knockback_add;
        if let Some(e) = self
            .enemies
            .iter_mut()
            .filter(|e| e.hp > 0.0 && e.x <= range)
            .min_by(|a, b| a.x.partial_cmp(&b.x).unwrap())
        {
            e.hp -= dps * dt;
            e.x += kb * dt;
            if e.hp <= 0.0 {
                e.calmed = true;
            }
        }
        for e in &mut self.enemies {
            if e.hp > 0.0 {
                e.x -= e.speed * self.bonuses.enemy_speed_mult * dt;
                if e.x <= 0.0 {
                    self.base_hp -= 10.0 * self.bonuses.base_damage_mult * dt;
                    e.x = 0.0;
                }
            }
        }
        if self.enemies.iter().all(|e| e.hp <= 0.0) {
            self.finished = true;
            self.won = true;
        }
        if self.base_hp <= 0.0 {
            self.finished = true;
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn weapon_and_orbs_win() {
        let mut rng = Rng::new(3);
        let mut b = Battle::chapter1(&mut rng);
        b.board.cells[0] = OrbColor::Fire;
        b.board.cells[1] = OrbColor::Fire;
        b.board.cells[2] = OrbColor::Fire;
        b.board.cells[3] = OrbColor::Fire;
        b.board.cells[4] = OrbColor::Fire;
        assert!(b.resolve_board(&mut rng) >= 1);
        for _ in 0..3000 {
            b.tick(0.1);
            if b.finished {
                break;
            }
        }
        assert!(b.won);
    }
    #[test]
    fn seven_channels() {
        let mut rng = Rng::new(3);
        let mut b = Battle::chapter1(&mut rng);
        assert_eq!(b.channels.len(), 7);
        assert_eq!(b.skill_exp.len(), 7);
        assert_eq!(
            (b.board.width, b.board.height, b.board.cells.len()),
            (6, 5, 30)
        );
        // Earth (yellow) and Dark (black) clears feed their own channels.
        for x in 0..3 {
            b.board.cells[x] = OrbColor::Earth;
            b.board.cells[6 + x] = OrbColor::Dark;
        }
        b.resolve_board(&mut rng);
        assert!(b.skill_exp[OrbColor::Earth as usize] >= 3);
        assert!(b.skill_exp[OrbColor::Dark as usize] >= 3);
    }
    #[test]
    fn martial_exp_any_color_including_wind() {
        let mut rng = Rng::new(3);
        let mut b = Battle::chapter1(&mut rng);
        // Dark-only and wind clears both feed the shared martial pool.
        for x in 0..3 {
            b.board.cells[x] = OrbColor::Dark;
        }
        b.resolve_board(&mut rng);
        assert!(b.martial_exp >= 3);
        for x in 0..3 {
            b.board.cells[x] = OrbColor::Wind;
        }
        b.resolve_board(&mut rng);
        assert!(b.skill_exp[OrbColor::Wind as usize] >= 3);
        assert!(b.martial_exp >= 6);
    }
    #[test]
    fn magazine_toggle() {
        let mut rng = Rng::new(3);
        let mut b = Battle::chapter1(&mut rng);
        b.set_mode(ReleaseMode::Magazine { max_charges: 3 });
        assert!(matches!(b.channels[0].mode, ReleaseMode::Magazine { .. }));
    }
    #[test]
    fn branch_bonus_applies_in_battle() {
        let mut rng = Rng::new(3);
        let mut plain = Battle::chapter1(&mut rng);
        let mut boosted = Battle::chapter1(&mut rng);
        boosted.bonuses =
            crate::skill_tree::branch_bonus(&["sword_combo".into(), "sword_mastery".into()]);
        for b in [&mut plain, &mut boosted] {
            b.enemies[0].x = 2.0;
            b.enemies[0].hp = 1000.0;
            for x in 0..5 {
                b.board.cells[x] = OrbColor::Fire;
            }
            b.resolve_board(&mut rng);
            b.tick(1.0);
        }
        assert!(
            boosted.enemies[0].hp < plain.enemies[0].hp,
            "branch nodes must increase battle damage"
        );
        assert!(
            boosted.enemies[0].x > plain.enemies[0].x,
            "mastery knockback pushes enemies back"
        );
    }
    #[test]
    fn equipped_weapon_gates_martial_skills() {
        let mut rng = Rng::new(3);
        let mut b = Battle::chapter1(&mut rng); // sword equipped
        assert!(b.can_use_skill("sword_art") && b.can_use_skill("cooking"));
        assert!(!b.can_use_skill("bow_art")); // bow art needs a bow
        assert_eq!(b.martial_skill_power("bow_art"), None);
        assert!(b.martial_skill_power("sword_art").unwrap() > 16.0);
        b.equip_weapon(WeaponKind::Whip);
        assert!(b.can_use_skill("whip_art") && !b.can_use_skill("sword_art"));
        assert_eq!(b.weapon.stats(), WeaponKind::Whip.stats());
    }
}
