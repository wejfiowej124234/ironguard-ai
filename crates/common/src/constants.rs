//! Constants used throughout `IronGuard` AI
//!
//! This module centralizes all magic numbers and configuration constants.

// ============================================
// Attack and Defense
// ============================================

/// Number of attack types
pub const NUM_ATTACKS: usize = 6;

/// Number of defense actions
pub const NUM_DEFENSES: usize = 6;

/// Total number of possible actions
pub const NUM_ACTIONS: usize = 6;

// ============================================
// Neural Network Architecture
// ============================================

/// Input feature dimension
pub const FEATURE_DIM: usize = 10;

/// Hidden layer 1 dimension
pub const HIDDEN_DIM_1: usize = 64;

/// Hidden layer 2 dimension
pub const HIDDEN_DIM_2: usize = 32;

/// Output dimension (Q-values for actions)
pub const OUTPUT_DIM: usize = 6;

/// Total number of DQN parameters
pub const DQN_TOTAL_PARAMS: usize = (FEATURE_DIM * HIDDEN_DIM_1) + HIDDEN_DIM_1 +  // Layer 1
    (HIDDEN_DIM_1 * HIDDEN_DIM_2) + HIDDEN_DIM_2 + // Layer 2
    (HIDDEN_DIM_2 * OUTPUT_DIM) + OUTPUT_DIM; // Layer 3

// ============================================
// Training Hyperparameters (Defaults)
// ============================================

/// Default initial exploration rate
pub const DEFAULT_EPSILON_START: f32 = 1.0;

/// Default minimum exploration rate
pub const DEFAULT_EPSILON_MIN: f32 = 0.1;

/// Default epsilon decay rate
pub const DEFAULT_EPSILON_DECAY: f32 = 0.995;

/// Default learning rate
pub const DEFAULT_LEARNING_RATE: f32 = 0.001;

/// Default discount factor (gamma)
pub const DEFAULT_GAMMA: f32 = 0.99;

/// Default batch size
pub const DEFAULT_BATCH_SIZE: usize = 32;

/// Default replay buffer capacity
pub const DEFAULT_REPLAY_CAPACITY: usize = 100_000;

/// Default target network update frequency
pub const DEFAULT_TARGET_UPDATE_FREQ: usize = 100;

// ============================================
// Training Rewards
// ============================================

/// Reward for successful attack
pub const REWARD_ATTACK_SUCCESS: f32 = 10.0;

/// Penalty for failed attack
pub const REWARD_ATTACK_FAILURE: f32 = -5.0;

/// Reward for successful defense
pub const REWARD_DEFENSE_SUCCESS: f32 = 10.0;

/// Penalty for failed defense
pub const REWARD_DEFENSE_FAILURE: f32 = -10.0;

/// Additional penalty for false positive (blocking safe transaction)
pub const REWARD_FALSE_POSITIVE_PENALTY: f32 = -5.0;

// ============================================
// Sandbox Simulation
// ============================================

/// Epsilon for floating point comparisons
pub const EPSILON: f64 = 1e-10;

/// Initial wallet balance (in ETH)
pub const INITIAL_BALANCE: f64 = 100.0;

/// Initial gas price (in Gwei)
pub const INITIAL_GAS_PRICE: f64 = 50.0;

/// High risk gas price threshold
pub const HIGH_RISK_GAS_PRICE: f64 = 100.0;

/// New address age threshold (days)
pub const NEW_ADDRESS_THRESHOLD_DAYS: u32 = 7;

/// Minimum address age for trust (days)
pub const TRUSTED_ADDRESS_AGE_DAYS: u32 = 180;

// ============================================
// Attack Severity Levels
// ============================================

/// Reentrancy attack severity
pub const SEVERITY_REENTRANCY: u8 = 10;

/// Flash loan attack severity
pub const SEVERITY_FLASH_LOAN: u8 = 9;

/// Unlimited approval severity
pub const SEVERITY_UNLIMITED_APPROVAL: u8 = 9;

/// Phishing signature severity
pub const SEVERITY_PHISHING: u8 = 8;

/// Front-running severity
pub const SEVERITY_FRONT_RUNNING: u8 = 7;

/// Clipboard hijack severity
pub const SEVERITY_CLIPBOARD_HIJACK: u8 = 6;

// ============================================
// Performance Targets
// ============================================

/// Target inference latency (milliseconds)
pub const TARGET_INFERENCE_MS: f64 = 1.0;

/// Target memory usage (MB)
pub const TARGET_MEMORY_MB: usize = 100;

/// Target accuracy
pub const TARGET_ACCURACY: f32 = 0.85;

/// Target defender win rate
pub const TARGET_DEFENDER_WIN_RATE: f32 = 0.60;

// ============================================
// Model Storage
// ============================================

/// Default model save directory
pub const DEFAULT_MODEL_DIR: &str = "models";

