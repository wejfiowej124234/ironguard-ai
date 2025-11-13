//! Helper functions for testing

use common::{WalletState, AttackType, DefenseAction};

/// Check if a wallet state represents a high-risk scenario
pub fn is_high_risk(state: &WalletState) -> bool {
    let mut risk_score = 0;
    
    // High gas price
    if state.gas_price > 100.0 {
        risk_score += 1;
    }
    
    // Large value transfer
    if state.value > state.balance * 0.5 {
        risk_score += 1;
    }
    
    // New address
    if state.to_address_age < 7 {
        risk_score += 1;
    }
    
    // Contract interaction
    if state.contract_interaction {
        risk_score += 1;
    }
    
    risk_score >= 3
}

/// Calculate a simple risk score (0.0 to 1.0)
pub fn calculate_risk_score(state: &WalletState) -> f32 {
    let mut score = 0.0;
    
    // Gas price risk
    if state.gas_price > 100.0 {
        score += 0.25;
    }
    
    // Value risk
    if state.value > state.balance * 0.5 {
        score += 0.25;
    }
    
    // Address age risk
    if state.to_address_age < 7 {
        score += 0.25;
    }
    
    // Contract interaction risk
    if state.contract_interaction {
        score += 0.25;
    }
    
    score
}

/// Get the severity of an attack type
pub fn attack_severity(attack: AttackType) -> u8 {
    match attack {
        AttackType::Reentrancy => 10,
        AttackType::FlashLoan => 9,
        AttackType::UnlimitedApproval => 9,
        AttackType::PhishingSignature => 8,
        AttackType::FrontRunning => 7,
        AttackType::ClipboardHijack => 6,
    }
}

/// Check if a defense action is blocking
pub fn is_blocking_action(action: DefenseAction) -> bool {
    matches!(
        action,
        DefenseAction::BlockTransaction | DefenseAction::RequireMultiSig
    )
}

/// Check if a defense action is a warning
pub fn is_warning_action(action: DefenseAction) -> bool {
    matches!(action, DefenseAction::WarnUser)
}

/// Generate a random wallet state for fuzzing
#[cfg(feature = "proptest")]
pub fn random_wallet_state() -> impl proptest::strategy::Strategy<Value = WalletState> {
    use proptest::prelude::*;
    
    (
        0.0..1000.0,  // balance
        10.0..500.0,  // gas_price
        0.0..100.0,   // value
        any::<bool>(), // contract_interaction
        0u32..1000,   // recent_tx_count
        0u32..100,    // approval_count
        0u32..1000,   // to_address_age
        any::<bool>(), // to_address_is_contract
    ).prop_map(|(balance, gas_price, value, contract_interaction, recent_tx_count,
                 approval_count, to_address_age, to_address_is_contract)| {
        WalletState {
            balance,
            gas_price,
            value,
            contract_interaction,
            recent_tx_count,
            approval_count,
            to_address_age,
            to_address_is_contract,
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::fixtures::*;

    #[test]
    fn test_high_risk_detection() {
        let high = high_risk_state();
        let safe = safe_state();
        
        assert!(is_high_risk(&high));
        assert!(!is_high_risk(&safe));
    }

    #[test]
    fn test_risk_score_calculation() {
        let high = high_risk_state();
        let safe = safe_state();
        
        let high_score = calculate_risk_score(&high);
        let safe_score = calculate_risk_score(&safe);
        
        assert!(high_score > safe_score);
        assert!(high_score >= 0.5);
        assert!(safe_score < 0.5);
    }

    #[test]
    fn test_attack_severity() {
        assert_eq!(attack_severity(AttackType::Reentrancy), 10);
        assert_eq!(attack_severity(AttackType::ClipboardHijack), 6);
    }

    #[test]
    fn test_blocking_actions() {
        assert!(is_blocking_action(DefenseAction::BlockTransaction));
        assert!(is_blocking_action(DefenseAction::RequireMultiSig));
        assert!(!is_blocking_action(DefenseAction::WarnUser));
    }
}

