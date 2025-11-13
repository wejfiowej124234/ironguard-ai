//! Defensive AI (Blue Team)
//!
//! This crate implements the defense agent that learns
//! to protect Web3 wallets from attacks.

mod agent;
mod defense_library;
mod dqn;

pub use agent::DefenseAgent;
pub use dqn::DQNNetwork;

// TODO: Implement Day 4 tasks