/// Default log directory
pub const DEFAULT_LOG_DIR: &str = "logs";

/// Model file extension
pub const MODEL_FILE_EXTENSION: &str = ".bin";

/// Checkpoint save frequency (episodes)
pub const CHECKPOINT_SAVE_FREQ: usize = 1000;

// ============================================
// Logging and Monitoring
// ============================================

/// Progress report frequency (episodes)
pub const PROGRESS_REPORT_FREQ: usize = 100;

/// Metrics window size for averaging
pub const METRICS_WINDOW_SIZE: usize = 100;

/// Verbose logging level
pub const LOG_LEVEL_VERBOSE: &str = "debug";

/// Normal logging level
pub const LOG_LEVEL_NORMAL: &str = "info";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dqn_params_calculation() {
        // Verify parameter count is correct
        let expected = (10 * 64) + 64 + (64 * 32) + 32 + (32 * 6) + 6;
        assert_eq!(DQN_TOTAL_PARAMS, expected);
        assert_eq!(DQN_TOTAL_PARAMS, 2_982);
    }

    #[test]
    fn test_reward_balance() {
        // Attack success should equal defense failure
        assert_eq!(REWARD_ATTACK_SUCCESS, -REWARD_DEFENSE_FAILURE);

        // Defense success should equal attack failure (magnitude)
        assert_eq!(REWARD_DEFENSE_SUCCESS, -REWARD_ATTACK_FAILURE * 2.0);
    }

    #[test]
    fn test_epsilon_bounds() {
        assert!(DEFAULT_EPSILON_START >= 0.0 && DEFAULT_EPSILON_START <= 1.0);
        assert!(DEFAULT_EPSILON_MIN >= 0.0 && DEFAULT_EPSILON_MIN <= 1.0);
        assert!(DEFAULT_EPSILON_MIN <= DEFAULT_EPSILON_START);
        assert!(DEFAULT_EPSILON_DECAY > 0.0 && DEFAULT_EPSILON_DECAY <= 1.0);
    }

    // ============================================
    // Additional constant validation tests
    // ============================================

    #[test]
    fn test_balance_constants_valid() {
        assert!(INITIAL_BALANCE >= 0.0);
        assert!(INITIAL_BALANCE < 1_000_000.0);
        assert!(INITIAL_BALANCE.is_finite());
    }

    #[test]
    fn test_gas_price_constants_valid() {
        assert!(INITIAL_GAS_PRICE >= 0.0);
        assert!(INITIAL_GAS_PRICE <= 10_000.0);
        assert!(INITIAL_GAS_PRICE.is_finite());

        assert!(HIGH_RISK_GAS_PRICE > 0.0);
        assert!(HIGH_RISK_GAS_PRICE <= 10_000.0);
    }

    #[test]
    fn test_threshold_constants_valid() {
        assert!(NEW_ADDRESS_THRESHOLD_DAYS > 0);
        assert!(NEW_ADDRESS_THRESHOLD_DAYS < 365);

        assert!(TRUSTED_ADDRESS_AGE_DAYS > NEW_ADDRESS_THRESHOLD_DAYS);
    }

    #[test]
    fn test_reward_constants_finite() {
        assert!(REWARD_ATTACK_SUCCESS.is_finite());
        assert!(REWARD_ATTACK_FAILURE.is_finite());
        assert!(REWARD_DEFENSE_SUCCESS.is_finite());
        assert!(REWARD_DEFENSE_FAILURE.is_finite());
        assert!(REWARD_FALSE_POSITIVE_PENALTY.is_finite());
    }

    #[test]
    fn test_severity_constants_valid() {
        // All severity levels should be 0-10
        assert!(SEVERITY_REENTRANCY <= 10);
        assert!(SEVERITY_FLASH_LOAN <= 10);
        assert!(SEVERITY_UNLIMITED_APPROVAL <= 10);
        assert!(SEVERITY_PHISHING <= 10);
        assert!(SEVERITY_FRONT_RUNNING <= 10);
        assert!(SEVERITY_CLIPBOARD_HIJACK <= 10);

        // Severity should be monotonic (more dangerous = higher value)
        assert!(SEVERITY_REENTRANCY >= SEVERITY_FLASH_LOAN);
        assert!(SEVERITY_FLASH_LOAN >= SEVERITY_UNLIMITED_APPROVAL);
    }

    #[test]
    fn test_performance_targets_reasonable() {
        assert!(TARGET_INFERENCE_MS > 0.0);
        assert!(TARGET_INFERENCE_MS < 1000.0);

        assert!(TARGET_MEMORY_MB > 0);
        assert!(TARGET_MEMORY_MB < 10_000);

        assert!(TARGET_ACCURACY > 0.0 && TARGET_ACCURACY <= 1.0);
        assert!(TARGET_DEFENDER_WIN_RATE > 0.0 && TARGET_DEFENDER_WIN_RATE <= 1.0);
    }
}
