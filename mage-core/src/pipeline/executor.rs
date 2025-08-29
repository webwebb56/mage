//! Pipeline execution engine
//!
//! Orchestrates the complete DIA proteomics analysis pipeline with
//! data processing, ML scoring, FDR control, and result generation.

use crate::data::DataProcessor;
use crate::ml::MLScorer;
use crate::fdr::FDRController;
use crate::pipeline::{PipelineConfig, PipelineResults, PipelineStage, StageResult};
use crate::error::MageResult;
use serde::{Serialize, Deserialize};
use std::time::{Instant, Duration};

/// Pipeline execution statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutionStats {
    /// Total execution time
    pub total_time: Duration,
    /// Stage execution times
    pub stage_times: Vec<Duration>,
    /// Memory peak usage (MB)
    pub peak_memory_mb: f64,
    /// Features processed
    pub features_processed: u64,
    /// Batch count
    pub batches_processed: u64,
}

/// Pipeline executor
pub struct PipelineExecutor {
    config: PipelineConfig,
    data_processor: DataProcessor,
    ml_scorer: Option<MLScorer>,
    fdr_controller: FDRController,
    stats: ExecutionStats,
}

impl PipelineExecutor {
    /// Create new pipeline executor
    pub async fn new(config: &PipelineConfig) -> MageResult<Self> {
        // Validate configuration
        config.validate()?;
        
        // Initialize components
        let processor_config = crate::data::ProcessorConfig {
            batch_size: config.processing.batch_size,
            max_memory_mb: config.processing.max_memory_mb,
            enable_parallel: config.processing.enable_parallel,
            threads: config.processing.threads,
            enable_mobility: true,
        };
        
        let data_processor = DataProcessor::new(processor_config);
        
        // Initialize ML scorer
        let scoring_config = crate::ml::ScoringConfig::default();
        let mut ml_scorer = MLScorer::new(scoring_config);
        
        // Try to initialize ML models
        if let Err(e) = ml_scorer.initialize().await {
            log::warn!("Failed to initialize ML models: {}", e);
            // Continue without ML scoring (will use fallback)
        }
        
        let fdr_controller = FDRController::new(config.fdr.clone());
        
        let stats = ExecutionStats {
            total_time: Duration::new(0, 0),
            stage_times: Vec::new(),
            peak_memory_mb: 0.0,
            features_processed: 0,
            batches_processed: 0,
        };
        
        Ok(Self {
            config: config.clone(),
            data_processor,
            ml_scorer: Some(ml_scorer),
            fdr_controller,
            stats,
        })
    }
    
    /// Execute complete pipeline
    pub async fn execute(&mut self) -> MageResult<PipelineResults> {
        let start_time = Instant::now();
        
        log::info!("🧙‍♂️ Starting Mage DIA pipeline execution");
        log::info!("Input files: {}", self.config.get_all_input_files().len());
        log::info!("Output directory: {}", self.config.input.output_dir.display());
        
        // Stage 1: Data Processing
        let stage1_result = self.execute_stage_1().await?;
        log::info!("✅ Data processing completed: {} features", stage1_result.features_processed);
        
        // Stage 2: ML Scoring
        let stage2_result = self.execute_stage_2(stage1_result.features).await?;
        log::info!("✅ ML scoring completed: {} scored features", stage2_result.features_scored);
        
        // Stage 3: FDR Control
        let stage3_result = self.execute_stage_3(stage2_result.scored_features).await?;
        log::info!("✅ FDR control completed: {} features passing FDR", stage3_result.features_passing_fdr);
        
        // Stage 4: Results Generation
        let results = self.execute_stage_4(stage3_result).await?;
        log::info!("✅ Results generated");
        
        // Update final statistics
        self.stats.total_time = start_time.elapsed();
        
        log::info!("🎉 Pipeline completed successfully!");
        log::info!("Total time: {:.2}s", self.stats.total_time.as_secs_f64());
        log::info!("Features processed: {}", self.stats.features_processed);
        log::info!("Peak memory usage: {:.1}MB", self.stats.peak_memory_mb);
        
        Ok(results)
    }
    
