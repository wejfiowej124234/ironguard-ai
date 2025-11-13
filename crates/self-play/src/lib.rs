//! Self-play training arena
//!
//! This crate implements the adversarial training loop
//! where attack and defense agents compete.

mod arena;
mod replay;
mod sandbox;
mod trainer;

pub use arena::SelfPlayArena;
pub use replay::ReplayBuffer;
pub use sandbox::SimpleSandbox;
pub use trainer::Trainer;

// TODO: Implement Day 5-6 tasks
