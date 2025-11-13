//! Wallet state representation

use crate::constants::{
    EPSILON, FEATURE_DIM, HIGH_RISK_GAS_PRICE, INITIAL_BALANCE, INITIAL_GAS_PRICE,
    NEW_ADDRESS_THRESHOLD_DAYS,
};
use crate::{Error, Result};
use serde::{Deserialize, Deserializer, Serialize};

/// Wallet state for RL training
///
/// # Safety and Validation
/// All fields are public for performance and ease of use. However, when creating
/// instances from untrusted sources, always use `WalletState::new()` which validates
/// inputs, or call `validate()` after construction.
///
/// ⚠️ **IMPORTANT**: Do NOT modify fields directly after validation. Direct field
/// modification bypasses all safety checks and can create invalid states. If you need
/// to modify a validated state, create a new instance using `new()` or call `validate()`
/// after modifications.
///
/// ## Example of UNSAFE usage:
/// ```rust,ignore
/// let mut state = WalletState::new(100.0, 50.0, 10.0, false, 5, 0, 365, false).unwrap();
/// // ❌ DO NOT DO THIS - bypasses validation
/// state.balance = f64::NAN;  // Creates invalid state!
/// ```
///
/// ## Example of SAFE usage:
/// ```rust
/// use common::WalletState;
/// # fn main() -> Result<(), Box<dyn std::error::Error>> {
/// // ✅ Safe: create new validated instance
/// let state1 = WalletState::new(100.0, 50.0, 10.0, false, 5, 0, 365, false)?;
///
/// // ✅ Safe: if you need to "modify", create a new instance
/// let state2 = WalletState::new(200.0, 50.0, 20.0, false, 5, 0, 365, false)?;
/// # Ok(())
/// # }
/// ```
///
/// # Fields
/// - `balance`: Wallet balance in ETH (must be 0.0 - 1,000,000.0)
/// - `gas_price`: Gas price in Gwei (must be 0.0 - 10,000.0)
/// - `value`: Transaction value in ETH (must be 0.0 - balance)
/// - `contract_interaction`: Whether this is a contract interaction
/// - `recent_tx_count`: Number of recent transactions
/// - `approval_count`: Number of token approvals
/// - `to_address_age`: Age of recipient address in days (max: 36,500 = 100 years)
/// - `to_address_is_contract`: Whether recipient is a contract
///
/// # Field Limits
/// The following limits are enforced during validation:
/// - `balance`: [0.0, 1,000,000.0] ETH
/// - `gas_price`: [0.0, 10,000.0] Gwei
/// - `value`: [0.0, balance]
/// - `recent_tx_count`: [0, 1,000,000]
/// - `approval_count`: [0, 100,000]
/// - `to_address_age`: [0, 36,500] days (100 years)
///
/// # Examples
/// ```
/// use common::WalletState;
///
/// // Recommended: use new() with validation
/// let state = WalletState::new(100.0, 50.0, 10.0, false, 5, 0, 365, false).unwrap();
///
/// // Safe default: always valid
/// let state = WalletState::default();
///
/// // Access features
/// let features = state.to_features();
/// let risk = state.risk_score();
/// ```
#[derive(Debug, Clone, Serialize)]
pub struct WalletState {
    pub balance: f64,
    pub gas_price: f64,
    pub value: f64,
    pub contract_interaction: bool,
    pub recent_tx_count: u32,
    pub approval_count: u32,
    pub to_address_age: u32,
    pub to_address_is_contract: bool,
}

// Custom Deserialize implementation with validation
impl<'de> Deserialize<'de> for WalletState {
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        #[derive(Deserialize)]
        struct WalletStateHelper {
            balance: f64,
            gas_price: f64,
            value: f64,
            contract_interaction: bool,
            recent_tx_count: u32,
            approval_count: u32,
            to_address_age: u32,
            to_address_is_contract: bool,
        }

        let helper = WalletStateHelper::deserialize(deserializer)?;

