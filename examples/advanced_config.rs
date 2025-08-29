//! Advanced configuration example for Mage
//!
//! This example shows how to use advanced configuration options including
//! custom ML settings, checkpoint/recovery, and performance tuning.

use mage_core::{Pipeline, PipelineConfig};
use mage_core::fdr::CompetitionMethod;
use mage_core::pipeline::{OutputFormat, ProcessingConfig};
use std::path::PathBuf;
use anyhow::Result;

#[tokio::main]
async fn main() -> Result<()> {
    env_logger::init();
    
    let mut config = PipelineConfig::default();
    
    // Configure input files
    config.input.mzml_files = vec![
        PathBuf::from("data/timstof_run1.mzML"),
        PathBuf::from("data/timstof_run2.mzML"),
    ];
    config.input.parquet_files = vec![
        PathBuf::from("data/timstof_run3.parquet"),
    ];
    config.input.library = PathBuf::from("library/human_library.speclib");
    config.input.output_dir = PathBuf::from("output/advanced_search");
    
    // Advanced processing configuration
    config.processing = ProcessingConfig {
        threads: 16, // Use 16 threads
        max_memory_mb: 8192, // 8GB memory limit
        batch_size: 2000, // Larger batches for better throughput
        enable_checkpoints: true, // Enable fault tolerance
        checkpoint_dir: PathBuf::from("checkpoints"),
        enable_parallel: true,
    };
    
    // Advanced FDR configuration
    config.fdr.peptide_threshold = 0.005; // 0.5% peptide FDR
    config.fdr.protein_threshold = Some(0.01); // 1% protein FDR
    config.fdr.psm_threshold = Some(0.01); // 1% PSM FDR
    config.fdr.separate_charge_fdr = true; // Separate FDR by charge state
    config.fdr.competition_method = CompetitionMethod::PickedProtein;
    
    // Ion mobility configuration
    config.alignment.mass_tolerance = 5.0; // Tighter mass tolerance
    config.alignment.rt_tolerance = 20.0; // Tighter RT tolerance
    config.alignment.mobility_tolerance = Some(1.5); // Ion mobility tolerance
    config.alignment.enable_rt_alignment = true;
    
    // Output configuration
    config.output.format = OutputFormat::Parquet; // High-performance output
    config.output.include_decoys = false;
    config.output.generate_qc_plots = true;
    config.output.export_statistics = true;
    
    println!("🧙‍♂️ Starting advanced Mage DIA search with optimized settings...");
    
    // Validate configuration before starting
    config.validate()?;
    
    // Create and execute pipeline
    let mut pipeline = Pipeline::new(config).await?;
    let results = pipeline.execute().await?;
    
    // Print detailed results
    println!("\n{}", results.summary());
    
    // Print performance metrics
    println!("\n📊 Performance Metrics:");
    println!("Processing rate: {:.1} features/sec", results.processing_rate());
    println!("FDR efficiency: {:.1}%", results.fdr_efficiency() * 100.0);
    println!("Peak memory: {:.1} MB", results.execution_stats.peak_memory_mb);
    
    println!("✅ Advanced search completed successfully!");
    
    Ok(())
}