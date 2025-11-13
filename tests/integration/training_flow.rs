//! Integration tests for complete training flow

use common::{TrainingConfig, AttackType, DefenseAction};

#[test]
fn test_training_config_default() {
    let config = TrainingConfig::default();
    assert!(config.validate().is_ok());
    assert_eq!(config.episodes, 10_000);
}

#[test]
fn test_training_config_validation() {
    let mut config = TrainingConfig::default();
    
    // Valid config
    assert!(config.validate().is_ok());
    
    // Invalid: zero episodes
    config.episodes = 0;
    assert!(config.validate().is_err());
    
    // Invalid: epsilon out of range
    config = TrainingConfig::default();
    config.epsilon_start = 1.5;
    assert!(config.validate().is_err());
}

// TODO: Add more integration tests after implementing training loop
// - test_single_episode_training()
// - test_multi_episode_training()
// - test_model_checkpointing()
// - test_training_convergence()

#[test]
fn test_attack_and_defense_types() {
    // Verify we have 6 attacks and 6 defenses
    let attacks = vec![
        AttackType::Reentrancy,
        AttackType::FlashLoan,
        AttackType::FrontRunning,
        AttackType::PhishingSignature,
        AttackType::UnlimitedApproval,
        AttackType::ClipboardHijack,
    ];
    assert_eq!(attacks.len(), 6);
    
    let defenses = vec![
        DefenseAction::BlockTransaction,
        DefenseAction::Require2FA,
        DefenseAction::LimitAmount,
        DefenseAction::DelayExecution,
        DefenseAction::RequireMultiSig,
        DefenseAction::WarnUser,
    ];
    assert_eq!(defenses.len(), 6);
}

