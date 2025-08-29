//! Feature extraction for ML scoring
//!
//! Extracts discriminative features from mass spectrometry data for machine learning
//! models, including spectral features, retention time, and mobility information.

use crate::data::{ExtractedFeature, MobilityInfo};
use crate::error::MageResult;
use serde::{Serialize, Deserialize};

/// ML feature vector
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MLFeatures {
    /// Spectral intensity features
    pub intensity_features: Vec<f32>,
    /// Mass accuracy features
    pub mass_features: Vec<f32>,
    /// Retention time features
    pub rt_features: Vec<f32>,
    /// Ion mobility features (if available)
    pub mobility_features: Option<Vec<f32>>,
    /// Raw feature vector for models
    pub feature_vector: Vec<f32>,
}

impl MLFeatures {
    /// Create new ML features
    pub fn new(
        intensity_features: Vec<f32>,
        mass_features: Vec<f32>,
        rt_features: Vec<f32>,
        mobility_features: Option<Vec<f32>>,
    ) -> Self {
        let mut feature_vector = Vec::new();
        feature_vector.extend(&intensity_features);
        feature_vector.extend(&mass_features);
        feature_vector.extend(&rt_features);
        
        if let Some(mobility) = &mobility_features {
            feature_vector.extend(mobility);
        }
        
        Self {
            intensity_features,
            mass_features,
            rt_features,
            mobility_features,
            feature_vector,
        }
    }
    
    /// Get feature vector length
    pub fn len(&self) -> usize {
        self.feature_vector.len()
    }
    
    /// Check if features are empty
    pub fn is_empty(&self) -> bool {
        self.feature_vector.is_empty()
    }
}

/// Feature extraction engine
pub struct FeatureExtractor {
    /// Number of intensity bins
    intensity_bins: usize,
    /// Mass tolerance for features
    mass_tolerance: f64,
}

impl FeatureExtractor {
    /// Create new feature extractor
    pub fn new() -> Self {
        Self {
            intensity_bins: 10,
            mass_tolerance: 10.0, // ppm
        }
    }
    
    /// Extract features from single extracted feature
    pub fn extract(&self, feature: &ExtractedFeature) -> MageResult<MLFeatures> {
        let intensity_features = self.extract_intensity_features(feature);
        let mass_features = self.extract_mass_features(feature);
        let rt_features = self.extract_rt_features(feature);
        let mobility_features = self.extract_mobility_features(feature);
        
        Ok(MLFeatures::new(
            intensity_features,
            mass_features,
            rt_features,
            mobility_features,
        ))
    }
    
    /// Extract features from batch
    pub fn extract_batch(&self, features: &[ExtractedFeature]) -> MageResult<Vec<MLFeatures>> {
        let mut ml_features = Vec::new();
        
        for feature in features {
            ml_features.push(self.extract(feature)?);
        }
        
        Ok(ml_features)
    }
    
    /// Extract intensity-based features
    fn extract_intensity_features(&self, feature: &ExtractedFeature) -> Vec<f32> {
        let mut features = Vec::new();
        
        // Log intensity
        features.push(feature.intensity.log10() as f32);
        
        // Intensity rank (mock for now)
        features.push(0.5);
        
        // Intensity percentiles (mock)
        features.extend(vec![0.1, 0.25, 0.5, 0.75, 0.9]);
        
        // Pad to expected size
        while features.len() < self.intensity_bins {
            features.push(0.0);
        }
        
        features.truncate(self.intensity_bins);
        features
    }
    
    /// Extract mass-based features
    fn extract_mass_features(&self, feature: &ExtractedFeature) -> Vec<f32> {
        let mut features = Vec::new();
        
        // m/z value (normalized)
        features.push((feature.mz / 1000.0) as f32);
        
        // Mass accuracy (mock - would need theoretical mass)
        features.push(1.0); // Assume perfect accuracy
        
        // Mass error in ppm (mock)
        features.push(0.0);
        
        // Isotope pattern score (mock)
        features.push(0.8);
        
        features
    }
    
    /// Extract retention time features
    fn extract_rt_features(&self, feature: &ExtractedFeature) -> Vec<f32> {
        let mut features = Vec::new();
        
        // RT value (normalized to minutes)
        features.push((feature.rt / 60.0) as f32);
        
        // RT prediction score (mock)
        features.push(0.7);
        
        // RT deviation (mock)
        features.push(0.1);
        
        features
    }
    
    /// Extract mobility features (if available)
    fn extract_mobility_features(&self, feature: &ExtractedFeature) -> Option<Vec<f32>> {
        if let Some(mobility) = &feature.mobility_info {
            let mut features = Vec::new();
            
            // Drift time
            features.push((mobility.drift_time_ms / 100.0) as f32);
            
            // Mobility index (normalized)
            features.push((mobility.mobility_index as f32) / 256.0);
            
            // CCS (if available)
            if let Some(ccs) = mobility.ccs {
                features.push((ccs / 1000.0) as f32);
            } else {
                features.push(0.0);
            }
            
            // Mobility score (mock)
            features.push(0.6);
            
            Some(features)
        } else {
            None
        }
    }
}

impl Default for FeatureExtractor {
    fn default() -> Self {
        Self::new()
    }
}