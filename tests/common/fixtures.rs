//! Test fixtures providing standard test data

use common::WalletState;

/// Create a default wallet state for testing
pub fn default_wallet_state() -> WalletState {
    WalletState::new_unchecked(
        100.0, 50.0, 1.0, false,
        5, 0, 365, false
    )
}

/// Create a high-risk wallet state
pub fn high_risk_state() -> WalletState {
    WalletState::new_unchecked(
        100.0, 200.0, 50.0, true,
        0, 0, 1, true
    )
}

/// Create a safe/benign wallet state
pub fn safe_state() -> WalletState {
    WalletState::new_unchecked(
        100.0, 30.0, 0.1, false,
        50, 2, 500, false
    )
}

/// Create a state with unlimited approval risk
pub fn unlimited_approval_state() -> WalletState {
    WalletState::new_unchecked(
        100.0, 50.0, 0.0, true,
        10, 5, 10, true
    )
}

/// Create a state indicating potential reentrancy
pub fn reentrancy_state() -> WalletState {
    WalletState::new_unchecked(
        100.0, 150.0, 50.0, true,
        0, 0, 5, true
    )
}

/// Create a phishing signature state
pub fn phishing_state() -> WalletState {
    WalletState::new_unchecked(
        100.0, 50.0, 100.0, true,
        0, 0, 0, true
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fixtures_are_valid() {
        let _ = default_wallet_state();
        let _ = high_risk_state();
        let _ = safe_state();
        let _ = unlimited_approval_state();
        let _ = reentrancy_state();
        let _ = phishing_state();
    }

    #[test]
    fn test_high_risk_has_new_address() {
        let state = high_risk_state();
        assert!(state.to_address_age < 7);
    }

    #[test]
    fn test_safe_state_has_old_address() {
        let state = safe_state();
        assert!(state.to_address_age > 180);
    }
}

