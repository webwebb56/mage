//! Error handling for Mage
//!
//! This module provides comprehensive error types for the Mage proteomics search engine.

use std::fmt;

/// Result type alias for Mage operations
pub type Result<T> = std::result::Result<T, MageError>;

/// Alternative result type alias for compatibility
pub type MageResult<T> = std::result::Result<T, MageError>;

/// Comprehensive error types for Mage operations
#[derive(Debug)]
pub enum MageError {
    /// Configuration errors
    Config(String),
    
    /// Data processing errors
    DataProcessing(String),
    
    /// Machine learning pipeline errors
    MachineLearning(String),
    
    /// Statistical analysis errors
    Statistics(String),
    
    /// I/O errors
    Io(std::io::Error),
    
    /// Serialization errors
    Serialization(String),
    
    /// Memory management errors
    Memory(String),
    
    /// Recovery system errors
    Recovery(String),
    
    /// Generic errors
    Other(String),
}

impl fmt::Display for MageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MageError::Config(msg) => write!(f, "Configuration error: {}", msg),
            MageError::DataProcessing(msg) => write!(f, "Data processing error: {}", msg),
            MageError::MachineLearning(msg) => write!(f, "Machine learning error: {}", msg),
            MageError::Statistics(msg) => write!(f, "Statistics error: {}", msg),
            MageError::Io(err) => write!(f, "I/O error: {}", err),
            MageError::Serialization(msg) => write!(f, "Serialization error: {}", msg),
            MageError::Memory(msg) => write!(f, "Memory error: {}", msg),
            MageError::Recovery(msg) => write!(f, "Recovery error: {}", msg),
            MageError::Other(msg) => write!(f, "Error: {}", msg),
        }
    }
}

impl std::error::Error for MageError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            MageError::Io(err) => Some(err),
            _ => None,
        }
    }
}

impl From<std::io::Error> for MageError {
    fn from(err: std::io::Error) -> Self {
        MageError::Io(err)
    }
}

impl From<anyhow::Error> for MageError {
    fn from(err: anyhow::Error) -> Self {
        MageError::Other(err.to_string())
    }
}

impl From<serde_json::Error> for MageError {
    fn from(err: serde_json::Error) -> Self {
        MageError::Serialization(err.to_string())
    }
}

impl From<rmp_serde::encode::Error> for MageError {
    fn from(err: rmp_serde::encode::Error) -> Self {
        MageError::Serialization(err.to_string())
    }
}

impl From<rmp_serde::decode::Error> for MageError {
    fn from(err: rmp_serde::decode::Error) -> Self {
        MageError::Serialization(err.to_string())
    }
}

impl From<toml::de::Error> for MageError {
    fn from(err: toml::de::Error) -> Self {
        MageError::Serialization(err.to_string())
    }
}

impl From<toml::ser::Error> for MageError {
    fn from(err: toml::ser::Error) -> Self {
        MageError::Serialization(err.to_string())
    }
}

/// Macro for creating configuration errors
#[macro_export]
macro_rules! config_error {
    ($($arg:tt)*) => {
        $crate::error::MageError::Config(format!($($arg)*))
    };
}

/// Macro for creating data processing errors
#[macro_export]
macro_rules! data_error {
    ($($arg:tt)*) => {
        $crate::error::MageError::DataProcessing(format!($($arg)*))
    };
}

/// Macro for creating ML errors
#[macro_export]
macro_rules! ml_error {
    ($($arg:tt)*) => {
        $crate::error::MageError::MachineLearning(format!($($arg)*))
    };
}