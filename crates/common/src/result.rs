//! Battle and episode result types

use crate::{Error, Result};
use serde::{Deserialize, Deserializer, Serialize};

/// Battle outcome
///
/// # Safety and Validation
/// All fields are public. Always use `BattleResult::new()` for creation from untrusted
/// sources, or call `validate()` after construction.
///
/// ⚠️ **WARNING**: Direct field modification after validation can create invalid states.
#[derive(Debug, Clone, Serialize)]
pub struct BattleResult {
    pub attack_success: bool,
    pub funds_stolen: f64,
    pub detection_time_ms: f64,
    pub false_positive: bool,
}

// Custom Deserialize implementation with validation
impl<'de> Deserialize<'de> for BattleResult {
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        #[derive(Deserialize)]
        struct BattleResultHelper {
            attack_success: bool,
            funds_stolen: f64,
            detection_time_ms: f64,
            false_positive: bool,
        }

        let helper = BattleResultHelper::deserialize(deserializer)?;

        let result = Self {
            attack_success: helper.attack_success,
            funds_stolen: helper.funds_stolen,
            detection_time_ms: helper.detection_time_ms,
            false_positive: helper.false_positive,
        };

        // Validate after deserialization
        result
            .validate()
            .map_err(|e| serde::de::Error::custom(e.to_string()))?;

        Ok(result)
    }
}

impl BattleResult {
    /// Creates a new battle result with validation
    ///
    /// # Arguments
    /// * `attack_success` - Whether the attack succeeded
    /// * `funds_stolen` - Amount of funds stolen (must be non-negative and finite)
    /// * `detection_time_ms` - Detection time in milliseconds (must be non-negative and finite)
    /// * `false_positive` - Whether this was a false positive detection
    ///
    /// # Errors
    /// Returns an error if any value is invalid
    pub fn new(
        attack_success: bool,
        funds_stolen: f64,
        detection_time_ms: f64,
        false_positive: bool,
    ) -> Result<Self> {
        let result = Self {
            attack_success,
            funds_stolen,
            detection_time_ms,
            false_positive,
        };

        result.validate()?;
        Ok(result)
    }

    /// Creates a battle result without validation (for internal use only)
    ///
    /// # Visibility
    /// This function is intentionally `pub(crate)` to prevent external code
    /// from bypassing validation. Use `new()` or `Default::default()` instead.
    #[allow(dead_code)]
    pub(crate) const fn new_unchecked(
        attack_success: bool,
        funds_stolen: f64,
        detection_time_ms: f64,
        false_positive: bool,
    ) -> Self {
        Self {
            attack_success,
            funds_stolen,
            detection_time_ms,
            false_positive,
        }
    }

    /// Validates the battle result for correctness
    ///
    /// # Errors
    /// Returns an error if:
    /// - `funds_stolen` is not finite or negative
    /// - `detection_time_ms` is not finite or negative
    /// - attack failed but `funds_stolen` > 0 (logic contradiction)
    pub fn validate(&self) -> Result<()> {
        // Validate funds_stolen
        if !self.funds_stolen.is_finite() {
            return Err(Error::InvalidStateError(
                "funds_stolen must be finite (not NaN or Infinity)".to_string(),
            ));
        }
        if self.funds_stolen < 0.0 {
            return Err(Error::InvalidStateError(
                "funds_stolen cannot be negative".to_string(),
            ));
        }

        // Validate detection_time_ms
        if !self.detection_time_ms.is_finite() {
            return Err(Error::InvalidStateError(
                "detection_time_ms must be finite".to_string(),
            ));
        }
        if self.detection_time_ms < 0.0 {
            return Err(Error::InvalidStateError(
                "detection_time_ms cannot be negative".to_string(),
            ));
        }

        // Logic consistency: if attack failed, no funds should be stolen
        // Use epsilon to avoid floating point precision issues
        if !self.attack_success && self.funds_stolen > crate::constants::EPSILON {
            return Err(Error::InvalidStateError(
                "attack failed but funds_stolen > 0 (logic contradiction)".to_string(),
            ));
        }

        Ok(())
    }
}

impl Default for BattleResult {
    fn default() -> Self {
        Self {
            attack_success: false,
            funds_stolen: 0.0,
            detection_time_ms: 0.0,
            false_positive: false,
        }
    }
}

/// Who won the episode
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Winner {
    /// Attack agent won
    Attacker,
    /// Defense agent won
    Defender,
    /// Draw (rare)
    Draw,
}

impl Winner {
    /// Returns the name of the winner as a string
    #[must_use]
    pub const fn name(&self) -> &'static str {
        match self {
            Self::Attacker => "Attacker",
            Self::Defender => "Defender",
            Self::Draw => "Draw",
        }
    }
}

/// Training episode result
///
/// # Safety and Validation
/// All fields are public. Always use `EpisodeResult::new()` for creation from untrusted
/// sources to ensure validation.
///
/// ⚠️ **WARNING**: Direct field modification after validation can create invalid states.
#[derive(Debug, Clone)]
pub struct EpisodeResult {
    pub episode_id: usize,
    pub winner: Winner,
    pub attack_reward: f32,
    pub defense_reward: f32,
    pub battle_result: BattleResult,
}

