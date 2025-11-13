//! Attack agent implementation

use crate::dqn::DQNNetwork;
use burn::tensor::backend::Backend;
use common::{AttackType, WalletState};

/// Red Team AI - Attack Agent
pub struct AttackAgent<B: Backend> {
    q_network: DQNNetwork<B>,
    target_network: DQNNetwork<B>,
    epsilon: f32,
    device: B::Device,
}

// TODO: Implement Day 3 task
