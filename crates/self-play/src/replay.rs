//! Experience replay buffer

use common::Experience;
use std::collections::VecDeque;

/// Replay buffer for DQN training
pub struct ReplayBuffer {
    buffer: VecDeque<Experience>,
    capacity: usize,
}

// TODO: Implement Day 2 task