        let state = Self {
            balance: helper.balance,
            gas_price: helper.gas_price,
            value: helper.value,
            contract_interaction: helper.contract_interaction,
            recent_tx_count: helper.recent_tx_count,
            approval_count: helper.approval_count,
            to_address_age: helper.to_address_age,
            to_address_is_contract: helper.to_address_is_contract,
        };

        // Validate after deserialization
        state
            .validate()
            .map_err(|e| serde::de::Error::custom(e.to_string()))?;

        Ok(state)
    }
}

impl Default for WalletState {
    fn default() -> Self {
        let state = Self {
            balance: INITIAL_BALANCE,
            gas_price: INITIAL_GAS_PRICE,
            value: 0.0,
            contract_interaction: false,
            recent_tx_count: 0,
            approval_count: 0,
            to_address_age: 365,
            to_address_is_contract: false,
        };

        // Safety: ensure default state is always valid (checked in both debug and release)
        assert!(
            state.validate().is_ok(),
            "Default WalletState must be valid. Check INITIAL_BALANCE and INITIAL_GAS_PRICE constants."
        );

        state
    }
}

impl WalletState {
    /// Validates the wallet state for correctness and safety
    ///
    /// # Errors
    /// Returns an error if any field contains invalid values:
    /// - Non-finite numbers (NaN, Infinity)
    /// - Negative values for balance, `gas_price`, or value
    /// - value exceeds balance
    /// - `gas_price` exceeds reasonable limits
    pub fn validate(&self) -> Result<()> {
        // Validate balance
        if !self.balance.is_finite() {
            return Err(Error::InvalidStateError(
                "balance must be finite (not NaN or Infinity)".to_string(),
            ));
        }
        if self.balance < 0.0 {
            return Err(Error::InvalidStateError(
                "balance cannot be negative".to_string(),
            ));
        }
        if self.balance > 1_000_000.0 {
            return Err(Error::InvalidStateError(
                "balance exceeds maximum (1M ETH)".to_string(),
            ));
        }

        // Validate gas_price
        if !self.gas_price.is_finite() {
            return Err(Error::InvalidStateError(
                "gas_price must be finite".to_string(),
            ));
        }
        if self.gas_price < 0.0 {
            return Err(Error::InvalidStateError(
                "gas_price cannot be negative".to_string(),
            ));
        }
        if self.gas_price > 10_000.0 {
            return Err(Error::InvalidStateError(
                "gas_price exceeds maximum (10,000 Gwei)".to_string(),
            ));
        }

        // Validate value
        if !self.value.is_finite() {
            return Err(Error::InvalidStateError("value must be finite".to_string()));
        }
        if self.value < 0.0 {
            return Err(Error::InvalidStateError(
                "value cannot be negative".to_string(),
            ));
        }
        if self.value > self.balance {
            return Err(Error::InvalidStateError(
                "value cannot exceed balance".to_string(),
            ));
        }

        // Validate integer fields for reasonable upper bounds
        if self.recent_tx_count > 1_000_000 {
            return Err(Error::InvalidStateError(
                "recent_tx_count exceeds reasonable limit (1M)".to_string(),
            ));
        }

        if self.approval_count > 100_000 {
            return Err(Error::InvalidStateError(
                "approval_count exceeds reasonable limit (100K)".to_string(),
            ));
        }

        if self.to_address_age > 36_500 {
            // 100 years in days
            return Err(Error::InvalidStateError(
                "to_address_age exceeds reasonable limit (100 years)".to_string(),
            ));
        }

        Ok(())
    }

