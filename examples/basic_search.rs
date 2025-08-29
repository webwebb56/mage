//! Basic DIA search example using Mage
//!
//! This example demonstrates how to perform a simple DIA proteomics search
//! using the Mage search engine with default settings.

use mage_core::{Pipeline, PipelineConfig};
use std::path::PathBuf;
use anyhow::Result;

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize logging
    env_logger::init();
    
    // Create pipeline configuration
    let mut config = PipelineConfig::default();
    
    // Configure input files (replace with your actual files)
    config.input.mzml_files = vec![
        PathBuf::from("data/sample1.mzML"),
        PathBuf::from("data/sample2.mzML"),
    ];
    config.input.library = PathBuf::from("library/spectral_library.speclib");
    config.input.output_dir = PathBuf::from("output/basic_search");
    
    // Configure FDR thresholds
    config.fdr.peptide_threshold = 0.01; // 1% peptide FDR
    
    // Configure tolerances
    config.alignment.mass_tolerance = 10.0; // 10 ppm
    config.alignment.rt_tolerance = 30.0; // 30 seconds
    
    println!("🧙‍♂️ Starting Mage DIA search...");
    
    // Create and execute pipeline
    let mut pipeline = Pipeline::new(config).await?;
    let results = pipeline.execute().await?;
    
    // Print results
    println!("\n{}", results.summary());
    
    println!("✅ Search completed successfully!");
    
    Ok(())
}