//! Offensive AI (Red Team)
//!
//! This crate implements the attack agent that learns
//! to exploit vulnerabilities in Web3 wallets.

mod agent;
mod attack_library;
mod dqn;

pub use agent::AttackAgent;
pub use dqn::DQNNetwork;

// TODO: Implement Day 2-3 tasks
