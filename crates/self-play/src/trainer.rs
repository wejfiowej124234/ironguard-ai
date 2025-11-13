//! Training orchestrator

use crate::SelfPlayArena;
use burn::tensor::backend::Backend;

/// Training statistics
#[derive(Default)]
pub struct TrainingStats {
    pub attacker_wins: u32,
    pub defender_wins: u32,
    pub total_episodes: u32,
}

/// Main trainer
pub struct Trainer<B: Backend> {
    arena: SelfPlayArena<B>,
    stats: TrainingStats,
}

// TODO: Implement Day 6 task
