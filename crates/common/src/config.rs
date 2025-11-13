//! Configuration management for `IronGuard` AI
//!
//! This module provides configuration structures that can be loaded
//! from TOML files and validated.

use crate::{Error, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

/// Training configuration
///
/// # Security Notes
/// All float values are validated for NaN/Infinity during deserialization and validation.
/// All counts have reasonable upper bounds to prevent resource exhaustion.
#[derive(Debug, Clone, Serialize)]
pub struct TrainingConfig {
    /// Number of training episodes
    pub episodes: usize,

    /// Starting exploration rate (epsilon)
    pub epsilon_start: f32,

    /// Minimum exploration rate
    pub epsilon_min: f32,

    /// Epsilon decay rate per episode
    pub epsilon_decay: f32,

    /// Learning rate for optimizer
    pub learning_rate: f32,

    /// Batch size for training
    pub batch_size: usize,

    /// Discount factor (gamma)
    pub gamma: f32,

    /// Target network update frequency
    pub target_update_freq: usize,

    /// Replay buffer capacity
    pub replay_capacity: usize,
}

impl Default for TrainingConfig {
    fn default() -> Self {
        Self {
            episodes: 10_000,
            epsilon_start: 1.0,
            epsilon_min: 0.1,
            epsilon_decay: 0.995,
            learning_rate: 0.001,
            batch_size: 32,
            gamma: 0.99,
            target_update_freq: 100,
            replay_capacity: 100_000,
        }
    }
}

impl<'de> Deserialize<'de> for TrainingConfig {
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        #[derive(Deserialize)]
        struct RawTrainingConfig {
            episodes: usize,
            epsilon_start: f32,
            epsilon_min: f32,
            epsilon_decay: f32,
            learning_rate: f32,
            batch_size: usize,
            gamma: f32,
            target_update_freq: usize,
            replay_capacity: usize,
        }

        let raw = RawTrainingConfig::deserialize(deserializer)?;

        let config = Self {
            episodes: raw.episodes,
            epsilon_start: raw.epsilon_start,
            epsilon_min: raw.epsilon_min,
            epsilon_decay: raw.epsilon_decay,
            learning_rate: raw.learning_rate,
            batch_size: raw.batch_size,
            gamma: raw.gamma,
            target_update_freq: raw.target_update_freq,
            replay_capacity: raw.replay_capacity,
        };

        config.validate().map_err(serde::de::Error::custom)?;
        Ok(config)
    }
}

impl TrainingConfig {
    /// Load configuration from a TOML file
    ///
    /// # Arguments
    /// * `path` - Path to the TOML configuration file
    ///
    /// # Returns
    /// The loaded configuration
    ///
    /// # Errors
    /// Returns an error if the file cannot be read or parsed
    pub fn from_file<P: AsRef<Path>>(path: P) -> Result<Self> {
        let content = fs::read_to_string(path)
            .map_err(|e| Error::ConfigError(format!("Failed to read config file: {e}")))?;

        let config: Self = toml::from_str(&content)
            .map_err(|e| Error::ConfigError(format!("Failed to parse config: {e}")))?;

        // Already validated during deserialization
        Ok(config)
    }

