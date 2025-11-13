//! Library of 100+ attack methods

use common::AttackType;

/// Attack library with method descriptions
pub struct AttackLibrary {
    methods: Vec<AttackMethod>,
}

pub struct AttackMethod {
    pub attack_type: AttackType,
    pub name: String,
    pub description: String,
    pub severity: u8,
}

// TODO: Populate with attack methods (Week 2 task)
