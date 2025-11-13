//! Core traits for `IronGuard` AI components
//!
//! This module defines the interfaces that various components must implement.

use crate::{constants::NUM_ACTIONS, AttackType, BattleResult, DefenseAction, Result, WalletState};

/// Trait for AI agents (both attack and defense)
///
/// # Implementation Guide
///
/// ⚠️ **IMPORTANT**: When implementing this trait, you must implement the `*_impl` methods
/// (internal implementations), **NOT** the public methods. The public methods provide
/// runtime validation and safety checks. Overriding them will bypass these protections.
///
/// ## ✅ Correct Implementation
///
/// ```rust
/// use common::{Agent, WalletState};
///
/// struct MyAgent {
///     epsilon: f32,
/// }
///
/// impl Agent for MyAgent {
///     // ✅ Implement the _impl methods
///     fn select_action_impl(&self, state: &WalletState) -> usize {
///         // Your implementation here
///         0
///     }
///
///     fn learn_impl(&mut self, reward: f32) {
///         // Your implementation here
///     }
///
///     fn epsilon(&self) -> f32 {
///         self.epsilon
///     }
///
///     fn set_epsilon_impl(&mut self, epsilon: f32) {
///         self.epsilon = epsilon;
///     }
/// }
/// ```
///
/// ## ❌ Incorrect Implementation (DO NOT DO THIS!)
///
/// ```rust,ignore
/// impl Agent for MyAgent {
///     // ❌ DO NOT override public methods - this bypasses validation!
///     fn select_action(&self, state: &WalletState) -> usize {
///         999  // This would bypass the runtime check and cause crashes
///     }
///
///     fn learn(&mut self, reward: f32) {
///         // This would bypass NaN/Infinity checks
///     }
///
///     // ...
/// }
/// ```
///
/// ## Safety Guarantees
///
/// The public methods provide the following runtime checks:
/// - `select_action()`: Validates returned action is in [0, 5]
/// - `learn()`: Validates reward is finite (not NaN or Infinity)
/// - `set_epsilon()`: Validates epsilon is in [0.0, 1.0]
///
/// These checks are **critical** for:
/// - Preventing array out-of-bounds access
/// - Avoiding NaN propagation in neural networks
/// - Maintaining numerical stability
///
pub trait Agent {
    /// Select an action based on the current state
    ///
    /// # Arguments
    /// * `state` - The current wallet state
    ///
    /// # Returns
    /// The index of the selected action (0-5)
    ///
    /// # Panics
    /// The default implementation panics if the returned action is >= 6
    fn select_action(&self, state: &WalletState) -> usize {
        let action = self.select_action_impl(state);
        assert!(
            action < NUM_ACTIONS,
            "select_action returned invalid action: {action} (must be 0-5)"
        );
        action
    }

    /// Internal implementation of `select_action` (to be overridden)
    fn select_action_impl(&self, state: &WalletState) -> usize;

    /// Update the agent's knowledge based on reward
    ///
    /// # Arguments
    /// * `reward` - The reward received for the last action
    ///
    /// # Panics
    /// The default implementation panics if reward is not finite
    fn learn(&mut self, reward: f32) {
        assert!(
            reward.is_finite(),
            "learn() received invalid reward: {reward} (must be finite)"
        );
        self.learn_impl(reward);
    }

    /// Internal implementation of learn (to be overridden)
    fn learn_impl(&mut self, reward: f32);

    /// Get the current exploration rate (epsilon)
    fn epsilon(&self) -> f32;

    /// Set the exploration rate
    ///
    /// # Panics
    /// The default implementation panics if epsilon is not in [0.0, 1.0]
    fn set_epsilon(&mut self, epsilon: f32) {
        assert!(
            (0.0..=1.0).contains(&epsilon),
            "set_epsilon received invalid value: {epsilon} (must be in [0.0, 1.0])"
        );
        self.set_epsilon_impl(epsilon);
    }

    /// Internal implementation of `set_epsilon` (to be overridden)
    fn set_epsilon_impl(&mut self, epsilon: f32);
}

/// Trait for sandbox environments that simulate battles
pub trait Sandbox {
    /// Reset the sandbox to initial state
    fn reset(&mut self);

    /// Get the current wallet state
    fn state(&self) -> &WalletState;

    /// Simulate a battle between attack and defense
    ///
    /// # Arguments
    /// * `attack` - The attack type to execute
    /// * `defense` - The defense action to take
    ///
    /// # Returns
    /// The result of the battle
    fn battle(&mut self, attack: AttackType, defense: DefenseAction) -> BattleResult;
}

/// Trait for models that can be saved and loaded
pub trait SaveableModel {
    /// Save the model to a file
    ///
    /// # Arguments
    /// * `path` - Path to save the model to
    ///
    /// # Errors
    /// Returns an error if saving fails
    fn save(&self, path: &str) -> Result<()>;

    /// Load a model from a file
    ///
    /// # Arguments
    /// * `path` - Path to load the model from
    ///
    /// # Returns
    /// A new instance of the model
    ///
    /// # Errors
    /// Returns an error if loading fails
    fn load(path: &str) -> Result<Self>
    where
        Self: Sized;
}

