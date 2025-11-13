//! Attack and defense action types

use crate::{
    constants::{
        SEVERITY_CLIPBOARD_HIJACK, SEVERITY_FLASH_LOAN, SEVERITY_FRONT_RUNNING, SEVERITY_PHISHING,
        SEVERITY_REENTRANCY, SEVERITY_UNLIMITED_APPROVAL,
    },
    Error, Result,
};
use serde::{Deserialize, Serialize};

/// 6 core attack methods
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum AttackType {
    Reentrancy = 0,
    FlashLoan = 1,
    FrontRunning = 2,
    PhishingSignature = 3,
    UnlimitedApproval = 4,
    ClipboardHijack = 5,
}

impl AttackType {
    /// Returns all attack types
    #[must_use]
    pub fn all() -> Vec<Self> {
        vec![
            Self::Reentrancy,
            Self::FlashLoan,
            Self::FrontRunning,
            Self::PhishingSignature,
            Self::UnlimitedApproval,
            Self::ClipboardHijack,
        ]
    }

    /// Returns the severity level of this attack (0-10)
    #[must_use]
    pub const fn severity(&self) -> u8 {
        match self {
            Self::Reentrancy => SEVERITY_REENTRANCY,
            Self::FlashLoan => SEVERITY_FLASH_LOAN,
            Self::FrontRunning => SEVERITY_FRONT_RUNNING,
            Self::PhishingSignature => SEVERITY_PHISHING,
            Self::UnlimitedApproval => SEVERITY_UNLIMITED_APPROVAL,
            Self::ClipboardHijack => SEVERITY_CLIPBOARD_HIJACK,
        }
    }

    /// Converts an attack type to its numeric ID
    #[must_use]
    pub const fn to_id(&self) -> usize {
        *self as usize
    }

    /// Creates an attack type from a numeric ID
    ///
    /// # Errors
    /// Returns an error if the ID is invalid (>5)
    pub fn from_id(id: usize) -> Result<Self> {
        match id {
            0 => Ok(Self::Reentrancy),
            1 => Ok(Self::FlashLoan),
            2 => Ok(Self::FrontRunning),
            3 => Ok(Self::PhishingSignature),
            4 => Ok(Self::UnlimitedApproval),
            5 => Ok(Self::ClipboardHijack),
            _ => Err(Error::InvalidActionError(format!(
                "Invalid attack ID: {id}"
            ))),
        }
    }

    /// Returns the name of this attack as a string
    #[must_use]
    pub const fn name(&self) -> &'static str {
        match self {
            Self::Reentrancy => "Reentrancy Attack",
            Self::FlashLoan => "Flash Loan Attack",
            Self::FrontRunning => "Front-Running Attack",
            Self::PhishingSignature => "Phishing Signature",
            Self::UnlimitedApproval => "Unlimited Approval",
            Self::ClipboardHijack => "Clipboard Hijack",
        }
    }
}

/// 6 core defense actions
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum DefenseAction {
    BlockTransaction = 0,
    Require2FA = 1,
    LimitAmount = 2,
    DelayExecution = 3,
    RequireMultiSig = 4,
    WarnUser = 5,
}

impl DefenseAction {
    /// Returns all defense actions
    #[must_use]
    pub fn all() -> Vec<Self> {
        vec![
            Self::BlockTransaction,
            Self::Require2FA,
            Self::LimitAmount,
            Self::DelayExecution,
            Self::RequireMultiSig,
            Self::WarnUser,
        ]
    }

    /// Returns whether this action blocks the transaction
    #[must_use]
    pub const fn is_blocking(&self) -> bool {
        matches!(self, Self::BlockTransaction | Self::RequireMultiSig)
    }

    /// Returns whether this action only warns without blocking
    #[must_use]
    pub const fn is_warning_only(&self) -> bool {
        matches!(self, Self::WarnUser)
    }

    /// Converts a defense action to its numeric ID
    #[must_use]
    pub const fn to_id(&self) -> usize {
        *self as usize
    }

    /// Creates a defense action from a numeric ID
    ///
    /// # Errors
    /// Returns an error if the ID is invalid (>5)
    pub fn from_id(id: usize) -> Result<Self> {
        match id {
            0 => Ok(Self::BlockTransaction),
            1 => Ok(Self::Require2FA),
            2 => Ok(Self::LimitAmount),
            3 => Ok(Self::DelayExecution),
            4 => Ok(Self::RequireMultiSig),
            5 => Ok(Self::WarnUser),
            _ => Err(Error::InvalidActionError(format!(
                "Invalid defense ID: {id}"
            ))),
        }
    }

