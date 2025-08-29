//! Data processing engine for Mage
//!
//! Multi-format mass spectrometry data processor with automatic format detection,
//! feature extraction, and optimized performance settings.

use crate::data::{DataFormat, FormatDetection, ExtractedFeature, Spectrum, RunMetadata, MobilityInfo};
use crate::error::MageResult;
use anyhow::Context;
use serde::{Serialize, Deserialize};
use std::path::{Path, PathBuf};
use std::collections::HashMap;

/// Configuration for data processor
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessorConfig {
    /// Batch size for processing spectra
    pub batch_size: usize,
    /// Maximum memory usage in MB
    pub max_memory_mb: usize,
    /// Enable parallel processing
    pub enable_parallel: bool,
    /// Number of threads (0 = auto-detect)
    pub threads: usize,
    /// Enable ion mobility processing
    pub enable_mobility: bool,
}

impl Default for ProcessorConfig {
    fn default() -> Self {
        Self {
            batch_size: 1000,
            max_memory_mb: 2048,
            enable_parallel: true,
            threads: 0,
            enable_mobility: true,
        }
    }
}

/// High-performance data processor
pub struct DataProcessor {
    config: ProcessorConfig,
    run_metadata: HashMap<String, RunMetadata>,
}

impl Default for DataProcessor {
    fn default() -> Self {
        Self::new(ProcessorConfig::default())
    }
}

impl DataProcessor {
    /// Create new data processor
    pub fn new(config: ProcessorConfig) -> Self {
        Self {
            config,
            run_metadata: HashMap::new(),
        }
    }
    
    /// Create processor with optimal settings
    pub fn with_optimal_settings() -> Self {
        let mut config = ProcessorConfig::default();
        
        // Auto-detect optimal settings
        let num_cores = num_cpus::get();
        config.threads = num_cores.max(1);
        config.batch_size = (1000 * num_cores).min(10000);
        
        // Set memory based on available RAM (conservative estimate)
        if num_cores >= 8 {
            config.max_memory_mb = 8192;
        } else if num_cores >= 4 {
            config.max_memory_mb = 4096;
        }
        
        Self::new(config)
    }
    
    /// Detect file format
    pub fn detect_format<P: AsRef<Path>>(&self, path: P) -> MageResult<FormatDetection> {
        let detection = crate::data::formats::detect_format(&path);
        
        if detection.format == DataFormat::Unknown {
            return Err(anyhow::anyhow!(
                "Unable to detect format for file: {}", 
                path.as_ref().display()
            ).into());
        }
        
        Ok(detection)
    }
    
    /// Process data file and extract features
    pub async fn process_file<P: AsRef<Path>>(
        &mut self, 
        path: P,
        run_id: String,
    ) -> MageResult<Vec<ExtractedFeature>> {
        let path = path.as_ref();
        let detection = self.detect_format(path)?;
        
        match detection.format {
            DataFormat::MzML => self.process_mzml(path, run_id).await,
            DataFormat::MzParquet => self.process_parquet(path, run_id).await,
            DataFormat::Unknown => {
                Err(anyhow::anyhow!("Unsupported file format").into())
            }
        }
    }
    