/// Trait for components that can be configured
pub trait Configurable {
    /// The configuration type for this component
    type Config;

    /// Create a new instance from configuration
    ///
    /// # Arguments
    /// * `config` - The configuration to use
    ///
    /// # Returns
    /// A new instance configured with the given settings
    ///
    /// # Errors
    /// Returns an error if configuration is invalid
    fn from_config(config: Self::Config) -> Result<Self>
    where
        Self: Sized;

    /// Validate the configuration
    ///
    /// # Arguments
    /// * `config` - The configuration to validate
    ///
    /// # Errors
    /// Returns an error if configuration is invalid
    fn validate_config(config: &Self::Config) -> Result<()>;
}

/// Trait for metrics collection during training
pub trait MetricsCollector {
    /// Record a training metric
    ///
    /// # Arguments
    /// * `name` - Name of the metric
    /// * `value` - Value of the metric
    /// * `step` - Training step number
    fn record(&mut self, name: &str, value: f64, step: usize);

    /// Get the average of a metric over recent steps
    ///
    /// # Arguments
    /// * `name` - Name of the metric
    /// * `window` - Number of recent steps to average over
    ///
    /// # Returns
    /// The average value, or None if no data exists
    fn average(&self, name: &str, window: usize) -> Option<f64>;

    /// Clear all recorded metrics
    fn clear(&mut self);
}

#[cfg(test)]
mod tests {
    use super::*;

    // Mock implementations for testing
    struct MockAgent {
        epsilon: f32,
    }

    impl Agent for MockAgent {
        fn select_action_impl(&self, _state: &WalletState) -> usize {
            0
        }

        fn learn_impl(&mut self, _reward: f32) {}

        fn epsilon(&self) -> f32 {
            self.epsilon
        }

        fn set_epsilon_impl(&mut self, epsilon: f32) {
            self.epsilon = epsilon;
        }
    }

    #[test]
    fn test_agent_epsilon() {
        let mut agent = MockAgent { epsilon: 1.0 };
        assert_eq!(agent.epsilon(), 1.0);

        agent.set_epsilon(0.5);
        assert_eq!(agent.epsilon(), 0.5);
    }

    #[test]
    #[should_panic(expected = "select_action returned invalid action")]
    fn test_agent_rejects_invalid_action() {
        struct BadAgent;
        impl Agent for BadAgent {
            fn select_action_impl(&self, _state: &WalletState) -> usize {
                999 // Invalid action
            }
            fn learn_impl(&mut self, _reward: f32) {}
            fn epsilon(&self) -> f32 {
                0.5
            }
            fn set_epsilon_impl(&mut self, _epsilon: f32) {}
        }

        let agent = BadAgent;
        let state = WalletState::default();
        agent.select_action(&state); // Should panic
    }

    #[test]
    #[should_panic(expected = "learn() received invalid reward")]
    fn test_agent_rejects_nan_reward() {
        let mut agent = MockAgent { epsilon: 1.0 };
        agent.learn(f32::NAN); // Should panic
    }

    #[test]
    #[should_panic(expected = "set_epsilon received invalid value")]
    fn test_agent_rejects_invalid_epsilon() {
        let mut agent = MockAgent { epsilon: 1.0 };
        agent.set_epsilon(1.5); // Should panic
    }

    // ============================================
    // 增加覆盖率的测试
    // ============================================

    #[test]
    fn test_agent_learn() {
        let mut agent = MockAgent { epsilon: 1.0 };

        // Test valid rewards
        agent.learn(10.0);
        agent.learn(-5.0);
        agent.learn(0.0);
    }

    #[test]
    fn test_agent_select_action() {
        let agent = MockAgent { epsilon: 0.5 };
        let state = WalletState::default();

        let action = agent.select_action(&state);
        assert!(action < 6);
    }

    #[test]
    #[should_panic(expected = "learn() received invalid reward")]
    fn test_agent_rejects_infinite_reward() {
        let mut agent = MockAgent { epsilon: 1.0 };
        agent.learn(f32::INFINITY);
    }

    #[test]
    #[should_panic(expected = "learn() received invalid reward")]
    fn test_agent_rejects_neg_infinite_reward() {
        let mut agent = MockAgent { epsilon: 1.0 };
        agent.learn(f32::NEG_INFINITY);
    }

    #[test]
    #[should_panic(expected = "set_epsilon received invalid value")]
    fn test_agent_rejects_negative_epsilon() {
        let mut agent = MockAgent { epsilon: 1.0 };
        agent.set_epsilon(-0.1);
    }

    #[test]
    fn test_agent_epsilon_boundaries() {
        let mut agent = MockAgent { epsilon: 1.0 };

        // Test boundary values
        agent.set_epsilon(0.0); // Min
        assert_eq!(agent.epsilon(), 0.0);

        agent.set_epsilon(1.0); // Max
        assert_eq!(agent.epsilon(), 1.0);

        agent.set_epsilon(0.5); // Middle
        assert_eq!(agent.epsilon(), 0.5);
    }
}
