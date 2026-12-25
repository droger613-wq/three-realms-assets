//! Horizontal lane defense x untimed orb matching (Phase 1).
//! Enemies advance right-to-left; weapon sets basic attack; orb clears
//! feed six rune channels (fire/wood/water/earth/light/dark); ReleaseMode Instant/Magazine per channel.
use crate::{orb::{Board, OrbColor}, rng::Rng, rune::{ReleaseMode, RuneChannel}};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum WeaponKind { Sword, Bow, SpearShield, Staff }
impl WeaponKind { pub fn stats(&self) -> (f32, f32, f32) { // dps, range, knockback
    match self { Self::Sword => (14.0, 3.0, 0.4), Self::Bow => (10.0, 9.0, 0.1),
        Self::SpearShield => (8.0, 4.0, 1.2), Self::Staff => (12.0, 7.0, 0.8) } } }

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Enemy { pub id: String, pub x: f32, pub hp: f32, pub speed: f32, pub calmed: bool }
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Battle { pub board: Board, pub channels: Vec<RuneChannel>,
    pub enemies: Vec<Enemy>, pub weapon: WeaponKind, pub base_hp: f32,
    pub skill_exp: [u32; OrbColor::COUNT], pub finished: bool, pub won: bool,
    pub reward_exp: u32, pub source_level: u32, pub boss: bool }
impl Battle {
    pub fn chapter1(rng: &mut Rng) -> Self { Self::encounter(rng, 5, 40.0, 3, 60, false) }
    /// Dungeon/field encounter: enemy count/hp and exp reward scale by level.
    pub fn encounter(rng: &mut Rng, count: usize, hp: f32, source_level: u32,
        reward_exp: u32, boss: bool) -> Self { Self {
        board: Board::new(Board::DEFAULT_WIDTH, Board::DEFAULT_HEIGHT, rng),
        channels: (0..OrbColor::COUNT).map(|_| RuneChannel::new(5, ReleaseMode::Instant)).collect(),
        enemies: (0..count).map(|i| Enemy {
            id: format!("{}{i}", if boss { "boss" } else { "slime" }),
            x: 10.0 + i as f32 * 3.0, hp, speed: 0.5, calmed: false }).collect(),
        weapon: WeaponKind::Sword, base_hp: 100.0, skill_exp: [0; OrbColor::COUNT],
        finished: false, won: false, reward_exp, source_level, boss } }
    pub fn set_mode(&mut self, mode: ReleaseMode) {
        for c in &mut self.channels { c.mode = mode; } }
    /// Player swapped orbs: resolve clears, feed channels, fire skills.
    pub fn resolve_board(&mut self, rng: &mut Rng) -> u32 {
        let r = self.board.resolve(rng); let mut fires = 0;
        for (i, color) in OrbColor::ALL.iter().enumerate() {
            let n = r.counts[*color as usize];
            self.skill_exp[i] += n; fires += self.channels[i].feed(n); }
        for _ in 0..fires { self.skill_hit(25.0); } fires }
    pub fn release_stored(&mut self) -> u32 { let mut total = 0;
        for i in 0..self.channels.len() { let c = self.channels[i].release();
            self.skill_exp[i] += c as u32; total += c as u32;
            for _ in 0..c { self.skill_hit(25.0); } } total }
    fn skill_hit(&mut self, dmg: f32) {
        if let Some(e) = self.enemies.iter_mut().filter(|e| e.hp > 0.0)
            .min_by(|a, b| a.x.partial_cmp(&b.x).unwrap()) {
            e.hp -= dmg; e.x += 0.8; if e.hp <= 0.0 { e.calmed = true; } } }
    pub fn tick(&mut self, dt: f32) {
        if self.finished { return; }
        let (dps, range, kb) = self.weapon.stats();
        if let Some(e) = self.enemies.iter_mut().filter(|e| e.hp > 0.0 && e.x <= range)
            .min_by(|a, b| a.x.partial_cmp(&b.x).unwrap()) {
            e.hp -= dps * dt; e.x += kb * dt; if e.hp <= 0.0 { e.calmed = true; } }
        for e in &mut self.enemies { if e.hp > 0.0 { e.x -= e.speed * dt;
            if e.x <= 0.0 { self.base_hp -= 10.0 * dt; e.x = 0.0; } } }
        if self.enemies.iter().all(|e| e.hp <= 0.0) { self.finished = true; self.won = true; }
        if self.base_hp <= 0.0 { self.finished = true; } }
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn weapon_and_orbs_win() { let mut rng = Rng::new(3);
        let mut b = Battle::chapter1(&mut rng);
        b.board.cells[0] = OrbColor::Fire; b.board.cells[1] = OrbColor::Fire;
        b.board.cells[2] = OrbColor::Fire; b.board.cells[3] = OrbColor::Fire;
        b.board.cells[4] = OrbColor::Fire;
        assert!(b.resolve_board(&mut rng) >= 1);
        for _ in 0..3000 { b.tick(0.1); if b.finished { break; } }
        assert!(b.won); }
    #[test] fn six_channels() { let mut rng = Rng::new(3);
        let mut b = Battle::chapter1(&mut rng);
        assert_eq!(b.channels.len(), 6); assert_eq!(b.skill_exp.len(), 6);
        assert_eq!((b.board.width, b.board.height, b.board.cells.len()), (6, 5, 30));
        // Earth (yellow) and Dark (black) clears feed their own channels.
        for x in 0..3 { b.board.cells[x] = OrbColor::Earth;
            b.board.cells[6 + x] = OrbColor::Dark; }
        b.resolve_board(&mut rng);
        assert!(b.skill_exp[OrbColor::Earth as usize] >= 3);
        assert!(b.skill_exp[OrbColor::Dark as usize] >= 3); }
    #[test] fn magazine_toggle() { let mut rng = Rng::new(3);
        let mut b = Battle::chapter1(&mut rng);
        b.set_mode(ReleaseMode::Magazine { max_charges: 3 });
        assert!(matches!(b.channels[0].mode, ReleaseMode::Magazine { .. })); } }
