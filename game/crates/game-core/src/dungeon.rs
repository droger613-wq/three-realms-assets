//! Dungeon exploration: seeded room/node graph, treasure, encounters
//! (resolved as lane-defense x orb battles), boss room, free retreat.
//! Retreating to the village is always allowed and keeps loot/exp.
use crate::rng::Rng;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum RoomKind {
    Entrance,
    Battle,
    Treasure,
    Rest,
    Boss,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Room {
    pub id: usize,
    pub kind: RoomKind,
    pub x: i32,
    pub y: i32,
    pub links: Vec<usize>,
    pub cleared: bool,
    pub opened: bool,
}

#[derive(Clone, PartialEq, Debug)]
pub enum DungeonEvent {
    Moved,
    Encounter { boss: bool },
    Treasure,
    Rest,
    Blocked,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Dungeon {
    pub floor: u32,
    pub rooms: Vec<Room>,
    pub current: usize,
    pub boss_cleared: bool,
}
impl Dungeon {
    /// Recommended player level for this floor (guidance, never a lock).
    pub fn recommended_level(&self) -> u32 {
        1 + self.floor * 2
    }
    pub fn enemy_level(&self, boss: bool) -> u32 {
        self.recommended_level() + if boss { 2 } else { 0 }
    }

    /// Generate a connected graph: entrance -> battle chain -> boss,
    /// with treasure/rest side rooms branching off the chain.
    pub fn generate(floor: u32, rng: &mut Rng) -> Self {
        let chain = 5 + rng.below(3) as usize; // battle rooms before boss
        let mut rooms = vec![room(0, RoomKind::Entrance, 0, 0)];
        let (mut x, mut y) = (0i32, 0i32);
        for i in 1..=chain {
            match rng.below(3) {
                0 => x += 1,
                1 => y += 1,
                _ => {
                    x += 1;
                    y -= 1;
                }
            }
            rooms.push(room(i, RoomKind::Battle, x, y));
            link(&mut rooms, i - 1, i);
        }
        let boss = rooms.len();
        rooms.push(room(boss, RoomKind::Boss, x + 1, y));
        link(&mut rooms, boss - 1, boss);
        // Side rooms: one treasure, one rest, attached to random chain rooms.
        for kind in [RoomKind::Treasure, RoomKind::Rest] {
            let host = 1 + rng.below(chain as u64) as usize;
            let (hx, hy) = (rooms[host].x, rooms[host].y);
            let id = rooms.len();
            rooms.push(room(
                id,
                kind,
                hx,
                hy + if kind == RoomKind::Treasure { 2 } else { -2 },
            ));
            link(&mut rooms, host, id);
        }
        Self {
            floor,
            rooms,
            current: 0,
            boss_cleared: false,
        }
    }

    pub fn current_room(&self) -> &Room {
        &self.rooms[self.current]
    }
    pub fn boss_room(&self) -> usize {
        self.rooms
            .iter()
            .find(|r| r.kind == RoomKind::Boss)
            .unwrap()
            .id
    }

    /// Move to a linked room; uncleared battle/boss rooms trigger encounter.
    pub fn move_to(&mut self, id: usize) -> DungeonEvent {
        if !self.current_room().links.contains(&id) {
            return DungeonEvent::Blocked;
        }
        self.current = id;
        // Side rooms never block the way: the chest stays closed until opened.
        if matches!(self.rooms[id].kind, RoomKind::Treasure | RoomKind::Rest) {
            self.rooms[id].cleared = true;
        }
        let r = self.current_room();
        match r.kind {
            RoomKind::Battle if !r.cleared => DungeonEvent::Encounter { boss: false },
            RoomKind::Boss if !r.cleared => DungeonEvent::Encounter { boss: true },
            RoomKind::Treasure => DungeonEvent::Treasure,
            RoomKind::Rest => DungeonEvent::Rest,
            _ => DungeonEvent::Moved,
        }
    }
    /// Rooms in walking order: side rooms right after the room they branch from.
    pub fn path(&self) -> Vec<&Room> {
        let side = |r: &&Room| matches!(r.kind, RoomKind::Treasure | RoomKind::Rest);
        let mut out = vec![];
        for room in self.rooms.iter().filter(|r| !side(r)) {
            out.push(room);
            out.extend(
                self.rooms
                    .iter()
                    .filter(side)
                    .filter(|s| room.links.contains(&s.id)),
            );
        }
        out
    }
    /// Next uncleared room reachable from here (client "advance" helper):
    /// prefer chain progress toward the boss, then side rooms.
    pub fn next_room(&self) -> Option<usize> {
        let links = &self.current_room().links;
        links
            .iter()
            .copied()
            .filter(|id| !self.rooms[*id].cleared && self.rooms[*id].kind != RoomKind::Rest)
            .max_by_key(|id| self.rooms[*id].id)
            .or_else(|| links.iter().copied().max())
    }
    /// Open the treasure in the current room. Returns (gold, item) once.
    pub fn open_treasure(&mut self, rng: &mut Rng) -> Option<(u32, &'static str)> {
        let r = &mut self.rooms[self.current];
        if r.kind != RoomKind::Treasure || r.opened {
            return None;
        }
        r.opened = true;
        r.cleared = true;
        let items = ["ore", "herb", "meat", "wood"];
        Some((
            30 + rng.below(50) as u32 * self.floor.max(1),
            items[rng.below(items.len() as u64) as usize],
        ))
    }
    pub fn mark_cleared(&mut self) {
        let r = &mut self.rooms[self.current];
        r.cleared = true;
        if r.kind == RoomKind::Boss {
            self.boss_cleared = true;
        }
    }
}

fn room(id: usize, kind: RoomKind, x: i32, y: i32) -> Room {
    Room {
        id,
        kind,
        x,
        y,
        links: vec![],
        cleared: kind == RoomKind::Entrance,
        opened: false,
    }
}
fn link(rooms: &mut [Room], a: usize, b: usize) {
    rooms[a].links.push(b);
    rooms[b].links.push(a);
}

#[cfg(test)]
mod tests {
    use super::*;
    fn reachable(d: &Dungeon) -> Vec<bool> {
        let mut seen = vec![false; d.rooms.len()];
        let mut stack = vec![0];
        while let Some(id) = stack.pop() {
            if seen[id] {
                continue;
            }
            seen[id] = true;
            stack.extend(d.rooms[id].links.iter().copied());
        }
        seen
    }
    #[test]
    fn generated_connected_with_boss_and_treasure() {
        for seed in 0..30 {
            let d = Dungeon::generate(1, &mut Rng::new(seed));
            assert!(reachable(&d).iter().all(|s| *s), "seed {seed}");
            assert_eq!(
                d.rooms.iter().filter(|r| r.kind == RoomKind::Boss).count(),
                1
            );
            assert!(d.rooms.iter().any(|r| r.kind == RoomKind::Treasure));
            assert!(d.rooms.iter().any(|r| r.kind == RoomKind::Rest));
        }
    }
    #[test]
    fn move_encounter_treasure_boss() {
        let mut d = Dungeon::generate(2, &mut Rng::new(7));
        assert_eq!(d.move_to(999), DungeonEvent::Blocked);
        let first = d.rooms[0].links[0];
        assert_eq!(d.move_to(first), DungeonEvent::Encounter { boss: false });
        d.mark_cleared();
        // Walk the chain to the boss.
        while d.current != d.boss_room() {
            let next = d.next_room().unwrap();
            let ev = d.move_to(next);
            if matches!(ev, DungeonEvent::Encounter { .. }) {
                d.mark_cleared();
            }
            if ev == DungeonEvent::Treasure {
                assert!(d.open_treasure(&mut Rng::new(1)).is_some());
                assert!(d.open_treasure(&mut Rng::new(1)).is_none());
            }
        }
        assert!(d.boss_cleared);
    }
}
