//! Self-play arena for adversarial training

use burn::tensor::backend::Backend;
use common::EpisodeResult;
use defensive_ai::DefenseAgent;
use offensive_ai::AttackAgent;

/// Self-play arena
pub struct SelfPlayArena<B: Backend> {
    attacker: AttackAgent<B>,
    defender: DefenseAgent<B>,
    sandbox: crate::SimpleSandbox,
}

// TODO: Implement Day 6 task
