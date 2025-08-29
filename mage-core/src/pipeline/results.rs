//! Pipeline results and analysis output
//!
//! Structures for capturing and reporting pipeline execution results,
//! including statistics, timing information, and analysis outcomes.

use crate::fdr::FDRStats;
use crate::pipeline::ExecutionStats;
use serde::{Serialize, Deserialize};
use std::time::Duration;

/// Complete pipeline results
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PipelineResults {
    /// Total features processed
    pub total_features: usize,
    /// Features passing FDR threshold
    pub features_passing_fdr: usize,
    /// Total execution time
    pub total_time: Duration,
    /// FDR control statistics
    pub fdr_stats: FDRStats,
    /// Execution statistics
    pub execution_stats: ExecutionStats,
}

impl PipelineResults {
    /// Get processing rate (features per second)
    pub fn processing_rate(&self) -> f64 {
        if self.total_time.as_secs_f64() > 0.0 {
            self.total_features as f64 / self.total_time.as_secs_f64()
        } else {
            0.0
        }
    }
    
    /// Get FDR control efficiency (passing rate)
    pub fn fdr_efficiency(&self) -> f64 {
        if self.total_features > 0 {
            self.features_passing_fdr as f64 / self.total_features as f64
        } else {
            0.0
        }
    }
    
    /// Generate summary report
    pub fn summary(&self) -> String {
        format!(
            "Mage Pipeline Results Summary\n\
            =============================\n\
            Total features processed: {}\n\
            Features passing FDR: {} ({:.1}%)\n\
            Processing time: {:.2}s\n\
            Processing rate: {:.1} features/sec\n\
            Target hits: {}\n\
            Decoy hits: {}\n\
            Estimated FDR: {:.3}\n\
            Average score: {:.3}",
            self.total_features,
            self.features_passing_fdr,
            self.fdr_efficiency() * 100.0,
            self.total_time.as_secs_f64(),
            self.processing_rate(),
            self.fdr_stats.target_hits,
            self.fdr_stats.decoy_hits,
            self.fdr_stats.estimated_fdr,
            self.fdr_stats.avg_score
        )
    }
}

/// Analysis results for specific datasets
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalysisResults {
    /// Dataset identifier
    pub dataset_id: String,
    /// Pipeline results
    pub pipeline_results: PipelineResults,
    /// Quality metrics
    pub quality_metrics: QualityMetrics,
    /// Performance benchmarks
    pub benchmarks: Option<BenchmarkResults>,
}

/// Quality metrics for analysis validation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QualityMetrics {
    /// Score distribution separation
    pub score_separation: f64,
    /// RT alignment quality (if applicable)
    pub rt_alignment_quality: Option<f64>,
    /// Mass accuracy (ppm)
    pub mass_accuracy_ppm: f64,
    /// Feature detection consistency
    pub detection_consistency: f64,
}

/// Performance benchmark results
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BenchmarkResults {
    /// Throughput (features per second)
    pub throughput_fps: f64,
    /// Memory efficiency (MB per 1000 features)
    pub memory_efficiency: f64,
    /// CPU utilization percentage
    pub cpu_utilization: f64,
    /// Disk I/O rate (MB/s)
    pub disk_io_rate: f64,
}

impl Default for QualityMetrics {
    fn default() -> Self {
        Self {
            score_separation: 0.0,
            rt_alignment_quality: None,
            mass_accuracy_ppm: 10.0,
            detection_consistency: 0.0,
        }
    }
}

impl AnalysisResults {
    /// Create new analysis results
    pub fn new(dataset_id: String, pipeline_results: PipelineResults) -> Self {
        Self {
            dataset_id,
            pipeline_results,
            quality_metrics: QualityMetrics::default(),
            benchmarks: None,
        }
    }
    
    /// Add quality metrics
    pub fn with_quality_metrics(mut self, metrics: QualityMetrics) -> Self {
        self.quality_metrics = metrics;
        self
    }
    
    /// Add benchmark results
    pub fn with_benchmarks(mut self, benchmarks: BenchmarkResults) -> Self {
        self.benchmarks = Some(benchmarks);
        self
    }
    
    /// Generate comprehensive report
    pub fn generate_report(&self) -> String {
        let mut report = self.pipeline_results.summary();
        
        report.push_str("\n\nQuality Metrics:\n");
        report.push_str(&format!("Score separation: {:.2}\n", self.quality_metrics.score_separation));
        report.push_str(&format!("Mass accuracy: {:.1} ppm\n", self.quality_metrics.mass_accuracy_ppm));
        
        if let Some(rt_quality) = self.quality_metrics.rt_alignment_quality {
            report.push_str(&format!("RT alignment quality: {:.3}\n", rt_quality));
        }
        
        if let Some(benchmarks) = &self.benchmarks {
            report.push_str("\nPerformance Benchmarks:\n");
            report.push_str(&format!("Throughput: {:.1} features/sec\n", benchmarks.throughput_fps));
            report.push_str(&format!("Memory efficiency: {:.2} MB/1k features\n", benchmarks.memory_efficiency));
            report.push_str(&format!("CPU utilization: {:.1}%\n", benchmarks.cpu_utilization));
            report.push_str(&format!("Disk I/O rate: {:.1} MB/s\n", benchmarks.disk_io_rate));
        }
        
        report
    }
}