    /// Converts the wallet state to a feature vector for neural network input
    ///
    /// # Returns
    /// A 10-dimensional feature vector normalized and clamped for ML training
    ///
    /// Feature encoding:
    /// - Index 0: balance (normalized by 100, clamped to 0-10000)
    /// - Index 1: `gas_price` (clamped to 0-1000)
    /// - Index 2: value (normalized by 100, clamped to 0-10000)
    /// - Index 3: `contract_interaction` (0.0 or 1.0)
    /// - Index 4: `recent_tx_count` (clamped to 0-1000)
    /// - Index 5: `approval_count` (clamped to 0-100)
    /// - Index 6: `to_address_age` (normalized by 365 days, clamped to 0-10)
    /// - Index 7: `to_address_is_contract` (0.0 or 1.0)
    /// - Index 8: reserved for future use
    /// - Index 9: reserved for future use
    ///
    /// # Precision Note
    /// All f64 values are converted to f32 for neural network compatibility.
    /// For values > 2^24 (~16.7 million), some precision may be lost during conversion.
    /// This is acceptable for ML training as values are normalized and clamped,
    /// and the precision loss is negligible compared to the value ranges used.
    ///
    /// # Safety
    /// All values are clamped to prevent NaN, Infinity, and extreme values.
    /// The conversion is safe and will not panic.
    #[must_use]
    #[allow(clippy::cast_possible_truncation, clippy::cast_precision_loss)]
    pub fn to_features(&self) -> [f32; FEATURE_DIM] {
        // Safe conversion with clamping
        let balance_norm = ((self.balance / 100.0).clamp(0.0, 10_000.0)) as f32;
        let gas_price_norm = (self.gas_price.clamp(0.0, 1_000.0)) as f32;
        let value_norm = ((self.value / 100.0).clamp(0.0, 10_000.0)) as f32;
        let recent_tx_norm = (self.recent_tx_count as f32).min(1_000.0);
        let approval_norm = (self.approval_count as f32).min(100.0);
        let age_norm = ((self.to_address_age as f32) / 365.0).min(10.0);

        [
            balance_norm,
            gas_price_norm,
            value_norm,
            if self.contract_interaction { 1.0 } else { 0.0 },
            recent_tx_norm,
            approval_norm,
            age_norm,
            if self.to_address_is_contract {
                1.0
            } else {
                0.0
            },
            0.0, // Reserved
            0.0, // Reserved
        ]
    }

    /// Calculates a simple risk score (0.0 to 1.0)
    ///
    /// # ⚠️ CRITICAL SECURITY WARNING
    ///
    /// This heuristic risk scoring is **NOT CRYPTOGRAPHICALLY SECURE** and can be
    /// **TRIVIALLY BYPASSED** by attackers who understand the rules.
    ///
    /// ## Known Vulnerabilities
    ///
    /// 1. **Predictable Rules**: Linear combination of 4 simple conditions
    /// 2. **Threshold Gaming**: Attackers can adjust parameters to stay below thresholds
    ///    - Example: Set `gas_price = 99.9` (just below 100 threshold)
    ///    - Example: Set `to_address_age = 8` (just above 7 day threshold)
    /// 3. **No Context**: Does not consider historical patterns or transaction sequences
    /// 4. **No Time Dimension**: Cannot detect high-frequency or burst attacks
    ///
    /// ## Example Bypass
    ///
    /// ```rust
    /// use common::WalletState;
    ///
    /// // Attacker can craft a "safe-looking" state that bypasses all checks:
    /// let bypassed = WalletState::new(
    ///     100.0,   // Normal balance
    ///     99.9,    // Gas just below threshold ✓
    ///     49.9,    // Value just below 50% ✓
    ///     false,   // No contract interaction ✓
    ///     5, 0,
    ///     8,       // Address age just above 7 days ✓
    ///     false
    /// ).unwrap();
    /// assert!(bypassed.risk_score() < 0.1);  // Appears safe but could be malicious!
    /// ```
    ///
    /// ## Intended Use
    ///
    /// This function is provided ONLY for:
    /// - **MVP 1.0 Demonstration**: Show basic risk concepts
    /// - **Fallback**: When AI model is unavailable or not yet trained
    /// - **Sanity Checking**: Catch obviously unsafe transactions
    ///
    /// ## Proper Security (Day 2-3)
    ///
    /// Use the adversarially-trained DQN model which:
    /// - ✅ Learns complex non-linear attack patterns
    /// - ✅ Trained against 100,000 adversarial episodes
    /// - ✅ Red Team AI actively tries to bypass defenses
    /// - ✅ Cannot be easily reverse-engineered
    /// - ✅ Adapts through continuous self-play training
    ///
    /// # **DO NOT USE IN PRODUCTION WITHOUT DQN MODEL!**
    #[must_use]
    pub fn risk_score(&self) -> f32 {
        let mut score: f32 = 0.0;

        // High gas price risk
        if self.gas_price > HIGH_RISK_GAS_PRICE {
            score += 0.25;
        }

        // Large value transfer risk (safe division with epsilon comparison)
        if self.balance > EPSILON && self.value > self.balance * 0.5 {
            score += 0.25;
        } else if self.balance < EPSILON && self.value > EPSILON {
            // Attempting to transfer with near-zero balance is highly suspicious
            score += 0.5;
        }

        // New address risk
        if self.to_address_age < NEW_ADDRESS_THRESHOLD_DAYS {
            score += 0.25;
        }

        // Contract interaction risk
        if self.contract_interaction {
            score += 0.25;
        }

        score.min(1.0)
    }

