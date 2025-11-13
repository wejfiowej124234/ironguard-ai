//! Unified error handling for `IronGuard` AI
//!
//! This module provides a common error type used across all crates.

use std::fmt;

/// The main error type for `IronGuard` AI
#[derive(Debug, Clone)]
pub enum Error {
    /// Training-related errors
    TrainingError(String),

    /// Inference/prediction errors
    InferenceError(String),

    /// Model loading/saving errors
    ModelLoadError(String),

    /// Configuration errors
    ConfigError(String),

    /// Serialization/deserialization errors
    SerializationError(String),

    /// Invalid state errors
    InvalidStateError(String),

    /// Invalid action errors
    InvalidActionError(String),

    /// IO errors
    IoError(String),

    /// Generic errors
    Other(String),
}

impl std::error::Error for Error {}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::TrainingError(msg) => write!(f, "Training error: {msg}"),
            Self::InferenceError(msg) => write!(f, "Inference error: {msg}"),
            Self::ModelLoadError(msg) => write!(f, "Model load error: {msg}"),
            Self::ConfigError(msg) => write!(f, "Configuration error: {msg}"),
            Self::SerializationError(msg) => write!(f, "Serialization error: {msg}"),
            Self::InvalidStateError(msg) => write!(f, "Invalid state: {msg}"),
            Self::InvalidActionError(msg) => write!(f, "Invalid action: {msg}"),
            Self::IoError(msg) => write!(f, "IO error: {msg}"),
            Self::Other(msg) => write!(f, "Error: {msg}"),
        }
    }
}

// Conversion from std::io::Error
impl From<std::io::Error> for Error {
    fn from(err: std::io::Error) -> Self {
        Self::IoError(err.to_string())
    }
}

// Conversion from serde_json::Error
impl From<serde_json::Error> for Error {
    fn from(err: serde_json::Error) -> Self {
        Self::SerializationError(err.to_string())
    }
}

// Conversion from toml::de::Error
impl From<toml::de::Error> for Error {
    fn from(err: toml::de::Error) -> Self {
        Self::SerializationError(err.to_string())
    }
}

/// Type alias for Results using our Error type
pub type Result<T> = std::result::Result<T, Error>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_display() {
        let err = Error::TrainingError("test error".to_string());
        assert_eq!(err.to_string(), "Training error: test error");
    }

    #[test]
    fn test_io_error_conversion() {
        let io_err = std::io::Error::new(std::io::ErrorKind::NotFound, "file not found");
        let err: Error = io_err.into();
        assert!(matches!(err, Error::IoError(_)));
    }

    #[test]
    fn test_error_is_send_sync() {
        fn assert_send<T: Send>() {}
        fn assert_sync<T: Sync>() {}

        assert_send::<Error>();
        assert_sync::<Error>();
    }

    #[test]
    fn test_all_error_variants_display() {
        let err1 = Error::InferenceError("test".to_string());
        assert!(err1.to_string().contains("Inference error"));

        let err2 = Error::ModelLoadError("test".to_string());
        assert!(err2.to_string().contains("Model load error"));

        let err3 = Error::ConfigError("test".to_string());
        assert!(err3.to_string().contains("Configuration error"));

        let err4 = Error::SerializationError("test".to_string());
        assert!(err4.to_string().contains("Serialization error"));

        let err5 = Error::InvalidStateError("test".to_string());
        assert!(err5.to_string().contains("Invalid state"));

        let err6 = Error::InvalidActionError("test".to_string());
        assert!(err6.to_string().contains("Invalid action"));

        let err7 = Error::IoError("test".to_string());
        assert!(err7.to_string().contains("IO error"));

        let err8 = Error::Other("test".to_string());
        assert!(err8.to_string().contains("Error"));
    }

    #[test]
    fn test_serde_json_error_conversion() {
        let json_err = serde_json::from_str::<serde_json::Value>("invalid json");
        assert!(json_err.is_err());

        let err: Error = json_err.unwrap_err().into();
        assert!(matches!(err, Error::SerializationError(_)));
    }

    #[test]
    fn test_toml_error_conversion() {
        let toml_err = toml::from_str::<toml::Value>("invalid = toml = syntax");
        assert!(toml_err.is_err());

        let err: Error = toml_err.unwrap_err().into();
        assert!(matches!(err, Error::SerializationError(_)));
    }

    #[test]
    fn test_error_clone() {
        let err1 = Error::TrainingError("test".to_string());
        let err2 = err1.clone();
        assert_eq!(err1.to_string(), err2.to_string());
    }

    #[test]
    fn test_error_debug() {
        let err = Error::ConfigError("debug test".to_string());
        let debug_str = format!("{:?}", err);
        assert!(debug_str.contains("ConfigError"));
        assert!(debug_str.contains("debug test"));
    }
}
