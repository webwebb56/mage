//! # Mage Core
//!
//! High-performance DIA proteomics search engine core library.
//!
//! Mage combines cutting-edge machine learning with blazingly fast performance
//! for modern proteomics workflows. This crate provides the core functionality
//! for spectral matching, feature scoring, and statistical analysis.
//!
//! ## Features
//!
//! - **High Performance**: SIMD-optimized spectral matching and parallel processing
//! - **Machine Learning**: Integrated XGBoost and ONNX neural network scoring
//! - **Multi-format Support**: Native mzML and ms2parquet processing
//! - **Ion Mobility**: Comprehensive timsTOF support with mobility-aware algorithms
//! - **Production Ready**: Fault tolerance, memory management, and streaming processing
//!
//! ## Example
//!
//! ```rust,no_run
//! use mage_core::{Pipeline, PipelineConfig};
//!
//! #[tokio::main]
//! async fn main() -> anyhow::Result<()> {
//!     let config = PipelineConfig::from_file(std::path::Path::new("config.toml"))?;
//!     let mut pipeline = Pipeline::new(config).await?;
//!     let results = pipeline.execute().await?;
//!     println!("Processed {} features", results.total_features);
//!     Ok(())
//! }
//! ```

pub mod data;
pub mod error;
pub mod ml;
pub mod fdr;
pub mod pipeline;

// Re-export main types
pub use pipeline::{Pipeline, PipelineConfig, PipelineResults};
pub use data::{
    DataProcessor, ProcessorConfig, ExtractedFeature, ScoredFeature, Spectrum, RunMetadata, MobilityInfo,
    DataFormat, FormatDetection, init_processor
};
pub use ml::{MLScorer, ScoringConfig, MLFeatures, ModelType, FeatureExtractor};
pub use fdr::{FDRController, FDRConfig, FDRResult, FDRStats, FDRAccumulator};
pub use error::{MageError, MageResult};

/// Current version of Mage
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Initialize Mage with default logging
pub fn init() {
    env_logger::init();
    log::info!("Mage v{} initialized", VERSION);
}