    /// Execute Stage 1: Data Processing
    async fn execute_stage_1(&mut self) -> MageResult<Stage1Result> {
        let stage_start = Instant::now();
        log::info!("📊 Stage 1: Data processing");
        
        let mut all_features = Vec::new();
        let mut batch_count = 0;
        
        // Process mzML files
        for (i, file_path) in self.config.input.mzml_files.iter().enumerate() {
            let run_id = format!("mzml_{}", i);
            log::info!("Processing mzML: {} ({})", file_path.display(), run_id);
            
            let features = self.data_processor.process_file(file_path, run_id).await?;
            all_features.extend(features);
            batch_count += 1;
        }
        
        // Process parquet files
        for (i, file_path) in self.config.input.parquet_files.iter().enumerate() {
            let run_id = format!("parquet_{}", i);
            log::info!("Processing ms2parquet: {} ({})", file_path.display(), run_id);
            
            let features = self.data_processor.process_file(file_path, run_id).await?;
            all_features.extend(features);
            batch_count += 1;
        }
        
        let stage_time = stage_start.elapsed();
        self.stats.stage_times.push(stage_time);
        self.stats.features_processed = all_features.len() as u64;
        self.stats.batches_processed = batch_count;
        
        Ok(Stage1Result {
            features: all_features,
            features_processed: self.stats.features_processed,
            processing_time: stage_time,
        })
    }
    
    /// Execute Stage 2: ML Scoring
    async fn execute_stage_2(&mut self, features: Vec<crate::data::ExtractedFeature>) -> MageResult<Stage2Result> {
        let stage_start = Instant::now();
        log::info!("🤖 Stage 2: ML scoring");
        
        let scored_features = if let Some(scorer) = &mut self.ml_scorer {
            scorer.score_batch(features).await?
        } else {
            return Err(anyhow::anyhow!("ML scorer not initialized").into());
        };
        
        let stage_time = stage_start.elapsed();
        self.stats.stage_times.push(stage_time);
        
        Ok(Stage2Result {
            scored_features: scored_features.clone(),
            features_scored: scored_features.len() as u64,
            scoring_time: stage_time,
        })
    }
    
    /// Execute Stage 3: FDR Control
    async fn execute_stage_3(&mut self, scored_features: Vec<crate::data::ScoredFeature>) -> MageResult<Stage3Result> {
        let stage_start = Instant::now();
        log::info!("📈 Stage 3: FDR control");
        
        // Process features in batches
        for chunk in scored_features.chunks(self.config.processing.batch_size) {
            self.fdr_controller.process_batch(chunk.to_vec()).await?;
        }
        
        // Finalize FDR control
        let fdr_result = self.fdr_controller.finalize().await?;
        
        let stage_time = stage_start.elapsed();
        self.stats.stage_times.push(stage_time);
        
        Ok(Stage3Result {
            fdr_result,
            features_passing_fdr: 0, // Will be set by fdr_result
            fdr_time: stage_time,
        })
    }
    
    /// Execute Stage 4: Results Generation
    async fn execute_stage_4(&mut self, stage3_result: Stage3Result) -> MageResult<PipelineResults> {
        let stage_start = Instant::now();
        log::info!("📝 Stage 4: Results generation");
        
        // Create output directory
        std::fs::create_dir_all(&self.config.input.output_dir)?;
        
        let results = PipelineResults {
            total_features: stage3_result.fdr_result.total_features,
            features_passing_fdr: stage3_result.fdr_result.passing_features.len(),
            total_time: self.stats.total_time,
            fdr_stats: stage3_result.fdr_result.stats,
            execution_stats: self.stats.clone(),
        };
        
        let stage_time = stage_start.elapsed();
        self.stats.stage_times.push(stage_time);
        
        Ok(results)
    }
    
    /// Get execution statistics
    pub fn get_stats(&self) -> &ExecutionStats {
        &self.stats
    }
}

// Internal stage result types
struct Stage1Result {
    features: Vec<crate::data::ExtractedFeature>,
    features_processed: u64,
    processing_time: Duration,
}

struct Stage2Result {
    scored_features: Vec<crate::data::ScoredFeature>,
    features_scored: u64,
    scoring_time: Duration,
}

struct Stage3Result {
    fdr_result: crate::fdr::FDRResult,
    features_passing_fdr: u64,
    fdr_time: Duration,
}