//! DQN Network for defense agent

use burn::{
    module::Module,
    nn::{Linear, LinearConfig},
    tensor::{backend::Backend, Tensor},
};

/// DQN Network: 10 -> 64 -> 32 -> 6
#[derive(Module, Debug)]
pub struct DQNNetwork<B: Backend> {
    fc1: Linear<B>,
    fc2: Linear<B>,
    fc3: Linear<B>,
}

// TODO: Implement Day 4 task
