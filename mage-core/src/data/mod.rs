//! Data processing module for Mage
//!
//! This module handles multi-format mass spectrometry data processing with support for
//! mzML, ms2parquet, and future formats. Includes automatic format detection,
//! feature extraction, and ion mobility support for timsTOF data.

pub mod formats;
pub mod processor;
pub mod features;
pub mod mobility;

pub use formats::{DataFormat, FormatDetection};
pub use processor::{DataProcessor, ProcessorConfig};  
pub use features::{ExtractedFeature, ScoredFeature, Spectrum, RunMetadata, MobilityInfo};

/// Initialize data processing with optimal performance settings
pub fn init_processor() -> DataProcessor {
    DataProcessor::with_optimal_settings()
}