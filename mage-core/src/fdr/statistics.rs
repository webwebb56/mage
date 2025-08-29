//! FDR statistics and analysis
//!
//! Statistical analysis tools for FDR control including discriminative score
//! distribution analysis and target-decoy validation.

use serde::{Serialize, Deserialize};

/// FDR control statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FDRStats {
    /// Number of target hits
    pub target_hits: u64,
    /// Number of decoy hits
    pub decoy_hits: u64,
    /// Estimated FDR
    pub estimated_fdr: f64,
    /// Average discriminative score
    pub avg_score: f64,
    /// Minimum score
    pub min_score: f64,
    /// Maximum score
    pub max_score: f64,
}

impl FDRStats {
    /// Create new FDR stats
    pub fn new() -> Self {
        Self {
            target_hits: 0,
            decoy_hits: 0,
            estimated_fdr: 0.0,
            avg_score: 0.0,
            min_score: 0.0,
            max_score: 0.0,
        }
    }
    
    /// Get total hits
    pub fn total_hits(&self) -> u64 {
        self.target_hits + self.decoy_hits
    }
    
    /// Get target hit rate
    pub fn target_rate(&self) -> f64 {
        if self.total_hits() > 0 {
            self.target_hits as f64 / self.total_hits() as f64
        } else {
            0.0
        }
    }
    
    /// Check if FDR control is valid
    pub fn is_valid(&self) -> bool {
        self.estimated_fdr >= 0.0 && self.estimated_fdr <= 1.0
    }
}

impl Default for FDRStats {
    fn default() -> Self {
        Self::new()
    }
}

/// Discriminative score statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscriminativeStats {
    /// Score distribution percentiles
    pub percentiles: Vec<f64>,
    /// Score histogram bins
    pub histogram_bins: Vec<f64>,
    /// Score histogram counts
    pub histogram_counts: Vec<u64>,
    /// Target score distribution
    pub target_distribution: ScoreDistribution,
    /// Decoy score distribution
    pub decoy_distribution: ScoreDistribution,
}

/// Score distribution statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScoreDistribution {
    /// Mean score
    pub mean: f64,
    /// Standard deviation
    pub std_dev: f64,
    /// Median score
    pub median: f64,
    /// Number of samples
    pub count: u64,
    /// Distribution skewness
    pub skewness: f64,
}

impl DiscriminativeStats {
    /// Create new discriminative stats
    pub fn new() -> Self {
        Self {
            percentiles: Vec::new(),
            histogram_bins: Vec::new(),
            histogram_counts: Vec::new(),
            target_distribution: ScoreDistribution::new(),
            decoy_distribution: ScoreDistribution::new(),
        }
    }
    
    /// Calculate separation between target and decoy distributions
    pub fn calculate_separation(&self) -> f64 {
        let target_mean = self.target_distribution.mean;
        let decoy_mean = self.decoy_distribution.mean;
        let pooled_std = (self.target_distribution.std_dev + self.decoy_distribution.std_dev) / 2.0;
        
        if pooled_std > 0.0 {
            (target_mean - decoy_mean).abs() / pooled_std
        } else {
            0.0
        }
    }
}

impl Default for DiscriminativeStats {
    fn default() -> Self {
        Self::new()
    }
}

impl ScoreDistribution {
    /// Create new score distribution
    pub fn new() -> Self {
        Self {
            mean: 0.0,
            std_dev: 0.0,
            median: 0.0,
            count: 0,
            skewness: 0.0,
        }
    }
    
    /// Calculate distribution from scores
    pub fn from_scores(scores: &[f64]) -> Self {
        if scores.is_empty() {
            return Self::new();
        }
        
        let count = scores.len() as u64;
        let mean = scores.iter().sum::<f64>() / count as f64;
        
        let variance = scores.iter()
            .map(|&x| (x - mean).powi(2))
            .sum::<f64>() / count as f64;
        let std_dev = variance.sqrt();
        
        let mut sorted_scores = scores.to_vec();
        sorted_scores.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let median = if count % 2 == 0 {
            let mid = count as usize / 2;
            (sorted_scores[mid - 1] + sorted_scores[mid]) / 2.0
        } else {
            sorted_scores[count as usize / 2]
        };
        
        // Calculate skewness
        let skewness = if std_dev > 0.0 {
            scores.iter()
                .map(|&x| ((x - mean) / std_dev).powi(3))
                .sum::<f64>() / count as f64
        } else {
            0.0
        };
        
        Self {
            mean,
            std_dev,
            median,
            count,
            skewness,
        }
    }
}

impl Default for ScoreDistribution {
    fn default() -> Self {
        Self::new()
    }
}