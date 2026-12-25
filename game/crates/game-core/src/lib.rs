//! Pure simulation logic. No rendering, no Bevy, no IO.
//! Dependency rule: game-client -> game-content -> game-core (one way).
pub mod evolution;
pub mod orb;
pub mod quest;
pub mod rng;
pub mod rune;
pub mod save;
pub mod skill;