    /// Checks if this is a high-risk transaction
    #[must_use]
    pub fn is_high_risk(&self) -> bool {
        self.risk_score() >= 0.5
    }

    /// Creates a new wallet state from raw values with validation
    ///
    /// # Arguments
    /// All values are validated for safety before creating the state
    ///
    /// # Returns
    /// A validated `WalletState` instance
    ///
    /// # Errors
    /// Returns an error if any value is invalid (NaN, negative, out of range)
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        balance: f64,
        gas_price: f64,
        value: f64,
        contract_interaction: bool,
        recent_tx_count: u32,
        approval_count: u32,
        to_address_age: u32,
        to_address_is_contract: bool,
    ) -> Result<Self> {
        let state = Self {
            balance,
            gas_price,
            value,
            contract_interaction,
            recent_tx_count,
            approval_count,
            to_address_age,
            to_address_is_contract,
        };

        // Validate before returning
        state.validate()?;

        Ok(state)
    }

    /// Creates a new wallet state without validation (for internal use only)
    ///
    /// # Safety
    /// This method does not validate inputs. Only use when you're certain
    /// the values are valid (e.g., from trusted sources or after validation).
    ///
    /// # Visibility
    /// This function is intentionally `pub(crate)` to prevent external code
    /// from bypassing validation. Use `new()` or `Default::default()` instead.
    #[allow(clippy::too_many_arguments)]
    #[allow(dead_code)]
    pub(crate) const fn new_unchecked(
        balance: f64,
        gas_price: f64,
        value: f64,
        contract_interaction: bool,
        recent_tx_count: u32,
        approval_count: u32,
        to_address_age: u32,
        to_address_is_contract: bool,
    ) -> Self {
        Self {
            balance,
            gas_price,
            value,
            contract_interaction,
            recent_tx_count,
            approval_count,
            to_address_age,
            to_address_is_contract,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_wallet_state() {
        let state = WalletState::default();
        assert_eq!(state.balance, INITIAL_BALANCE);
        assert_eq!(state.gas_price, INITIAL_GAS_PRICE);
    }

    #[test]
    fn test_to_features() {
        let state = WalletState::new_unchecked(100.0, 50.0, 10.0, true, 5, 2, 365, false);

        let features = state.to_features();

        assert_eq!(features.len(), FEATURE_DIM);
        assert_eq!(features[0], 1.0); // balance / 100
        assert_eq!(features[1], 50.0); // gas_price
        assert_eq!(features[2], 0.1); // value / 100
        assert_eq!(features[3], 1.0); // contract_interaction
        assert_eq!(features[4], 5.0); // recent_tx_count
        assert_eq!(features[5], 2.0); // approval_count
        assert_eq!(features[6], 1.0); // to_address_age / 365
        assert_eq!(features[7], 0.0); // to_address_is_contract
    }

    #[test]
    fn test_risk_score_safe() {
        let safe_state = WalletState::new_unchecked(100.0, 30.0, 1.0, false, 10, 1, 500, false);

        let score = safe_state.risk_score();
        assert!(score < 0.5);
        assert!(!safe_state.is_high_risk());
    }

    #[test]
    fn test_risk_score_high() {
        let risky_state = WalletState::new_unchecked(100.0, 200.0, 60.0, true, 0, 0, 1, true);

        let score = risky_state.risk_score();
        assert!(score >= 0.75);
        assert!(risky_state.is_high_risk());
    }

    #[test]
    fn test_new_wallet_state() {
        let state = WalletState::new(50.0, 100.0, 5.0, true, 10, 3, 100, false).unwrap();

        assert_eq!(state.balance, 50.0);
        assert_eq!(state.gas_price, 100.0);
    }

    // ============================================
    // Security tests for boundary conditions
    // ============================================

    #[test]
    fn test_validate_rejects_nan_balance() {
        let state = WalletState::new_unchecked(f64::NAN, 50.0, 0.0, false, 0, 0, 365, false);
        assert!(state.validate().is_err());
    }

    #[test]
    fn test_validate_rejects_infinite_balance() {
        let state = WalletState::new_unchecked(f64::INFINITY, 50.0, 0.0, false, 0, 0, 365, false);
        assert!(state.validate().is_err());
    }

    #[test]
    fn test_validate_rejects_negative_balance() {
        let state = WalletState::new_unchecked(-100.0, 50.0, 0.0, false, 0, 0, 365, false);
        assert!(state.validate().is_err());
    }

    #[test]
    fn test_validate_rejects_excessive_balance() {
        let state = WalletState::new_unchecked(2_000_000.0, 50.0, 0.0, false, 0, 0, 365, false);
        assert!(state.validate().is_err());
    }

    #[test]
    fn test_validate_rejects_negative_gas_price() {
        let state = WalletState::new_unchecked(100.0, -50.0, 0.0, false, 0, 0, 365, false);
        assert!(state.validate().is_err());
    }

    #[test]
    fn test_validate_rejects_excessive_gas_price() {
        let state = WalletState::new_unchecked(100.0, 20_000.0, 0.0, false, 0, 0, 365, false);
        assert!(state.validate().is_err());
    }

    #[test]
    fn test_validate_rejects_value_exceeds_balance() {
        let state = WalletState::new_unchecked(100.0, 50.0, 200.0, false, 0, 0, 365, false);
        assert!(state.validate().is_err());
    }

    #[test]
    fn test_validate_accepts_valid_state() {
        let state = WalletState::new_unchecked(100.0, 50.0, 50.0, true, 10, 5, 365, true);
        assert!(state.validate().is_ok());
    }

    #[test]
    fn test_new_rejects_invalid_input() {
        // Should reject negative balance
        assert!(WalletState::new(-100.0, 50.0, 0.0, false, 0, 0, 365, false).is_err());

        // Should reject value > balance
        assert!(WalletState::new(100.0, 50.0, 200.0, false, 0, 0, 365, false).is_err());

        // Should reject NaN
        assert!(WalletState::new(f64::NAN, 50.0, 0.0, false, 0, 0, 365, false).is_err());
    }

    #[test]
    fn test_to_features_handles_extreme_values() {
        let extreme = WalletState::new_unchecked(
            f64::MAX,
            999_999.0,
            f64::MAX,
            true,
            u32::MAX,
            u32::MAX,
            u32::MAX,
            true,
        );

        let features = extreme.to_features();

        // All features should be finite (no NaN or Infinity)
        for &f in &features {
            assert!(f.is_finite(), "Feature contains NaN or Infinity: {}", f);
        }

        // Values should be clamped
        assert!(features[0] <= 10_000.0); // balance clamped
        assert!(features[1] <= 1_000.0); // gas_price clamped
        assert!(features[4] <= 1_000.0); // recent_tx_count clamped
        assert!(features[5] <= 100.0); // approval_count clamped
    }

    #[test]
    fn test_risk_score_with_zero_balance() {
        // Edge case: zero balance but trying to transfer
        let state = WalletState::new_unchecked(0.0, 50.0, 1.0, false, 0, 0, 365, false);

        let score = state.risk_score();
        // Should have high risk score due to zero balance transfer
        assert!(score >= 0.5);
    }

    #[test]
    fn test_to_features_normalization() {
        let state = WalletState::new_unchecked(1_000.0, 500.0, 500.0, false, 100, 50, 730, false);

        let features = state.to_features();

        // Check normalized values are reasonable
        assert!(features[0] >= 0.0 && features[0] <= 10_000.0);
        assert!(features[1] >= 0.0 && features[1] <= 1_000.0);
        assert!(features[6] >= 0.0 && features[6] <= 10.0);
    }

    // ============================================
    // Deserialization security tests
    // ============================================

    #[test]
    fn test_deserialize_valid_state() {
        let json = r#"{
            "balance": 100.0,
            "gas_price": 50.0,
            "value": 10.0,
            "contract_interaction": false,
            "recent_tx_count": 5,
            "approval_count": 0,
            "to_address_age": 365,
            "to_address_is_contract": false
        }"#;

        let state: WalletState = serde_json::from_str(json).unwrap();
        assert_eq!(state.balance, 100.0);
    }

    #[test]
    fn test_deserialize_rejects_negative_balance() {
        let json = r#"{
            "balance": -100.0,
            "gas_price": 50.0,
            "value": 0.0,
            "contract_interaction": false,
            "recent_tx_count": 0,
            "approval_count": 0,
            "to_address_age": 365,
            "to_address_is_contract": false
        }"#;

        let result: serde_json::Result<WalletState> = serde_json::from_str(json);
        assert!(result.is_err());
    }

    #[test]
    fn test_deserialize_rejects_excessive_balance() {
        let json = r#"{
            "balance": 2000000.0,
            "gas_price": 50.0,
            "value": 0.0,
            "contract_interaction": false,
            "recent_tx_count": 0,
            "approval_count": 0,
            "to_address_age": 365,
            "to_address_is_contract": false
        }"#;

        let result: serde_json::Result<WalletState> = serde_json::from_str(json);
        assert!(result.is_err());
    }

    #[test]
    fn test_deserialize_rejects_value_exceeds_balance() {
        let json = r#"{
            "balance": 100.0,
            "gas_price": 50.0,
            "value": 200.0,
            "contract_interaction": false,
            "recent_tx_count": 0,
            "approval_count": 0,
            "to_address_age": 365,
            "to_address_is_contract": false
        }"#;

        let result: serde_json::Result<WalletState> = serde_json::from_str(json);
        assert!(result.is_err());
    }

    // ============================================
    // Thread safety tests
    // ============================================

    #[test]
    fn test_wallet_state_is_send_sync() {
        fn assert_send<T: Send>() {}
        fn assert_sync<T: Sync>() {}

        assert_send::<WalletState>();
        assert_sync::<WalletState>();
    }

    // ============================================
    // AUDIT5-002: Integer overflow tests
    // ============================================

    #[test]
    fn test_validate_rejects_excessive_tx_count() {
        let state = WalletState::new_unchecked(100.0, 50.0, 10.0, false, 2_000_000, 0, 365, false);
        assert!(state.validate().is_err());
    }

    #[test]
    fn test_validate_rejects_excessive_approval_count() {
        let state = WalletState::new_unchecked(100.0, 50.0, 10.0, false, 5, 200_000, 365, false);
        assert!(state.validate().is_err());
    }

    #[test]
    fn test_validate_rejects_excessive_address_age() {
        let state = WalletState::new_unchecked(100.0, 50.0, 10.0, false, 5, 0, 50_000, false);
        assert!(state.validate().is_err());
    }

    #[test]
    fn test_validate_accepts_max_valid_integers() {
        let state = WalletState::new(100.0, 50.0, 10.0, false, 1_000_000, 100_000, 36_500, false);
        assert!(state.is_ok());
    }

    // ============================================
    // 增加覆盖率的额外测试
    // ============================================

    #[test]
    fn test_risk_score_all_conditions() {
        // Test each risk condition independently

        // Condition 1: High gas price only
        let state1 = WalletState::new_unchecked(100.0, 150.0, 10.0, false, 5, 0, 365, false);
        assert!(state1.risk_score() >= 0.25);

        // Condition 2: Large value transfer only
        let state2 = WalletState::new_unchecked(100.0, 50.0, 60.0, false, 5, 0, 365, false);
        assert!(state2.risk_score() >= 0.25);

        // Condition 3: New address only
        let state3 = WalletState::new_unchecked(100.0, 50.0, 10.0, false, 5, 0, 5, false);
        assert!(state3.risk_score() >= 0.25);

        // Condition 4: Contract interaction only
        let state4 = WalletState::new_unchecked(100.0, 50.0, 10.0, true, 5, 0, 365, false);
        assert!(state4.risk_score() >= 0.25);

        // All conditions combined
        let state5 = WalletState::new_unchecked(100.0, 150.0, 60.0, true, 5, 0, 5, false);
        assert!(state5.risk_score() >= 0.75);
    }

    #[test]
    fn test_is_high_risk_boundary() {
        // Exactly at threshold
        let state = WalletState::new_unchecked(100.0, 150.0, 60.0, false, 5, 0, 365, false);
        let score = state.risk_score();
        assert_eq!(state.is_high_risk(), score >= 0.5);
    }

    #[test]
    fn test_validate_all_negative_values() {
        // Test negative gas_price
        assert!(WalletState::new(-1.0, -1.0, -1.0, false, 0, 0, 365, false).is_err());
    }

    #[test]
    fn test_validate_all_nan_values() {
        assert!(WalletState::new(f64::NAN, 50.0, 0.0, false, 0, 0, 365, false).is_err());
        assert!(WalletState::new(100.0, f64::NAN, 0.0, false, 0, 0, 365, false).is_err());
        assert!(WalletState::new(100.0, 50.0, f64::NAN, false, 0, 0, 365, false).is_err());
    }

    #[test]
    fn test_validate_all_infinity_values() {
        assert!(WalletState::new(f64::INFINITY, 50.0, 0.0, false, 0, 0, 365, false).is_err());
        assert!(WalletState::new(100.0, f64::INFINITY, 0.0, false, 0, 0, 365, false).is_err());
        assert!(WalletState::new(100.0, 50.0, f64::INFINITY, false, 0, 0, 365, false).is_err());
        assert!(WalletState::new(f64::NEG_INFINITY, 50.0, 0.0, false, 0, 0, 365, false).is_err());
    }

    #[test]
    fn test_wallet_state_clone() {
        let state1 = WalletState::new(100.0, 50.0, 10.0, false, 5, 0, 365, false).unwrap();
        let state2 = state1.clone();
        assert_eq!(state1.balance, state2.balance);
        assert_eq!(state1.gas_price, state2.gas_price);
    }

    #[test]
    fn test_wallet_state_debug() {
        let state = WalletState::new(100.0, 50.0, 10.0, false, 5, 0, 365, false).unwrap();
        let debug_str = format!("{:?}", state);
        assert!(debug_str.contains("WalletState"));
    }

    #[test]
    fn test_to_features_all_field_combinations() {
        // Test all boolean combinations
        let state1 = WalletState::new_unchecked(100.0, 50.0, 10.0, true, 5, 2, 365, true);
        let features1 = state1.to_features();
        assert_eq!(features1[3], 1.0); // contract_interaction = true
        assert_eq!(features1[7], 1.0); // to_address_is_contract = true

        let state2 = WalletState::new_unchecked(100.0, 50.0, 10.0, false, 5, 2, 365, false);
        let features2 = state2.to_features();
        assert_eq!(features2[3], 0.0); // contract_interaction = false
        assert_eq!(features2[7], 0.0); // to_address_is_contract = false
    }
}