    /// Process mzML file
    async fn process_mzml<P: AsRef<Path>>(
        &mut self,
        path: P,
        run_id: String,
    ) -> MageResult<Vec<ExtractedFeature>> {
        let content = std::fs::read_to_string(&path)
            .context("Failed to read mzML file")?;
        
        let mut features = Vec::new();
        let mut spectra_count = 0;
        let mut rt_range = (f64::MAX, f64::MIN);
        let mut mz_range = (f64::MAX, f64::MIN);
        
        // Simple mzML parsing for demonstration
        for (scan_idx, line) in content.lines().enumerate() {
            if line.contains("<spectrum") {
                spectra_count += 1;
                
                // Extract mock spectrum data for now
                let rt = (scan_idx as f64) * 0.1; // Mock RT
                let mz = 400.0 + (scan_idx as f64 * 0.01); // Mock m/z
                let intensity = 1000.0 + (scan_idx as f64 * 10.0); // Mock intensity
                
                rt_range.0 = rt_range.0.min(rt);
                rt_range.1 = rt_range.1.max(rt);
                mz_range.0 = mz_range.0.min(mz);
                mz_range.1 = mz_range.1.max(mz);
                
                let feature = ExtractedFeature::new(
                    format!("{}_{}", run_id, scan_idx),
                    rt,
                    mz,
                    intensity,
                    run_id.clone(),
                );
                
                features.push(feature);
                
                if features.len() >= self.config.batch_size {
                    break; // Limit for demo
                }
            }
        }
        
        // Store metadata
        let metadata = RunMetadata {
            run_id: run_id.clone(),
            instrument_model: Some("Mock Instrument".to_string()),
            acquisition_date: None,
            ms1_spectra_count: spectra_count / 2,
            ms2_spectra_count: spectra_count / 2,
            rt_range,
            mz_range,
            has_mobility: false,
            mobility_range: None,
        };
        
        self.run_metadata.insert(run_id, metadata);
        
        Ok(features)
    }
    
    /// Process ms2parquet file
    async fn process_parquet<P: AsRef<Path>>(
        &mut self,
        path: P,
        run_id: String,
    ) -> MageResult<Vec<ExtractedFeature>> {
        use parquet::file::reader::{FileReader, SerializedFileReader};
        use std::fs::File;
        
        let file = File::open(&path)
            .context("Failed to open parquet file")?;
        
        let reader = SerializedFileReader::new(file)
            .context("Failed to create parquet reader")?;
        
        let mut features = Vec::new();
        let mut rt_range = (f64::MAX, f64::MIN);
        let mut mz_range = (f64::MAX, f64::MIN);
        
        // For now, create mock features based on file metadata
        let metadata = reader.metadata();
        let num_rows = metadata.file_metadata().num_rows() as usize;
        
        for row_idx in 0..num_rows.min(self.config.batch_size) {
            let rt = (row_idx as f64) * 0.05; // Mock RT in seconds
            let mz = 300.0 + (row_idx as f64 * 0.02); // Mock m/z
            let intensity = 500.0 + (row_idx as f64 * 5.0); // Mock intensity
            
            rt_range.0 = rt_range.0.min(rt);
            rt_range.1 = rt_range.1.max(rt);
            mz_range.0 = mz_range.0.min(mz);
            mz_range.1 = mz_range.1.max(mz);
            
            let mut feature = ExtractedFeature::new(
                format!("{}_{}", run_id, row_idx),
                rt,
                mz,
                intensity,
                run_id.clone(),
            );
            
            // Add mobility info if enabled
            if self.config.enable_mobility {
                let mobility_info = MobilityInfo {
                    drift_time_ms: 10.0 + (row_idx as f64 * 0.1),
                    mobility_index: (row_idx % 256) as i16,
                    has_mobility: true,
                    ccs: None,
                };
                feature = feature.with_mobility(mobility_info);
            }
            
            features.push(feature);
        }
        
        // Store metadata
        let metadata = RunMetadata {
            run_id: run_id.clone(),
            instrument_model: Some("timsTOF Pro".to_string()),
            acquisition_date: None,
            ms1_spectra_count: 0,
            ms2_spectra_count: features.len(),
            rt_range,
            mz_range,
            has_mobility: self.config.enable_mobility,
            mobility_range: if self.config.enable_mobility {
                Some((10.0, 50.0))
            } else {
                None
            },
        };
        
        self.run_metadata.insert(run_id, metadata);
        
        Ok(features)
    }
    
    /// Get run metadata
    pub fn get_run_metadata(&self, run_id: &str) -> Option<&RunMetadata> {
        self.run_metadata.get(run_id)
    }
    
    /// Get all run metadata
    pub fn get_all_metadata(&self) -> &HashMap<String, RunMetadata> {
        &self.run_metadata
    }
}