//! ML scoring engine for peptide identification
//!
//! Ensemble scoring system combining multiple ML models with confidence estimation
//! and graceful degradation for robust performance.

use crate::data::{ExtractedFeature, ScoredFeature};
use crate::ml::{MLFeatures, ModelEnsemble};
use crate::error::MageResult;
use serde::{Serialize, Deserialize};

/// ML scoring configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScoringConfig {
    /// Primary model weight (0.0-1.0)
    pub primary_model_weight: f64,
    /// Secondary model weight (0.0-1.0)
    pub secondary_model_weight: f64,
    /// Minimum confidence threshold
    pub min_confidence: f64,
    /// Enable fallback scoring
    pub enable_fallback: bool,
    /// Batch size for scoring
    pub batch_size: usize,
}

impl Default for ScoringConfig {
    fn default() -> Self {
        Self {
            primary_model_weight: 0.7,
            secondary_model_weight: 0.3,
            min_confidence: 0.5,
            enable_fallback: true,
            batch_size: 1000,
        }
    }
}

/// ML scoring result
#[derive(Debug, Clone)]
pub struct ScoringResult {
    pub discriminative_score: f64,
    pub confidence: f64,
    pub model_scores: Vec<f64>,
    pub used_fallback: bool,
}

/// High-performance ML scorer
pub struct MLScorer {
    config: ScoringConfig,
    ensemble: Option<ModelEnsemble>,
    feature_extractor: crate::ml::FeatureExtractor,
}

impl MLScorer {
    /// Create new ML scorer
    pub fn new(config: ScoringConfig) -> Self {
        Self {
            config,
            ensemble: None,
            feature_extractor: crate::ml::FeatureExtractor::new(),
        }
    }
    
    /// Initialize ML models
    pub async fn initialize(&mut self) -> MageResult<()> {
        self.ensemble = Some(ModelEnsemble::load().await?);
        Ok(())
    }
    
    /// Score batch of features
    pub async fn score_batch(&mut self, features: Vec<ExtractedFeature>) -> MageResult<Vec<ScoredFeature>> {
        let mut scored_features = Vec::new();
        
        for batch in features.chunks(self.config.batch_size) {
            let batch_results = self.score_batch_internal(batch.to_vec()).await?;
            scored_features.extend(batch_results);
        }
        
        Ok(scored_features)
    }
    
    /// Internal batch scoring
    async fn score_batch_internal(&mut self, features: Vec<ExtractedFeature>) -> MageResult<Vec<ScoredFeature>> {
        let mut scored_features = Vec::new();
        
        // Extract ML features
        let ml_features = self.feature_extractor.extract_batch(&features)?;
        
        // Score with ensemble or fallback
        let scoring_results = if let Some(ensemble) = &mut self.ensemble {
            let results = Self::score_with_ensemble_static(&self.config, ensemble, &ml_features).await?;
            results
        } else if self.config.enable_fallback {
            self.score_with_fallback(&features)?
        } else {
            return Err(anyhow::anyhow!("No ML models available and fallback disabled").into());
        };
        
        // Create scored features
        for (feature, result) in features.into_iter().zip(scoring_results) {
            let scored_feature = ScoredFeature::new(
                feature,
                result.discriminative_score,
                result.confidence,
            );
            
            scored_features.push(scored_feature);
        }
        
        Ok(scored_features)
    }
    
    /// Score with ML ensemble (static version)
    async fn score_with_ensemble_static(
        config: &ScoringConfig,
        ensemble: &mut ModelEnsemble,
        ml_features: &[MLFeatures],
    ) -> MageResult<Vec<ScoringResult>> {
        let primary_scores = ensemble.score_primary(ml_features).await?;
        let secondary_scores = ensemble.score_secondary(ml_features).await?;
        
        let mut results = Vec::new();
        
        for (primary, secondary) in primary_scores.into_iter().zip(secondary_scores) {
            let discriminative_score = primary * config.primary_model_weight 
                + secondary * config.secondary_model_weight;
            
            let confidence = (primary + secondary) / 2.0;
            
            results.push(ScoringResult {
                discriminative_score,
                confidence,
                model_scores: vec![primary, secondary],
                used_fallback: false,
            });
        }
        
        Ok(results)
    }
    
    /// Fallback heuristic scoring
    fn score_with_fallback(&self, features: &[ExtractedFeature]) -> MageResult<Vec<ScoringResult>> {
        let mut results = Vec::new();
        
        for feature in features {
            // Simple heuristic based on intensity and mass accuracy
            let intensity_score = (feature.intensity.log10() - 2.0).max(0.0).min(1.0);
            let mass_score = 0.8; // Assume good mass accuracy
            
            let discriminative_score = (intensity_score + mass_score) / 2.0;
            let confidence = 0.3; // Low confidence for fallback
            
            results.push(ScoringResult {
                discriminative_score,
                confidence,
                model_scores: vec![intensity_score, mass_score],
                used_fallback: true,
            });
        }
        
        Ok(results)
    }
    
    /// Get scoring statistics
    pub fn get_stats(&self) -> ScoringStats {
        ScoringStats {
            has_ensemble: self.ensemble.is_some(),
            fallback_enabled: self.config.enable_fallback,
            batch_size: self.config.batch_size,
        }
    }
}

/// Scoring statistics
#[derive(Debug, Clone)]
pub struct ScoringStats {
    pub has_ensemble: bool,
    pub fallback_enabled: bool,
    pub batch_size: usize,
}