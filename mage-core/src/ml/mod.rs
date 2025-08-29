//! Machine learning module for Mage
//!
//! High-performance ML scoring system with XGBoost and neural network support.
//! Provides confidence-based scoring with graceful degradation.

pub mod scoring;
pub mod features;
pub mod models;

pub use scoring::{MLScorer, ScoringConfig, ScoringResult};
pub use features::{FeatureExtractor, MLFeatures};
pub use models::{ModelType, ModelEnsemble};