//! Integration tests for serialization and deserialization

use common::{WalletState, AttackType, DefenseAction, BattleResult, TrainingConfig};

#[test]
fn test_wallet_state_serialization() {
    let state = WalletState {
        balance: 100.0,
        gas_price: 50.0,
        value: 10.0,
        contract_interaction: true,
        recent_tx_count: 5,
        approval_count: 2,
        to_address_age: 100,
        to_address_is_contract: false,
    };
    
    // Serialize
    let json = serde_json::to_string(&state).unwrap();
    
    // Deserialize
    let deserialized: WalletState = serde_json::from_str(&json).unwrap();
    
    // Verify
    assert_eq!(state.balance, deserialized.balance);
    assert_eq!(state.gas_price, deserialized.gas_price);
}

#[test]
fn test_attack_type_serialization() {
    for attack in &[
        AttackType::Reentrancy,
        AttackType::FlashLoan,
        AttackType::FrontRunning,
        AttackType::PhishingSignature,
        AttackType::UnlimitedApproval,
        AttackType::ClipboardHijack,
    ] {
        let json = serde_json::to_string(attack).unwrap();
        let deserialized: AttackType = serde_json::from_str(&json).unwrap();
        assert_eq!(*attack, deserialized);
    }
}

#[test]
fn test_defense_action_serialization() {
    for defense in &[
        DefenseAction::BlockTransaction,
        DefenseAction::Require2FA,
        DefenseAction::LimitAmount,
        DefenseAction::DelayExecution,
        DefenseAction::RequireMultiSig,
        DefenseAction::WarnUser,
    ] {
        let json = serde_json::to_string(defense).unwrap();
        let deserialized: DefenseAction = serde_json::from_str(&json).unwrap();
        assert_eq!(*defense, deserialized);
    }
}

#[test]
fn test_training_config_toml() {
    let config = TrainingConfig::default();
    
    // Serialize to TOML
    let toml_str = toml::to_string(&config).unwrap();
    
    // Deserialize from TOML
    let deserialized: TrainingConfig = toml::from_str(&toml_str).unwrap();
    
    // Verify
    assert_eq!(config.episodes, deserialized.episodes);
    assert_eq!(config.epsilon_start, deserialized.epsilon_start);
    assert_eq!(config.learning_rate, deserialized.learning_rate);
}

// TODO: Add model serialization tests after implementing SaveableModel
// - test_dqn_model_save_load()
// - test_agent_state_persistence()

