//! Pipeline configuration structures
//!
//! Comprehensive configuration for Mage DIA proteomics pipelines including
//! input/output settings, processing parameters, and analysis options.

use serde::{Serialize, Deserialize};
use std::path::PathBuf;

/// Complete pipeline configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PipelineConfig {
    /// Input configuration
    pub input: InputConfig,
    /// Processing configuration
    pub processing: ProcessingConfig,
    /// FDR configuration
    pub fdr: crate::fdr::FDRConfig,
    /// Alignment configuration
    pub alignment: AlignmentConfig,
    /// Output configuration
    pub output: OutputConfig,
}

/// Input data configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InputConfig {
    /// mzML input files
    pub mzml_files: Vec<PathBuf>,
    /// ms2parquet input files
    pub parquet_files: Vec<PathBuf>,
    /// Spectral library file
    pub library: PathBuf,
    /// Output directory
    pub output_dir: PathBuf,
}

/// Processing configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessingConfig {
    /// Number of threads
    pub threads: usize,
    /// Maximum memory usage (MB)
    pub max_memory_mb: usize,
    /// Batch size for processing
    pub batch_size: usize,
    /// Enable checkpointing
    pub enable_checkpoints: bool,
    /// Checkpoint directory
    pub checkpoint_dir: PathBuf,
    /// Enable parallel processing
    pub enable_parallel: bool,
}

/// Alignment configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlignmentConfig {
    /// Mass tolerance (ppm)
    pub mass_tolerance: f64,
    /// Retention time tolerance (seconds)
    pub rt_tolerance: f64,
    /// Ion mobility tolerance (ms)
    pub mobility_tolerance: Option<f64>,
    /// Enable retention time alignment
    pub enable_rt_alignment: bool,
    /// Alignment reference run
    pub reference_run: Option<String>,
}

/// Output configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OutputConfig {
    /// Output format
    pub format: OutputFormat,
    /// Include decoy hits in output
    pub include_decoys: bool,
    /// Generate quality control plots
    pub generate_qc_plots: bool,
    /// Export detailed statistics
    pub export_statistics: bool,
}

/// Output format options
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum OutputFormat {
    /// TSV format
    TSV,
    /// Parquet format
    Parquet,
    /// JSON format
    JSON,
    /// mzTab format
    MzTab,
}

impl Default for PipelineConfig {
    fn default() -> Self {
        Self {
            input: InputConfig::default(),
            processing: ProcessingConfig::default(),
            fdr: crate::fdr::FDRConfig::default(),
            alignment: AlignmentConfig::default(),
            output: OutputConfig::default(),
        }
    }
}

impl Default for InputConfig {
    fn default() -> Self {
        Self {
            mzml_files: Vec::new(),
            parquet_files: Vec::new(),
            library: PathBuf::new(),
            output_dir: PathBuf::from("./output"),
        }
    }
}

impl Default for ProcessingConfig {
    fn default() -> Self {
        Self {
            threads: num_cpus::get(),
            max_memory_mb: 4096,
            batch_size: 1000,
            enable_checkpoints: false,
            checkpoint_dir: PathBuf::from("./checkpoints"),
            enable_parallel: true,
        }
    }
}

impl Default for AlignmentConfig {
    fn default() -> Self {
        Self {
            mass_tolerance: 10.0,
            rt_tolerance: 30.0,
            mobility_tolerance: Some(2.0),
            enable_rt_alignment: true,
            reference_run: None,
        }
    }
}

impl Default for OutputConfig {
    fn default() -> Self {
        Self {
            format: OutputFormat::TSV,
            include_decoys: false,
            generate_qc_plots: true,
            export_statistics: true,
        }
    }
}

impl PipelineConfig {
    /// Load configuration from TOML file
    pub fn from_file(path: &std::path::Path) -> crate::error::MageResult<Self> {
        let content = std::fs::read_to_string(path)?;
        let config: PipelineConfig = toml::from_str(&content)?;
        Ok(config)
    }
    
    /// Save configuration to TOML file
    pub fn to_file(&self, path: &std::path::Path) -> crate::error::MageResult<()> {
        let content = toml::to_string_pretty(self)?;
        std::fs::write(path, content)?;
        Ok(())
    }
    
    /// Get all input files
    pub fn get_all_input_files(&self) -> Vec<&PathBuf> {
        let mut files = Vec::new();
        files.extend(&self.input.mzml_files);
        files.extend(&self.input.parquet_files);
        files
    }
    
    /// Validate configuration
    pub fn validate(&self) -> crate::error::MageResult<()> {
        // Check if we have input files
        if self.input.mzml_files.is_empty() && self.input.parquet_files.is_empty() {
            return Err(anyhow::anyhow!("No input files specified").into());
        }
        
        // Check if library exists
        if !self.input.library.exists() {
            return Err(anyhow::anyhow!("Spectral library file not found: {}", self.input.library.display()).into());
        }
        
        // Check input files exist
        for file in self.get_all_input_files() {
            if !file.exists() {
                return Err(anyhow::anyhow!("Input file not found: {}", file.display()).into());
            }
        }
        
        // Validate parameters
        if self.fdr.peptide_threshold <= 0.0 || self.fdr.peptide_threshold > 1.0 {
            return Err(anyhow::anyhow!("Invalid peptide FDR threshold: {}", self.fdr.peptide_threshold).into());
        }
        
        if self.alignment.mass_tolerance <= 0.0 {
            return Err(anyhow::anyhow!("Invalid mass tolerance: {}", self.alignment.mass_tolerance).into());
        }
        
        if self.alignment.rt_tolerance <= 0.0 {
            return Err(anyhow::anyhow!("Invalid RT tolerance: {}", self.alignment.rt_tolerance).into());
        }
        
        Ok(())
    }
}