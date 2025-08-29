//! Ion mobility support for timsTOF data
//!
//! This module provides support for ion mobility data processing,
//! particularly for Bruker timsTOF instruments using ms2parquet format.

use serde::{Serialize, Deserialize};
use crate::data::{ExtractedFeature, MobilityInfo};

/// Ion mobility processing configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MobilityConfig {
    /// Enable ion mobility processing
    pub enabled: bool,
    /// CCS calibration parameters
    pub ccs_calibration: Option<CCSCalibration>,
    /// Mobility window for feature grouping
    pub mobility_window: f64,
}

/// CCS calibration parameters for timsTOF
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CCSCalibration {
    pub beta: f64,
    pub tfix: f64,
}

impl Default for MobilityConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            ccs_calibration: None,
            mobility_window: 2.0, // ms
        }
    }
}

/// Ion mobility processor for timsTOF data
pub struct MobilityProcessor {
    config: MobilityConfig,
}

impl MobilityProcessor {
    pub fn new(config: MobilityConfig) -> Self {
        Self { config }
    }
    
    /// Calculate CCS from mobility data
    pub fn calculate_ccs(&self, mobility_info: &MobilityInfo, mz: f64) -> Option<f64> {
        if let Some(cal) = &self.config.ccs_calibration {
            // CCS = charge * beta * sqrt(reduced_mass) / (drift_time - tfix)
            let charge = 1.0; // Assume single charge for now
            let reduced_mass = mz / 1000.0; // Simplified
            let effective_drift_time = mobility_info.drift_time_ms - cal.tfix;
            
            if effective_drift_time > 0.0 {
                let ccs = charge * cal.beta * reduced_mass.sqrt() / effective_drift_time;
                return Some(ccs);
            }
        }
        None
    }
    
    /// Group features by mobility
    pub fn group_by_mobility(&self, features: Vec<ExtractedFeature>) -> Vec<Vec<ExtractedFeature>> {
        if !self.config.enabled {
            return vec![features];
        }
        
        let mut groups = Vec::new();
        let mut remaining_features = features;
        
        while !remaining_features.is_empty() {
            let seed = remaining_features.remove(0);
            let mut group = vec![seed.clone()];
            
            if let Some(seed_mobility) = &seed.mobility_info {
                let mut i = 0;
                while i < remaining_features.len() {
                    if let Some(feature_mobility) = &remaining_features[i].mobility_info {
                        let drift_diff = (seed_mobility.drift_time_ms - feature_mobility.drift_time_ms).abs();
                        if drift_diff <= self.config.mobility_window {
                            group.push(remaining_features.remove(i));
                        } else {
                            i += 1;
                        }
                    } else {
                        i += 1;
                    }
                }
            }
            
            groups.push(group);
        }
        
        groups
    }
    
    /// Enhance features with CCS calculations
    pub fn enhance_features(&self, mut features: Vec<ExtractedFeature>) -> Vec<ExtractedFeature> {
        for feature in &mut features {
            if let Some(mobility_info) = &mut feature.mobility_info {
                if let Some(ccs) = self.calculate_ccs(mobility_info, feature.mz) {
                    mobility_info.ccs = Some(ccs);
                }
            }
        }
        features
    }
}