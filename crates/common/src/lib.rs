//! Common types and utilities shared across `IronGuard` AI
//!
//! This crate provides core data structures, error handling,
//! configuration management, and traits used by both offensive
//! and defensive AI agents.

// Core modules
mod result;
mod state;
mod types;

// Infrastructure modules
mod config;
mod constants;
mod error;
mod traits;

// Re-export core types
pub use result::{BattleResult, EpisodeResult, Winner};
pub use state::WalletState;
pub use types::{AttackType, DefenseAction};

// Re-export infrastructure
pub use config::{InferenceConfig, TrainingConfig};
pub use constants::*;
pub use error::{Error, Result};
pub use traits::{Agent, Configurable, MetricsCollector, Sandbox, SaveableModel};
