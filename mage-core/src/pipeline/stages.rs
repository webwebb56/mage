//! Pipeline stage definitions and tracking
//!
//! Defines pipeline execution stages with progress tracking,
//! error handling, and performance monitoring.

use serde::{Serialize, Deserialize};
use std::time::{Duration, Instant};

/// Pipeline execution stages
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum PipelineStage {
    /// Data loading and format detection
    DataLoading,
    /// Feature extraction from raw data
    FeatureExtraction,
    /// Machine learning scoring
    MLScoring,
    /// FDR control and filtering
    FDRControl,
    /// Multi-run alignment
    Alignment,
    /// Results generation and export
    ResultsGeneration,
}

/// Stage execution result
#[derive(Debug, Clone)]
pub struct StageResult {
    /// Stage that was executed
    pub stage: PipelineStage,
    /// Execution time
    pub duration: Duration,
    /// Success status
    pub success: bool,
    /// Error message (if failed)
    pub error: Option<String>,
    /// Stage-specific statistics
    pub stats: StageStats,
}

/// Stage-specific statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StageStats {
    /// Items processed in this stage
    pub items_processed: u64,
    /// Memory usage peak (MB)
    pub peak_memory_mb: f64,
    /// CPU utilization percentage
    pub cpu_utilization: f64,
    /// Stage-specific metrics
    pub custom_metrics: std::collections::HashMap<String, f64>,
}

impl StageStats {
    /// Create new stage stats
    pub fn new() -> Self {
        Self {
            items_processed: 0,
            peak_memory_mb: 0.0,
            cpu_utilization: 0.0,
            custom_metrics: std::collections::HashMap::new(),
        }
    }
    
    /// Add custom metric
    pub fn add_metric<S: Into<String>>(&mut self, name: S, value: f64) {
        self.custom_metrics.insert(name.into(), value);
    }
    
    /// Get custom metric
    pub fn get_metric(&self, name: &str) -> Option<f64> {
        self.custom_metrics.get(name).copied()
    }
}

impl Default for StageStats {
    fn default() -> Self {
        Self::new()
    }
}

/// Pipeline stage tracker
pub struct StageTracker {
    current_stage: Option<PipelineStage>,
    stage_start: Option<Instant>,
    completed_stages: Vec<StageResult>,
}

impl StageTracker {
    /// Create new stage tracker
    pub fn new() -> Self {
        Self {
            current_stage: None,
            stage_start: None,
            completed_stages: Vec::new(),
        }
    }
    
    /// Start tracking a new stage
    pub fn start_stage(&mut self, stage: PipelineStage) {
        // Complete previous stage if any
        if let Some(_current) = self.current_stage.take() {
            self.complete_current_stage(false, Some("Stage interrupted by new stage".to_string()));
        }
        
        self.current_stage = Some(stage);
        self.stage_start = Some(Instant::now());
    }
    
    /// Complete current stage successfully
    pub fn complete_stage(&mut self, stats: StageStats) {
        self.complete_current_stage_with_stats(true, None, stats);
    }
    
    /// Complete current stage with error
    pub fn fail_stage(&mut self, error: String, stats: StageStats) {
        self.complete_current_stage_with_stats(false, Some(error), stats);
    }
    
    /// Complete current stage with default stats
    fn complete_current_stage(&mut self, success: bool, error: Option<String>) {
        self.complete_current_stage_with_stats(success, error, StageStats::new());
    }
    
    /// Complete current stage with provided stats
    fn complete_current_stage_with_stats(&mut self, success: bool, error: Option<String>, stats: StageStats) {
        if let (Some(stage), Some(start)) = (self.current_stage.take(), self.stage_start.take()) {
            let duration = start.elapsed();
            let result = StageResult {
                stage,
                duration,
                success,
                error,
                stats,
            };
            self.completed_stages.push(result);
        }
    }
    
    /// Get current stage
    pub fn current_stage(&self) -> Option<&PipelineStage> {
        self.current_stage.as_ref()
    }
    
    /// Get completed stages
    pub fn completed_stages(&self) -> &[StageResult] {
        &self.completed_stages
    }
    
    /// Get total execution time
    pub fn total_time(&self) -> Duration {
        self.completed_stages
            .iter()
            .map(|r| r.duration)
            .sum()
    }
    
    /// Check if any stage failed
    pub fn has_failures(&self) -> bool {
        self.completed_stages.iter().any(|r| !r.success)
    }
    
    /// Get stage by type
    pub fn get_stage_result(&self, stage: &PipelineStage) -> Option<&StageResult> {
        self.completed_stages.iter().find(|r| &r.stage == stage)
    }
    
    /// Generate execution summary
    pub fn execution_summary(&self) -> String {
        let mut summary = String::from("Pipeline Execution Summary\n");
        summary.push_str("==========================\n\n");
        
        for result in &self.completed_stages {
            let status = if result.success { "✅" } else { "❌" };
            summary.push_str(&format!(
                "{} {:?}: {:.2}s ({} items)\n",
                status,
                result.stage,
                result.duration.as_secs_f64(),
                result.stats.items_processed
            ));
            
            if let Some(error) = &result.error {
                summary.push_str(&format!("   Error: {}\n", error));
            }
        }
        
        summary.push_str(&format!("\nTotal time: {:.2}s\n", self.total_time().as_secs_f64()));
        summary.push_str(&format!("Stages completed: {}\n", self.completed_stages.len()));
        summary.push_str(&format!("Success rate: {:.1}%\n", 
            (self.completed_stages.iter().filter(|r| r.success).count() as f64 / self.completed_stages.len() as f64) * 100.0
        ));
        
        summary
    }
}

impl Default for StageTracker {
    fn default() -> Self {
        Self::new()
    }
}

impl std::fmt::Display for PipelineStage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PipelineStage::DataLoading => write!(f, "Data Loading"),
            PipelineStage::FeatureExtraction => write!(f, "Feature Extraction"),
            PipelineStage::MLScoring => write!(f, "ML Scoring"),
            PipelineStage::FDRControl => write!(f, "FDR Control"),
            PipelineStage::Alignment => write!(f, "Alignment"),
            PipelineStage::ResultsGeneration => write!(f, "Results Generation"),
        }
    }
}