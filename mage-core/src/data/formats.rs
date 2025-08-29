//! Data format support for Mage
//!
//! Automatic detection and handling of multiple mass spectrometry data formats
//! including mzML and ms2parquet with confidence-based format detection.

use serde::{Serialize, Deserialize};
use std::path::Path;

/// Supported data formats
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum DataFormat {
    MzML,
    MzParquet,
    Unknown,
}

/// Format detection result with confidence
#[derive(Debug, Clone)]
pub struct FormatDetection {
    pub format: DataFormat,
    pub confidence: f64,
}

impl FormatDetection {
    pub fn new(format: DataFormat, confidence: f64) -> Self {
        Self { format, confidence }
    }
    
    /// High confidence detection (>0.8)
    pub fn is_confident(&self) -> bool {
        self.confidence > 0.8
    }
}

/// Detect data format from file extension and content
pub fn detect_format<P: AsRef<Path>>(path: P) -> FormatDetection {
    let path = path.as_ref();
    
    // Check file extension
    if let Some(ext) = path.extension() {
        match ext.to_string_lossy().to_lowercase().as_str() {
            "mzml" => return FormatDetection::new(DataFormat::MzML, 0.9),
            "parquet" => {
                // Check if it's ms2parquet by filename pattern
                if path.file_stem()
                    .map(|s| s.to_string_lossy().contains("ms2"))
                    .unwrap_or(false) 
                {
                    return FormatDetection::new(DataFormat::MzParquet, 0.85);
                }
                return FormatDetection::new(DataFormat::MzParquet, 0.5);
            },
            _ => {}
        }
    }
    
    FormatDetection::new(DataFormat::Unknown, 0.0)
}

impl std::fmt::Display for DataFormat {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DataFormat::MzML => write!(f, "mzML"),
            DataFormat::MzParquet => write!(f, "ms2parquet"),
            DataFormat::Unknown => write!(f, "Unknown"),
        }
    }
}