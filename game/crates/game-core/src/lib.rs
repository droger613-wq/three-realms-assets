//! Pure simulation logic. No rendering, no Bevy, no IO.
//! Dependency rule: game-client -> game-content -> game-core (one way).
pub mod armor;
pub mod armory;
pub mod battle;
pub mod dialogue;
pub mod dungeon;
pub mod evolution;
pub mod form;
pub mod gather;
pub mod harvest;
pub mod inventory;
pub mod level;
pub mod metal;
pub mod orb;
pub mod quest;
pub mod rng;
pub mod rune;
pub mod save;
pub mod shop;
pub mod skill;
pub mod skill_catalog;
pub mod skill_tree;
pub mod state;
pub mod story;
pub mod town;
pub mod weapon;
pub mod world;