impl EpisodeResult {
    /// Creates a new episode result with validation
    ///
    /// # Errors
    /// Returns an error if any reward is not finite or `battle_result` is invalid
    pub fn new(
        episode_id: usize,
        winner: Winner,
        attack_reward: f32,
        defense_reward: f32,
        battle_result: BattleResult,
    ) -> Result<Self> {
        // Validate rewards
        if !attack_reward.is_finite() {
            return Err(Error::InvalidStateError(
                "attack_reward must be finite".to_string(),
            ));
        }
        if !defense_reward.is_finite() {
            return Err(Error::InvalidStateError(
                "defense_reward must be finite".to_string(),
            ));
        }

        // Validate battle_result
        battle_result.validate()?;

        Ok(Self {
            episode_id,
            winner,
            attack_reward,
            defense_reward,
            battle_result,
        })
    }

    /// Creates an episode result without validation (for internal use only)
    ///
    /// # Visibility
    /// This function is intentionally `pub(crate)` to prevent external code
    /// from bypassing validation. Use `new()` or `Default::default()` instead.
    #[allow(dead_code)]
    pub(crate) const fn new_unchecked(
        episode_id: usize,
        winner: Winner,
        attack_reward: f32,
        defense_reward: f32,
        battle_result: BattleResult,
    ) -> Self {
        Self {
            episode_id,
            winner,
            attack_reward,
            defense_reward,
            battle_result,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // ============================================
    // BattleResult tests
    // ============================================

    #[test]
    fn test_battle_result_new_valid() {
        let result = BattleResult::new(true, 50.0, 1.5, false).unwrap();
        assert_eq!(result.attack_success, true);
        assert_eq!(result.funds_stolen, 50.0);
    }

    #[test]
    fn test_battle_result_rejects_negative_funds() {
        let result = BattleResult::new(true, -50.0, 1.0, false);
        assert!(result.is_err());
    }

    #[test]
    fn test_battle_result_rejects_nan_funds() {
        let result = BattleResult::new(true, f64::NAN, 1.0, false);
        assert!(result.is_err());
    }

    #[test]
    fn test_battle_result_rejects_infinite_funds() {
        let result = BattleResult::new(true, f64::INFINITY, 1.0, false);
        assert!(result.is_err());
    }

    #[test]
    fn test_battle_result_rejects_negative_time() {
        let result = BattleResult::new(true, 50.0, -1.0, false);
        assert!(result.is_err());
    }

    #[test]
    fn test_battle_result_rejects_logic_contradiction() {
        // Attack failed but funds stolen
        let result = BattleResult::new(false, 50.0, 1.0, false);
        assert!(result.is_err());
    }

    #[test]
    fn test_battle_result_accepts_defense_success() {
        // Attack failed, no funds stolen (valid)
        let result = BattleResult::new(false, 0.0, 1.0, false).unwrap();
        assert!(!result.attack_success);
        assert_eq!(result.funds_stolen, 0.0);
    }

    #[test]
    fn test_battle_result_default() {
        let result = BattleResult::default();
        assert!(result.validate().is_ok());
    }

    // ============================================
    // EpisodeResult tests
    // ============================================

    #[test]
    fn test_episode_result_new_valid() {
        let battle = BattleResult::default();
        let result = EpisodeResult::new(1, Winner::Defender, 10.0, -5.0, battle).unwrap();
        assert_eq!(result.episode_id, 1);
        assert_eq!(result.winner, Winner::Defender);
    }

    #[test]
    fn test_episode_result_rejects_nan_reward() {
        let battle = BattleResult::default();
        let result = EpisodeResult::new(1, Winner::Attacker, f32::NAN, 10.0, battle);
        assert!(result.is_err());
    }

    #[test]
    fn test_episode_result_rejects_infinite_reward() {
        let battle = BattleResult::default();
        let result = EpisodeResult::new(1, Winner::Defender, 10.0, f32::INFINITY, battle);
        assert!(result.is_err());
    }

    #[test]
    fn test_winner_name() {
        assert_eq!(Winner::Attacker.name(), "Attacker");
        assert_eq!(Winner::Defender.name(), "Defender");
        assert_eq!(Winner::Draw.name(), "Draw");
    }

    // ============================================
    // Deserialization security tests
    // ============================================

    #[test]
    fn test_deserialize_battle_result_valid() {
        let json = r#"{
            "attack_success": true,
            "funds_stolen": 50.0,
            "detection_time_ms": 1.5,
            "false_positive": false
        }"#;

        let result: BattleResult = serde_json::from_str(json).unwrap();
        assert_eq!(result.attack_success, true);
        assert_eq!(result.funds_stolen, 50.0);
    }

    #[test]
    fn test_deserialize_battle_result_rejects_negative_funds() {
        let json = r#"{
            "attack_success": true,
            "funds_stolen": -50.0,
            "detection_time_ms": 1.0,
            "false_positive": false
        }"#;

        let result: serde_json::Result<BattleResult> = serde_json::from_str(json);
        assert!(result.is_err());
    }

