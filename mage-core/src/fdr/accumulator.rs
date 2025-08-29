//! Streaming FDR accumulator for memory-efficient processing
//!
//! Efficiently accumulates scored features for FDR control with memory management
//! and streaming support for large datasets.

use crate::data::ScoredFeature;
use crate::fdr::FDRConfig;
use crate::error::MageResult;
use serde::{Serialize, Deserialize};
use std::collections::VecDeque;

/// FDR accumulator statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccumulatorStats {
    /// Total features processed
    pub total_processed: u64,
    /// Current memory usage (MB)
    pub memory_usage_mb: f64,
    /// Number of batches processed
    pub batches_processed: u64,
    /// Average batch size
    pub avg_batch_size: f64,
}

impl AccumulatorStats {
    pub fn new() -> Self {
        Self {
            total_processed: 0,
            memory_usage_mb: 0.0,
            batches_processed: 0,
            avg_batch_size: 0.0,
        }
    }
}

impl Default for AccumulatorStats {
    fn default() -> Self {
        Self::new()
    }
}

/// Streaming FDR accumulator
pub struct FDRAccumulator {
    config: FDRConfig,
    features: VecDeque<ScoredFeature>,
    stats: AccumulatorStats,
    max_memory_mb: f64,
}

impl FDRAccumulator {
    /// Create new FDR accumulator
    pub fn new(config: FDRConfig) -> Self {
        Self {
            config,
            features: VecDeque::new(),
            stats: AccumulatorStats::new(),
            max_memory_mb: 1024.0, // 1GB default
        }
    }
    
    /// Add batch of features
    pub async fn add_batch(&mut self, features: Vec<ScoredFeature>) -> MageResult<()> {
        let batch_size = features.len();
        
        // Add features to accumulator
        for feature in features {
            self.features.push_back(feature);
        }
        
        // Update statistics
        self.stats.total_processed += batch_size as u64;
        self.stats.batches_processed += 1;
        self.stats.avg_batch_size = self.stats.total_processed as f64 / self.stats.batches_processed as f64;
        
        // Estimate memory usage (rough calculation)
        self.stats.memory_usage_mb = (self.features.len() * std::mem::size_of::<ScoredFeature>()) as f64 / (1024.0 * 1024.0);
        
        // Check memory limits and potentially spill to disk
        if self.stats.memory_usage_mb > self.max_memory_mb {
            self.manage_memory().await?;
        }
        
        Ok(())
    }
    
    /// Get all accumulated features
    pub fn get_all_features(&self) -> Vec<ScoredFeature> {
        self.features.iter().cloned().collect()
    }
    
    /// Get features above score threshold
    pub fn get_features_above_threshold(&self, threshold: f64) -> Vec<ScoredFeature> {
        self.features
            .iter()
            .filter(|f| f.discriminative_score >= threshold)
            .cloned()
            .collect()
    }
    
    /// Get top N features by score
    pub fn get_top_features(&self, n: usize) -> Vec<ScoredFeature> {
        let mut features: Vec<ScoredFeature> = self.features.iter().cloned().collect();
        features.sort_by(|a, b| b.discriminative_score.partial_cmp(&a.discriminative_score).unwrap());
        features.truncate(n);
        features
    }
    
    /// Get accumulator statistics
    pub fn get_stats(&self) -> AccumulatorStats {
        self.stats.clone()
    }
    
    /// Manage memory by removing low-scoring features
    async fn manage_memory(&mut self) -> MageResult<()> {
        // Sort features by score to keep best ones
        let mut features_vec: Vec<ScoredFeature> = self.features.drain(..).collect();
        features_vec.sort_by(|a, b| b.discriminative_score.partial_cmp(&a.discriminative_score).unwrap());
        
        // Keep only top 50% of features to reduce memory
        let keep_count = features_vec.len() / 2;
        features_vec.truncate(keep_count);
        
        // Rebuild deque
        self.features = features_vec.into_iter().collect();
        
        // Update memory usage
        self.stats.memory_usage_mb = (self.features.len() * std::mem::size_of::<ScoredFeature>()) as f64 / (1024.0 * 1024.0);
        
        Ok(())
    }
    
    /// Clear all accumulated features
    pub fn clear(&mut self) {
        self.features.clear();
        self.stats.memory_usage_mb = 0.0;
    }
    
    /// Get current feature count
    pub fn len(&self) -> usize {
        self.features.len()
    }
    
    /// Check if accumulator is empty
    pub fn is_empty(&self) -> bool {
        self.features.is_empty()
    }
    
    /// Set maximum memory usage
    pub fn set_max_memory_mb(&mut self, max_memory_mb: f64) {
        self.max_memory_mb = max_memory_mb;
    }
    
    /// Get target/decoy counts
    pub fn get_target_decoy_counts(&self) -> (usize, usize) {
        let mut target_count = 0;
        let mut decoy_count = 0;
        
        for feature in &self.features {
            if feature.is_target() {
                target_count += 1;
            } else {
                decoy_count += 1;
            }
        }
        
        (target_count, decoy_count)
    }
}