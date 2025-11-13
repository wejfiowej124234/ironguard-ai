//! Defense agent implementation

use crate::dqn::DQNNetwork;
use burn::tensor::backend::Backend;
use common::{DefenseAction, WalletState};

/// Blue Team AI - Defense Agent
pub struct DefenseAgent<B: Backend> {
    q_network: DQNNetwork<B>,
    target_network: DQNNetwork<B>,
    epsilon: f32,
    device: B::Device,
}

// TODO: Implement Day 4 task
