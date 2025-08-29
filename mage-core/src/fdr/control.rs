//! FDR control algorithms and configuration
//!
//! Implements target-decoy competition for FDR control with support for
//! peptide-level and protein-level FDR thresholds.

use crate::data::ScoredFeature;
use crate::fdr::{FDRStats, FDRAccumulator};
use crate::error::MageResult;
use serde::{Serialize, Deserialize};

/// FDR control configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FDRConfig {
    /// Peptide-level FDR threshold
    pub peptide_threshold: f64,
    /// Protein-level FDR threshold (optional)
    pub protein_threshold: Option<f64>,
    /// PSM-level FDR threshold (optional)
    pub psm_threshold: Option<f64>,
    /// Minimum number of PSMs required
    pub min_psms: usize,
    /// Use separate FDR for each charge state
    pub separate_charge_fdr: bool,
    /// Competition method
    pub competition_method: CompetitionMethod,
}

/// FDR competition methods
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum CompetitionMethod {
    /// Standard target-decoy competition
    TargetDecoy,
    /// Picked protein FDR
    PickedProtein,
    /// Combined target-decoy competition
    Combined,
}

impl Default for FDRConfig {
    fn default() -> Self {
        Self {
            peptide_threshold: 0.01,
            protein_threshold: Some(0.01),
            psm_threshold: Some(0.01),
            min_psms: 1,
            separate_charge_fdr: false,
            competition_method: CompetitionMethod::TargetDecoy,
        }
    }
}

/// FDR control result
#[derive(Debug, Clone)]
pub struct FDRResult {
    /// Features passing FDR threshold
    pub passing_features: Vec<ScoredFeature>,
    /// FDR statistics
    pub stats: FDRStats,
    /// Score threshold used
    pub score_threshold: f64,
    /// Number of features processed
    pub total_features: usize,
}

/// FDR controller
pub struct FDRController {
    config: FDRConfig,
    accumulator: FDRAccumulator,
}

impl FDRController {
    /// Create new FDR controller
    pub fn new(config: FDRConfig) -> Self {
        Self {
            config: config.clone(),
            accumulator: FDRAccumulator::new(config),
        }
    }
    
    /// Process batch of scored features
    pub async fn process_batch(&mut self, features: Vec<ScoredFeature>) -> MageResult<()> {
        self.accumulator.add_batch(features).await
    }
    
    /// Finalize FDR control and return results
    pub async fn finalize(&mut self) -> MageResult<FDRResult> {
        // Get all accumulated features
        let all_features = self.accumulator.get_all_features();
        
        // Sort by discriminative score (descending)
        let mut sorted_features = all_features;
        sorted_features.sort_by(|a, b| {
            b.discriminative_score.partial_cmp(&a.discriminative_score).unwrap()
        });
        
        // Calculate FDR thresholds
        let score_threshold = self.calculate_threshold(&sorted_features)?;
        
        // Filter features passing threshold
        let passing_features: Vec<ScoredFeature> = sorted_features
            .into_iter()
            .filter(|f| f.discriminative_score >= score_threshold)
            .collect();
        
        // Calculate statistics
        let stats = self.calculate_stats(&passing_features)?;
        
        Ok(FDRResult {
            total_features: passing_features.len() + stats.decoy_hits as usize,
            passing_features,
            stats,
            score_threshold,
        })
    }
    
    /// Calculate score threshold for FDR control
    fn calculate_threshold(&self, sorted_features: &[ScoredFeature]) -> MageResult<f64> {
        let mut target_count = 0;
        let mut decoy_count = 0;
        
        for feature in sorted_features {
            if feature.is_target() {
                target_count += 1;
            } else {
                decoy_count += 1;
            }
            
            // Calculate current FDR
            let current_fdr = if target_count > 0 {
                (decoy_count as f64) / (target_count as f64)
            } else {
                1.0
            };
            
            // Check if we exceed threshold
            if current_fdr > self.config.peptide_threshold {
                // Return score of previous feature (if any)
                if target_count > 1 {
                    // Find the previous target
                    for (i, f) in sorted_features.iter().enumerate().rev() {
                        if f.is_target() && i < sorted_features.len() - 1 {
                            return Ok(f.discriminative_score);
                        }
                    }
                }
                return Ok(1.0); // No features pass
            }
        }
        
        // All features pass
        Ok(0.0)
    }
    
    /// Calculate FDR statistics
    fn calculate_stats(&self, features: &[ScoredFeature]) -> MageResult<FDRStats> {
        let mut target_hits = 0;
        let mut decoy_hits = 0;
        let mut score_sum = 0.0;
        let mut score_min = f64::MAX;
        let mut score_max = f64::MIN;
        
        for feature in features {
            if feature.is_target() {
                target_hits += 1;
            } else {
                decoy_hits += 1;
            }
            
            score_sum += feature.discriminative_score;
            score_min = score_min.min(feature.discriminative_score);
            score_max = score_max.max(feature.discriminative_score);
        }
        
        let total = features.len() as u64;
        let estimated_fdr = if target_hits > 0 {
            (decoy_hits as f64) / (target_hits as f64)
        } else {
            0.0
        };
        
        let avg_score = if total > 0 {
            score_sum / (total as f64)
        } else {
            0.0
        };
        
        Ok(FDRStats {
            target_hits,
            decoy_hits,
            estimated_fdr,
            avg_score,
            min_score: if score_min != f64::MAX { score_min } else { 0.0 },
            max_score: if score_max != f64::MIN { score_max } else { 0.0 },
        })
    }
    
    /// Get accumulator statistics
    pub fn get_accumulator_stats(&self) -> crate::fdr::AccumulatorStats {
        self.accumulator.get_stats()
    }
    
    /// Reset controller for new analysis
    pub fn reset(&mut self) {
        self.accumulator = FDRAccumulator::new(self.config.clone());
    }
}