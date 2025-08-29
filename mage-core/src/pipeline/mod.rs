//! Pipeline orchestration for Mage
//!
//! High-level pipeline management with configuration, execution tracking,
//! and result aggregation for complete DIA proteomics workflows.

pub mod config;
pub mod executor;
pub mod stages;
pub mod results;

pub use config::{PipelineConfig, InputConfig, ProcessingConfig};
pub use executor::{PipelineExecutor, ExecutionStats};
pub use stages::{PipelineStage, StageResult, StageStats};
pub use results::{PipelineResults, AnalysisResults};

/// Main pipeline struct
pub struct Pipeline {
    config: PipelineConfig,
    executor: PipelineExecutor,
}

impl Pipeline {
    /// Create new pipeline
    pub async fn new(config: PipelineConfig) -> crate::error::MageResult<Self> {
        let executor = PipelineExecutor::new(&config).await?;
        
        Ok(Self {
            config,
            executor,
        })
    }
    
    /// Execute complete pipeline
    pub async fn execute(&mut self) -> crate::error::MageResult<PipelineResults> {
        self.executor.execute().await
    }
    
    /// Get pipeline configuration
    pub fn config(&self) -> &PipelineConfig {
        &self.config
    }
}