    #[test]
    fn test_deserialize_battle_result_rejects_logic_contradiction() {
        let json = r#"{
            "attack_success": false,
            "funds_stolen": 50.0,
            "detection_time_ms": 1.0,
            "false_positive": false
        }"#;

        let result: serde_json::Result<BattleResult> = serde_json::from_str(json);
        assert!(result.is_err());
    }

    // ============================================
    // Thread safety tests
    // ============================================

    #[test]
    fn test_battle_result_is_send_sync() {
        fn assert_send<T: Send>() {}
        fn assert_sync<T: Sync>() {}

        assert_send::<BattleResult>();
        assert_sync::<BattleResult>();
    }

    #[test]
    fn test_winner_is_send_sync() {
        fn assert_send<T: Send>() {}
        fn assert_sync<T: Sync>() {}

        assert_send::<Winner>();
        assert_sync::<Winner>();
    }

    #[test]
    fn test_episode_result_is_send_sync() {
        fn assert_send<T: Send>() {}
        fn assert_sync<T: Sync>() {}

        assert_send::<EpisodeResult>();
        assert_sync::<EpisodeResult>();
    }

    // ============================================
    // 增加覆盖率的测试
    // ============================================

    #[test]
    fn test_battle_result_all_validation_paths() {
        // Test funds_stolen infinity
        assert!(BattleResult::new(true, f64::NEG_INFINITY, 1.0, false).is_err());

        // Test detection_time_ms NaN
        assert!(BattleResult::new(true, 50.0, f64::NAN, false).is_err());

        // Test detection_time_ms infinity
        assert!(BattleResult::new(true, 50.0, f64::INFINITY, false).is_err());
        assert!(BattleResult::new(true, 50.0, f64::NEG_INFINITY, false).is_err());

        // Test attack succeeded with various funds
        assert!(BattleResult::new(true, 0.0, 1.0, false).is_ok());
        assert!(BattleResult::new(true, 100.0, 1.0, false).is_ok());

        // Test with false_positive flag
        assert!(BattleResult::new(false, 0.0, 1.0, true).is_ok());
    }

    #[test]
    fn test_battle_result_clone() {
        let result1 = BattleResult::new(true, 50.0, 1.5, false).unwrap();
        let result2 = result1.clone();

        assert_eq!(result1.attack_success, result2.attack_success);
        assert_eq!(result1.funds_stolen, result2.funds_stolen);
    }

    #[test]
    fn test_battle_result_debug() {
        let result = BattleResult::new(true, 50.0, 1.5, false).unwrap();
        let debug_str = format!("{:?}", result);
        assert!(debug_str.contains("BattleResult"));
    }

    #[test]
    fn test_winner_all_variants() {
        assert_eq!(Winner::Attacker.name(), "Attacker");
        assert_eq!(Winner::Defender.name(), "Defender");
        assert_eq!(Winner::Draw.name(), "Draw");

        // Test equality
        assert_eq!(Winner::Attacker, Winner::Attacker);
        assert_ne!(Winner::Attacker, Winner::Defender);
    }

    #[test]
    fn test_episode_result_clone() {
        let battle = BattleResult::default();
        let result1 = EpisodeResult::new(1, Winner::Defender, 10.0, -5.0, battle).unwrap();
        let result2 = result1.clone();

        assert_eq!(result1.episode_id, result2.episode_id);
        assert_eq!(result1.winner, result2.winner);
    }

    #[test]
    fn test_episode_result_all_winners() {
        let battle = BattleResult::default();

        let attacker_wins =
            EpisodeResult::new(1, Winner::Attacker, 10.0, -10.0, battle.clone()).unwrap();
        assert_eq!(attacker_wins.winner, Winner::Attacker);

        let defender_wins =
            EpisodeResult::new(2, Winner::Defender, -5.0, 10.0, battle.clone()).unwrap();
        assert_eq!(defender_wins.winner, Winner::Defender);

        let draw = EpisodeResult::new(3, Winner::Draw, 0.0, 0.0, battle).unwrap();
        assert_eq!(draw.winner, Winner::Draw);
    }

    #[test]
    fn test_deserialize_battle_result_all_error_paths() {
        // Test NaN in funds_stolen
        let json = r#"{
            "attack_success": true,
            "funds_stolen": "NaN",
            "detection_time_ms": 1.0,
            "false_positive": false
        }"#;
        let result: std::result::Result<BattleResult, serde_json::Error> =
            serde_json::from_str(json);
        assert!(result.is_err());

        // Test negative detection_time_ms
        let json2 = r#"{
            "attack_success": true,
            "funds_stolen": 50.0,
            "detection_time_ms": -1.0,
            "false_positive": false
        }"#;
        let result2: std::result::Result<BattleResult, serde_json::Error> =
            serde_json::from_str(json2);
        assert!(result2.is_err());
    }
}