    /// Validate the configuration
    ///
    /// # Errors
    /// Returns an error if any configuration value is invalid
    pub fn validate(&self) -> Result<()> {
        // Validate episodes
        if self.episodes == 0 {
            return Err(Error::ConfigError("episodes must be > 0".to_string()));
        }
        if self.episodes > 10_000_000 {
            return Err(Error::ConfigError(
                "episodes must be <= 10,000,000 (resource limit)".to_string(),
            ));
        }

        // Validate epsilon_start
        if !self.epsilon_start.is_finite() {
            return Err(Error::ConfigError(
                "epsilon_start must be finite (no NaN/Infinity)".to_string(),
            ));
        }
        if !(0.0..=1.0).contains(&self.epsilon_start) {
            return Err(Error::ConfigError(
                "epsilon_start must be in [0.0, 1.0]".to_string(),
            ));
        }

        // Validate epsilon_min
        if !self.epsilon_min.is_finite() {
            return Err(Error::ConfigError(
                "epsilon_min must be finite (no NaN/Infinity)".to_string(),
            ));
        }
        if !(0.0..=self.epsilon_start).contains(&self.epsilon_min) {
            return Err(Error::ConfigError(
                "epsilon_min must be in [0.0, epsilon_start]".to_string(),
            ));
        }

        // Validate epsilon_decay
        if !self.epsilon_decay.is_finite() {
            return Err(Error::ConfigError(
                "epsilon_decay must be finite (no NaN/Infinity)".to_string(),
            ));
        }
        if self.epsilon_decay <= 0.0 || self.epsilon_decay > 1.0 {
            return Err(Error::ConfigError(
                "epsilon_decay must be in (0.0, 1.0]".to_string(),
            ));
        }

        // Validate learning_rate
        if !self.learning_rate.is_finite() {
            return Err(Error::ConfigError(
                "learning_rate must be finite (no NaN/Infinity)".to_string(),
            ));
        }
        if self.learning_rate <= 0.0 {
            return Err(Error::ConfigError("learning_rate must be > 0".to_string()));
        }
        if self.learning_rate > 1.0 {
            return Err(Error::ConfigError(
                "learning_rate must be <= 1.0 (unreasonably high)".to_string(),
            ));
        }

        // Validate batch_size
        if self.batch_size == 0 {
            return Err(Error::ConfigError("batch_size must be > 0".to_string()));
        }
        if self.batch_size > 10_000 {
            return Err(Error::ConfigError(
                "batch_size must be <= 10,000 (resource limit)".to_string(),
            ));
        }

        // Validate gamma
        if !self.gamma.is_finite() {
            return Err(Error::ConfigError(
                "gamma must be finite (no NaN/Infinity)".to_string(),
            ));
        }
        if !(0.0..=1.0).contains(&self.gamma) {
            return Err(Error::ConfigError(
                "gamma must be in [0.0, 1.0]".to_string(),
            ));
        }

        // Validate target_update_freq
        if self.target_update_freq == 0 {
            return Err(Error::ConfigError(
                "target_update_freq must be > 0".to_string(),
            ));
        }
        if self.target_update_freq > 1_000_000 {
            return Err(Error::ConfigError(
                "target_update_freq must be <= 1,000,000".to_string(),
            ));
        }

        // Validate replay_capacity
        if self.replay_capacity == 0 {
            return Err(Error::ConfigError(
                "replay_capacity must be > 0".to_string(),
            ));
        }
        if self.replay_capacity > 10_000_000 {
            return Err(Error::ConfigError(
                "replay_capacity must be <= 10,000,000 (resource limit)".to_string(),
            ));
        }

        Ok(())
    }

    /// Save configuration to a TOML file
    ///
    /// # Arguments
    /// * `path` - Path where to save the configuration
    ///
    /// # Errors
    /// Returns an error if the file cannot be written
    pub fn save<P: AsRef<Path>>(&self, path: P) -> Result<()> {
        let content = toml::to_string_pretty(self)
            .map_err(|e| Error::SerializationError(format!("Failed to serialize config: {e}")))?;

        fs::write(path, content)
            .map_err(|e| Error::IoError(format!("Failed to write config file: {e}")))?;

        Ok(())
    }
}

/// Inference configuration (for production use)
///
/// # Security Notes
/// All float values are validated for NaN/Infinity during deserialization.
#[derive(Debug, Clone, Serialize)]
pub struct InferenceConfig {
    /// Model file path
    pub model_path: String,

    /// Risk threshold for blocking transactions
    pub risk_threshold: f32,

    /// Enable detailed logging
    pub verbose: bool,
}

impl Default for InferenceConfig {
    fn default() -> Self {
        Self {
            model_path: "models/defender.bin".to_string(),
            risk_threshold: 0.7,
            verbose: false,
        }
    }
}

impl<'de> Deserialize<'de> for InferenceConfig {
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        #[derive(Deserialize)]
        struct RawInferenceConfig {
            model_path: String,
            risk_threshold: f32,
            verbose: bool,
        }

        let raw = RawInferenceConfig::deserialize(deserializer)?;

        let config = Self {
            model_path: raw.model_path,
            risk_threshold: raw.risk_threshold,
            verbose: raw.verbose,
        };

        config.validate().map_err(serde::de::Error::custom)?;
        Ok(config)
    }
}

