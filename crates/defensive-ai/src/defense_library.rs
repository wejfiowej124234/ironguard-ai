//! Library of defense strategies

use common::DefenseAction;

/// Defense strategy library
pub struct DefenseLibrary {
    strategies: Vec<DefenseStrategy>,
}

pub struct DefenseStrategy {
    pub action: DefenseAction,
    pub name: String,
    pub description: String,
    pub effectiveness: f32,
}

// TODO: Populate with defense strategies (Week 2 task)
