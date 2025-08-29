//! Feature extraction and representation for Mage
//!
//! This module defines the core data structures for representing extracted features,
//! scored features, and associated metadata from mass spectrometry data.

use serde::{Serialize, Deserialize};

/// Extracted feature from mass spectrometry data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtractedFeature {
    /// Unique feature identifier
    pub id: String,
    /// Retention time in seconds
    pub rt: f64,
    /// Mass-to-charge ratio
    pub mz: f64,
    /// Peak intensity
    pub intensity: f64,
    /// Run identifier
    pub run_id: String,
    /// Whether this is a decoy feature
    pub is_decoy: bool,
    /// Ion mobility information (if available)
    pub mobility_info: Option<MobilityInfo>,
}

/// Scored feature with machine learning confidence
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScoredFeature {
    /// The underlying feature
    pub feature: ExtractedFeature,
    /// Primary discriminative score (0.0 - 1.0)
    pub discriminative_score: f64,
    /// ML model confidence (0.0 - 1.0)
    pub ml_confidence: f64,
    /// Additional scoring metadata
    pub scoring_info: Option<ScoringInfo>,
}

/// Additional scoring information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScoringInfo {
    /// Individual model scores
    pub model_scores: Vec<f64>,
    /// Feature vector used for scoring
    pub features: Option<Vec<f32>>,
    /// Processing time in microseconds
    pub processing_time_us: u64,
}

/// Spectrum data structure for internal processing
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Spectrum {
    pub scan_number: u32,
    pub ms_level: u8,
    pub rt: f64, // retention time in seconds
    pub precursor_mz: Option<f64>,
    pub precursor_charge: Option<i32>,
    pub mz_array: Vec<f64>,
    pub intensity_array: Vec<f64>,
    pub base_peak_mz: f64,
    pub base_peak_intensity: f64,
    pub total_ion_current: f64,
    /// Ion mobility drift time (if available)
    pub mobility_drift_time: Option<f64>,
}

/// Run metadata extracted from files
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunMetadata {
    pub run_id: String,
    pub instrument_model: Option<String>,
    pub acquisition_date: Option<String>,
    pub ms1_spectra_count: usize,
    pub ms2_spectra_count: usize,
    pub rt_range: (f64, f64),
    pub mz_range: (f64, f64),
    /// Ion mobility support
    pub has_mobility: bool,
    pub mobility_range: Option<(f64, f64)>,
}

/// Ion mobility information for timsTOF data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MobilityInfo {
    /// Drift time in milliseconds
    pub drift_time_ms: f64,
    /// Mobility index from ms2parquet
    pub mobility_index: i16,
    /// Whether this feature has mobility data
    pub has_mobility: bool,
    /// Collision cross section (if calculated)
    pub ccs: Option<f64>,
}

impl ExtractedFeature {
    /// Create a new extracted feature
    pub fn new(id: String, rt: f64, mz: f64, intensity: f64, run_id: String) -> Self {
        Self {
            id,
            rt,
            mz,
            intensity,
            run_id,
            is_decoy: false,
            mobility_info: None,
        }
    }
    
    /// Create a decoy feature
    pub fn decoy(id: String, rt: f64, mz: f64, intensity: f64, run_id: String) -> Self {
        Self {
            id,
            rt,
            mz,
            intensity,
            run_id,
            is_decoy: true,
            mobility_info: None,
        }
    }
    
    /// Add mobility information
    pub fn with_mobility(mut self, mobility_info: MobilityInfo) -> Self {
        self.mobility_info = Some(mobility_info);
        self
    }
}

impl ScoredFeature {
    /// Create a new scored feature
    pub fn new(feature: ExtractedFeature, discriminative_score: f64, ml_confidence: f64) -> Self {
        Self {
            feature,
            discriminative_score,
            ml_confidence,
            scoring_info: None,
        }
    }
    
    /// Add detailed scoring information
    pub fn with_scoring_info(mut self, scoring_info: ScoringInfo) -> Self {
        self.scoring_info = Some(scoring_info);
        self
    }
    
    /// Get the feature ID
    pub fn id(&self) -> &str {
        &self.feature.id
    }
    
    /// Check if this is a target (non-decoy) feature
    pub fn is_target(&self) -> bool {
        !self.feature.is_decoy
    }
    
    /// Check if this feature has ion mobility information
    pub fn has_mobility(&self) -> bool {
        self.feature.mobility_info.is_some()
    }
}