    /// Returns the name of this defense action as a string
    #[must_use]
    pub const fn name(&self) -> &'static str {
        match self {
            Self::BlockTransaction => "Block Transaction",
            Self::Require2FA => "Require 2FA",
            Self::LimitAmount => "Limit Amount",
            Self::DelayExecution => "Delay Execution",
            Self::RequireMultiSig => "Require Multi-Sig",
            Self::WarnUser => "Warn User",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_attack_type_all() {
        let attacks = AttackType::all();
        assert_eq!(attacks.len(), 6);
    }

    #[test]
    fn test_attack_type_severity() {
        assert_eq!(AttackType::Reentrancy.severity(), 10);
        assert_eq!(AttackType::FlashLoan.severity(), 9);
        assert_eq!(AttackType::ClipboardHijack.severity(), 6);
    }

    #[test]
    fn test_attack_type_from_id() {
        for id in 0..6 {
            let attack = AttackType::from_id(id).unwrap();
            assert_eq!(attack.to_id(), id);
        }

        // Invalid ID
        assert!(AttackType::from_id(6).is_err());
    }

    #[test]
    fn test_attack_type_name() {
        assert_eq!(AttackType::Reentrancy.name(), "Reentrancy Attack");
        assert_eq!(AttackType::FlashLoan.name(), "Flash Loan Attack");
    }

    #[test]
    fn test_defense_action_all() {
        let defenses = DefenseAction::all();
        assert_eq!(defenses.len(), 6);
    }

    #[test]
    fn test_defense_action_is_blocking() {
        assert!(DefenseAction::BlockTransaction.is_blocking());
        assert!(DefenseAction::RequireMultiSig.is_blocking());
        assert!(!DefenseAction::WarnUser.is_blocking());
        assert!(!DefenseAction::Require2FA.is_blocking());
    }

    #[test]
    fn test_defense_action_is_warning_only() {
        assert!(DefenseAction::WarnUser.is_warning_only());
        assert!(!DefenseAction::BlockTransaction.is_warning_only());
    }

    #[test]
    fn test_defense_action_from_id() {
        for id in 0..6 {
            let defense = DefenseAction::from_id(id).unwrap();
            assert_eq!(defense.to_id(), id);
        }

        // Invalid ID
        assert!(DefenseAction::from_id(6).is_err());
    }

    #[test]
    fn test_defense_action_name() {
        assert_eq!(DefenseAction::BlockTransaction.name(), "Block Transaction");
        assert_eq!(DefenseAction::WarnUser.name(), "Warn User");
    }

    #[test]
    fn test_attack_type_hash() {
        use std::collections::HashSet;
        let mut set = HashSet::new();
        set.insert(AttackType::Reentrancy);
        set.insert(AttackType::Reentrancy); // Duplicate
        assert_eq!(set.len(), 1);

        set.insert(AttackType::FlashLoan);
        assert_eq!(set.len(), 2);

        // Test all types can be hashed
        let all_attacks: HashSet<_> = AttackType::all().into_iter().collect();
        assert_eq!(all_attacks.len(), 6);
    }

    #[test]
    fn test_defense_action_hash() {
        use std::collections::HashSet;
        let mut set = HashSet::new();
        set.insert(DefenseAction::BlockTransaction);
        set.insert(DefenseAction::BlockTransaction); // Duplicate
        assert_eq!(set.len(), 1);

        set.insert(DefenseAction::Require2FA);
        assert_eq!(set.len(), 2);

        // Test all actions can be hashed
        let all_defenses: HashSet<_> = DefenseAction::all().into_iter().collect();
        assert_eq!(all_defenses.len(), 6);
    }

    // ============================================
    // Thread safety tests
    // ============================================

    #[test]
    fn test_attack_type_is_send_sync() {
        fn assert_send<T: Send>() {}
        fn assert_sync<T: Sync>() {}

        assert_send::<AttackType>();
        assert_sync::<AttackType>();
    }

    #[test]
    fn test_defense_action_is_send_sync() {
        fn assert_send<T: Send>() {}
        fn assert_sync<T: Sync>() {}

        assert_send::<DefenseAction>();
        assert_sync::<DefenseAction>();
    }

    // ============================================
    // 增加覆盖率的测试
    // ============================================

    #[test]
    fn test_attack_type_all_severities() {
        for attack in AttackType::all() {
            let severity = attack.severity();
            assert!(severity >= 6 && severity <= 10);
        }
    }

    #[test]
    fn test_attack_type_all_names() {
        for attack in AttackType::all() {
            let name = attack.name();
            assert!(!name.is_empty());
            assert!(name.len() >= 5); // All names should be at least 5 chars
        }
    }

    #[test]
    fn test_attack_type_equality() {
        assert_eq!(AttackType::Reentrancy, AttackType::Reentrancy);
        assert_ne!(AttackType::Reentrancy, AttackType::FlashLoan);
    }

    #[test]
    fn test_defense_action_all_names() {
        for defense in DefenseAction::all() {
            let name = defense.name();
            assert!(!name.is_empty());
        }
    }

    #[test]
    fn test_defense_action_blocking_logic() {
        assert!(DefenseAction::BlockTransaction.is_blocking());
        assert!(!DefenseAction::BlockTransaction.is_warning_only());

        assert!(!DefenseAction::WarnUser.is_blocking());
        assert!(DefenseAction::WarnUser.is_warning_only());

        assert!(DefenseAction::RequireMultiSig.is_blocking());
        assert!(!DefenseAction::RequireMultiSig.is_warning_only());
    }

    #[test]
    fn test_defense_action_equality() {
        assert_eq!(
            DefenseAction::BlockTransaction,
            DefenseAction::BlockTransaction
        );
        assert_ne!(DefenseAction::BlockTransaction, DefenseAction::WarnUser);
    }

    #[test]
    fn test_attack_type_debug() {
        let attack = AttackType::Reentrancy;
        let debug_str = format!("{:?}", attack);
        assert!(debug_str.contains("Reentrancy"));
    }

    #[test]
    fn test_defense_action_debug() {
        let defense = DefenseAction::BlockTransaction;
        let debug_str = format!("{:?}", defense);
        assert!(debug_str.contains("BlockTransaction"));
    }
}