impl InferenceConfig {
    /// Load configuration from a TOML file
    ///
    /// # Errors
    /// Returns an error if the file cannot be read, parsed, or validation fails
    pub fn from_file<P: AsRef<Path>>(path: P) -> Result<Self> {
        let content = fs::read_to_string(path)
            .map_err(|e| Error::ConfigError(format!("Failed to read config file: {e}")))?;

        let config: Self = toml::from_str(&content)
            .map_err(|e| Error::ConfigError(format!("Failed to parse config: {e}")))?;

        // Already validated during deserialization
        Ok(config)
    }

    /// Validate the configuration
    ///
    /// # Errors
    /// Returns an error if any path validation fails or `risk_threshold` is invalid
    pub fn validate(&self) -> Result<()> {
        if self.model_path.is_empty() {
            return Err(Error::ConfigError("model_path cannot be empty".to_string()));
        }

        // Prevent absolute paths (both Unix and Windows)
        if self.model_path.starts_with('/') || self.model_path.starts_with('\\') {
            return Err(Error::ConfigError(
                "model_path cannot be an absolute path".to_string(),
            ));
        }

        // Prevent Windows absolute paths (e.g., C:\, D:\)
        if self.model_path.len() >= 2 {
            let chars: Vec<char> = self.model_path.chars().collect();
            if chars.len() >= 2 && chars[0].is_ascii_alphabetic() && chars[1] == ':' {
                return Err(Error::ConfigError(
                    "model_path cannot be a Windows absolute path".to_string(),
                ));
            }
        }

        // Prevent path traversal attacks (including encoded variants)
        if self.model_path.contains("..")
            || self.model_path.contains("%2e%2e")
            || self.model_path.contains("%2E%2E")
        {
            return Err(Error::ConfigError(
                "model_path cannot contain '..' (path traversal)".to_string(),
            ));
        }

        // Restrict to models directory
        if !self.model_path.starts_with("models/") && !self.model_path.starts_with("models\\") {
            return Err(Error::ConfigError(
                "model_path must start with 'models/' directory".to_string(),
            ));
        }

        // Check for null bytes
        if self.model_path.contains('\0') {
            return Err(Error::ConfigError(
                "model_path contains null byte".to_string(),
            ));
        }

        // Reasonable length limit
        if self.model_path.len() > 4096 {
            return Err(Error::ConfigError(
                "model_path must be <= 4096 characters".to_string(),
            ));
        }

        if !self.risk_threshold.is_finite() {
            return Err(Error::ConfigError(
                "risk_threshold must be finite (no NaN/Infinity)".to_string(),
            ));
        }

        if !(0.0..=1.0).contains(&self.risk_threshold) {
            return Err(Error::ConfigError(
                "risk_threshold must be in [0.0, 1.0]".to_string(),
            ));
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_training_config() {
        let config = TrainingConfig::default();
        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_invalid_epsilon() {
        let mut config = TrainingConfig::default();
        config.epsilon_start = 1.5;
        assert!(config.validate().is_err());
    }

    #[test]
    fn test_invalid_episodes() {
        let mut config = TrainingConfig::default();
        config.episodes = 0;
        assert!(config.validate().is_err());
    }

    #[test]
    fn test_config_serialization() {
        let config = TrainingConfig::default();
        let toml_str = toml::to_string(&config).unwrap();
        let parsed: TrainingConfig = toml::from_str(&toml_str).unwrap();
        assert_eq!(config.episodes, parsed.episodes);
    }

    #[test]
    fn test_training_config_nan_rejection() {
        let toml_str = r#"
            episodes = 1000
            epsilon_start = "nan"
            epsilon_min = 0.1
            epsilon_decay = 0.995
            learning_rate = 0.001
            batch_size = 32
            gamma = 0.99
            target_update_freq = 100
            replay_capacity = 10000
        "#;

        let result: Result<TrainingConfig> = toml::from_str(toml_str).map_err(|e| e.into());
        assert!(result.is_err());
    }

    #[test]
    fn test_training_config_resource_limits() {
        let mut config = TrainingConfig::default();

        // Test episodes limit
        config.episodes = 20_000_000;
        assert!(config.validate().is_err());

        config.episodes = 1000;

        // Test batch_size limit
        config.batch_size = 20_000;
        assert!(config.validate().is_err());

        config.batch_size = 32;

        // Test replay_capacity limit
        config.replay_capacity = 20_000_000;
        assert!(config.validate().is_err());

        config.replay_capacity = 10_000;
        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_inference_config_path_traversal() {
        let mut config = InferenceConfig::default();

        config.model_path = "../../../etc/passwd".to_string();
        assert!(config.validate().is_err());

        config.model_path = "models/valid.bin".to_string();
        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_inference_config_path_length() {
        let mut config = InferenceConfig::default();

        config.model_path = "a".repeat(5000);
        assert!(config.validate().is_err());

        config.model_path = "models/valid.bin".to_string();
        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_inference_config_risk_threshold() {
        let mut config = InferenceConfig::default();

        config.risk_threshold = 1.5;
        assert!(config.validate().is_err());

        config.risk_threshold = 0.7;
        assert!(config.validate().is_ok());
    }

    // ============================================
    // Thread safety tests
    // ============================================

    #[test]
    fn test_training_config_is_send_sync() {
        fn assert_send<T: Send>() {}
        fn assert_sync<T: Sync>() {}

        assert_send::<TrainingConfig>();
        assert_sync::<TrainingConfig>();
    }

    #[test]
    fn test_inference_config_is_send_sync() {
        fn assert_send<T: Send>() {}
        fn assert_sync<T: Sync>() {}

        assert_send::<InferenceConfig>();
        assert_sync::<InferenceConfig>();
    }

    // ============================================
    // AUDIT5-004: Path traversal protection tests
    // ============================================

    #[test]
    fn test_inference_config_rejects_unix_absolute_path() {
        let mut config = InferenceConfig::default();
        config.model_path = "/etc/passwd".to_string();
        assert!(config.validate().is_err());
    }

    #[test]
    fn test_inference_config_rejects_windows_absolute_path() {
        let mut config = InferenceConfig::default();
        config.model_path = "C:\\Windows\\System32\\config".to_string();
        assert!(config.validate().is_err());
    }

    #[test]
    fn test_inference_config_rejects_path_not_in_models_dir() {
        let mut config = InferenceConfig::default();
        config.model_path = "configs/attack.bin".to_string();
        assert!(config.validate().is_err());
    }

    #[test]
    fn test_inference_config_rejects_encoded_traversal() {
        let mut config = InferenceConfig::default();
        config.model_path = "models/%2e%2e/etc/passwd".to_string();
        assert!(config.validate().is_err());
    }

    #[test]
    fn test_inference_config_rejects_null_byte() {
        let mut config = InferenceConfig::default();
        config.model_path = "models/test\0.bin".to_string();
        assert!(config.validate().is_err());
    }

    #[test]
    fn test_inference_config_accepts_valid_model_path() {
        let mut config = InferenceConfig::default();
        config.model_path = "models/defender.bin".to_string();
        assert!(config.validate().is_ok());

        config.model_path = "models/subdir/attack.bin".to_string();
        assert!(config.validate().is_ok());
    }

    // ============================================
    // 增加覆盖率的测试
    // ============================================

    #[test]
    fn test_training_config_all_validation_errors() {
        let mut config = TrainingConfig::default();

        // Test epsilon_start out of range
        config.epsilon_start = -0.1;
        assert!(config.validate().is_err());
        config.epsilon_start = 1.5;
        assert!(config.validate().is_err());
        config.epsilon_start = 1.0;

        // Test epsilon_min > epsilon_start
        config.epsilon_min = 1.1;
        assert!(config.validate().is_err());
        config.epsilon_min = 0.1;

        // Test epsilon_decay out of range
        config.epsilon_decay = 0.0;
        assert!(config.validate().is_err());
        config.epsilon_decay = 1.1;
        assert!(config.validate().is_err());
        config.epsilon_decay = 0.995;

        // Test learning_rate negative or too high
        config.learning_rate = -0.001;
        assert!(config.validate().is_err());
        config.learning_rate = 2.0;
        assert!(config.validate().is_err());
        config.learning_rate = 0.001;

        // Test batch_size zero
        config.batch_size = 0;
        assert!(config.validate().is_err());
        config.batch_size = 32;

        // Test gamma out of range
        config.gamma = -0.1;
        assert!(config.validate().is_err());
        config.gamma = 1.1;
        assert!(config.validate().is_err());
        config.gamma = 0.99;

        // Test target_update_freq zero or too large
        config.target_update_freq = 0;
        assert!(config.validate().is_err());
        config.target_update_freq = 2_000_000;
        assert!(config.validate().is_err());
        config.target_update_freq = 100;

        // Test replay_capacity zero or too large
        config.replay_capacity = 0;
        assert!(config.validate().is_err());
        config.replay_capacity = 20_000_000;
        assert!(config.validate().is_err());
        config.replay_capacity = 100_000;

        // Should pass now
        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_training_config_all_nan_checks() {
        let mut config = TrainingConfig::default();

        config.epsilon_start = f32::NAN;
        assert!(config.validate().is_err());
        config.epsilon_start = f32::INFINITY;
        assert!(config.validate().is_err());
        config.epsilon_start = f32::NEG_INFINITY;
        assert!(config.validate().is_err());
        config.epsilon_start = 1.0;

        config.epsilon_min = f32::NAN;
        assert!(config.validate().is_err());
        config.epsilon_min = 0.1;

        config.epsilon_decay = f32::NAN;
        assert!(config.validate().is_err());
        config.epsilon_decay = 0.995;

        config.learning_rate = f32::NAN;
        assert!(config.validate().is_err());
        config.learning_rate = 0.001;

        config.gamma = f32::NAN;
        assert!(config.validate().is_err());
        config.gamma = 0.99;

        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_training_config_save_and_load() {
        use std::fs;
        let config = TrainingConfig::default();

        // Save config
        let result = config.save("test_training_config.toml");
        assert!(result.is_ok());

        // Load config
        let loaded = TrainingConfig::from_file("test_training_config.toml");
        assert!(loaded.is_ok());
        let loaded = loaded.unwrap();
        assert_eq!(loaded.episodes, config.episodes);
        assert_eq!(loaded.batch_size, config.batch_size);

        // Cleanup
        let _ = fs::remove_file("test_training_config.toml");
    }

    #[test]
    fn test_inference_config_empty_model_path() {
        let mut config = InferenceConfig::default();
        config.model_path = "".to_string();
        assert!(config.validate().is_err());
    }

    #[test]
    fn test_inference_config_all_nan_checks() {
        let mut config = InferenceConfig::default();

        config.risk_threshold = f32::NAN;
        assert!(config.validate().is_err());

        config.risk_threshold = f32::INFINITY;
        assert!(config.validate().is_err());

        config.risk_threshold = f32::NEG_INFINITY;
        assert!(config.validate().is_err());

        config.risk_threshold = 0.7;
        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_default_configs_are_valid() {
        let training = TrainingConfig::default();
        assert!(training.validate().is_ok());

        let inference = InferenceConfig::default();
        assert!(inference.validate().is_ok());
    }

    #[test]
    fn test_training_config_invalid_file_read() {
        let result = TrainingConfig::from_file("nonexistent_file.toml");
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), Error::ConfigError(_)));
    }

    #[test]
    fn test_inference_config_from_file_invalid() {
        let result = InferenceConfig::from_file("nonexistent_inference.toml");
        assert!(result.is_err());
    }

    #[test]
    fn test_training_config_batch_size_limit() {
        let mut config = TrainingConfig::default();
        config.batch_size = 15_000;
        assert!(config.validate().is_err());
    }

    #[test]
    fn test_all_epsilon_nan_infinity() {
        let mut config = TrainingConfig::default();

        config.epsilon_min = f32::INFINITY;
        assert!(config.validate().is_err());
        config.epsilon_min = 0.1;

        config.epsilon_decay = f32::INFINITY;
        assert!(config.validate().is_err());
        config.epsilon_decay = 0.995;

        config.learning_rate = f32::INFINITY;
        assert!(config.validate().is_err());
        config.learning_rate = 0.001;

        config.gamma = f32::INFINITY;
        assert!(config.validate().is_err());
        config.gamma = 0.99;

        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_inference_config_risk_threshold_nan() {
        let mut config = InferenceConfig::default();
        config.risk_threshold = f32::NAN;
        assert!(config.validate().is_err());
    }

    #[test]
    fn test_inference_config_backslash_path() {
        let mut config = InferenceConfig::default();
        config.model_path = "\\etc\\passwd".to_string();
        assert!(config.validate().is_err());

        config.model_path = "models\\defender.bin".to_string();
        assert!(config.validate().is_ok());
    }
}
