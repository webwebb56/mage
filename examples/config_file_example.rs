//! Configuration file example for Mage
//!
//! This example shows how to load pipeline configuration from a TOML file
//! and demonstrates creating/saving configuration files.

use mage_core::{Pipeline, PipelineConfig};
use std::path::PathBuf;
use anyhow::Result;

#[tokio::main]
async fn main() -> Result<()> {
    env_logger::init();
    
    // Example 1: Create a configuration and save it to file
    create_example_config().await?;
    
    // Example 2: Load configuration from file and run pipeline
    run_from_config_file().await?;
    
    Ok(())
}

async fn create_example_config() -> Result<()> {
    println!("📝 Creating example configuration file...");
    
    let mut config = PipelineConfig::default();
    
    // Configure for a typical timsTOF experiment
    config.input.mzml_files = vec![
        PathBuf::from("data/sample_001.mzML"),
        PathBuf::from("data/sample_002.mzML"),
        PathBuf::from("data/sample_003.mzML"),
    ];
    config.input.library = PathBuf::from("library/human_tryptic.speclib");
    config.input.output_dir = PathBuf::from("results/experiment_001");
    
    // High-confidence settings
    config.fdr.peptide_threshold = 0.01;
    config.fdr.protein_threshold = Some(0.01);
    
    // Tight tolerances for modern instruments
    config.alignment.mass_tolerance = 8.0; // ppm
    config.alignment.rt_tolerance = 25.0; // seconds
    config.alignment.mobility_tolerance = Some(2.0); // ms
    
    // Performance settings
    config.processing.threads = 12;
    config.processing.max_memory_mb = 6144; // 6GB
    config.processing.enable_checkpoints = true;
    
    // Save to file
    let config_path = PathBuf::from("examples/experiment_config.toml");
    config.to_file(&config_path)?;
    
    println!("✅ Configuration saved to: {}", config_path.display());
    
    Ok(())
}

async fn run_from_config_file() -> Result<()> {
    println!("\n🔧 Loading configuration from file...");
    
    let config_path = PathBuf::from("examples/experiment_config.toml");
    
    // Check if config file exists, create it if not
    if !config_path.exists() {
        println!("Config file not found, creating example...");
        create_example_config().await?;
    }
    
    // Load configuration from file
    let config = PipelineConfig::from_file(&config_path)?;
    
    println!("✅ Configuration loaded successfully");
    println!("Input files: {}", config.get_all_input_files().len());
    println!("Library: {}", config.input.library.display());
    println!("Output: {}", config.input.output_dir.display());
    println!("Peptide FDR: {}", config.fdr.peptide_threshold);
    
    // Note: In a real scenario, you would uncomment the following lines
    // to actually run the pipeline. For this example, we'll just show
    // how to create and validate the pipeline.
    
    /*
    println!("\n🧙‍♂️ Starting pipeline from configuration file...");
    let mut pipeline = Pipeline::new(config).await?;
    let results = pipeline.execute().await?;
    println!("\n{}", results.summary());
    */
    
    println!("Pipeline setup complete (not executed in example)");
    
    Ok(())
}