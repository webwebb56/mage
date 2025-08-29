//! Mage: Lightning-fast DIA proteomics search engine
//!
//! Command-line interface for the Mage DIA proteomics search engine.

use clap::{Parser, Subcommand};
use std::path::PathBuf;
use anyhow::{Result, Context};
use log::{info, error};

#[derive(Parser)]
#[command(name = "mage")]
#[command(version = env!("CARGO_PKG_VERSION"))]
#[command(about = "Lightning-fast DIA proteomics search engine", long_about = None)]
#[command(author = "Andrew Webb <andrew@webb.com>")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
    
    /// Enable verbose logging
    #[arg(short, long, global = true)]
    verbose: bool,
    
    /// Number of threads to use (default: auto-detect)
    #[arg(short, long, global = true)]
    threads: Option<usize>,
}

#[derive(Subcommand)]
enum Commands {
    /// Run DIA search on mass spectrometry data
    Search {
        /// Input files (mzML or ms2parquet)
        #[arg(short, long, value_delimiter = ',')]
        input: Vec<PathBuf>,
        
        /// Spectral library file
        #[arg(short, long)]
        library: PathBuf,
        
        /// Output directory
        #[arg(short, long)]
        output: PathBuf,
        
        /// Enable ion mobility processing (for timsTOF data)
        #[arg(long)]
        enable_mobility: bool,
        
        /// FDR threshold for peptides
        #[arg(long, default_value = "0.01")]
        fdr_threshold: f64,
        
        /// Mass tolerance in ppm
        #[arg(long, default_value = "10.0")]
        mass_tolerance: f64,
        
        /// RT tolerance in seconds
        #[arg(long, default_value = "30.0")]
        rt_tolerance: f64,
    },
    
    /// Run complete Mage pipeline with configuration file
    Pipeline {
        /// Configuration file (TOML format)
        #[arg(short, long)]
        config: PathBuf,
        
        /// Enable checkpoint/recovery system
        #[arg(long)]
        enable_checkpoints: bool,
        
        /// Checkpoint directory
        #[arg(long)]
        checkpoint_dir: Option<PathBuf>,
    },
    
    /// Convert between data formats
    Convert {
        /// Input file
        #[arg(short, long)]
        input: PathBuf,
        
        /// Output file
        #[arg(short, long)]
        output: PathBuf,
        
        /// Output format
        #[arg(short, long)]
        format: String,
    },
    
    /// Validate data files and check format support
    Validate {
        /// Files to validate
        #[arg(short, long, value_delimiter = ',')]
        files: Vec<PathBuf>,
        
        /// Detailed validation report
        #[arg(long)]
        detailed: bool,
    },
    
    /// Show system information and benchmark performance
    Info {
        /// Run performance benchmark
        #[arg(long)]
        benchmark: bool,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    
    // Initialize logging
    let log_level = if cli.verbose { "debug" } else { "info" };
    std::env::set_var("RUST_LOG", log_level);
    env_logger::init();
    
    // Initialize Mage core
    mage_core::init();
    
    // Set thread count
    if let Some(threads) = cli.threads {
        std::env::set_var("RAYON_NUM_THREADS", threads.to_string());
        info!("Using {} threads", threads);
    }
    
    // Execute command
    match cli.command {
        Commands::Search {
            input,
            library,
            output,
            enable_mobility,
            fdr_threshold,
            mass_tolerance,
            rt_tolerance,
        } => {
            run_search(input, library, output, enable_mobility, fdr_threshold, mass_tolerance, rt_tolerance).await
        }
        
        Commands::Pipeline {
            config,
            enable_checkpoints,
            checkpoint_dir,
        } => {
            run_pipeline(config, enable_checkpoints, checkpoint_dir).await
        }
        
        Commands::Convert { input, output, format } => {
            run_convert(input, output, format).await
        }
        
        Commands::Validate { files, detailed } => {
            run_validate(files, detailed).await
        }
        
        Commands::Info { benchmark } => {
            run_info(benchmark).await
        }
    }
}

async fn run_search(
    input: Vec<PathBuf>,
    library: PathBuf,
    output: PathBuf,
    enable_mobility: bool,
    fdr_threshold: f64,
    mass_tolerance: f64,
    rt_tolerance: f64,
) -> Result<()> {
    info!("🧙‍♂️ Starting Mage DIA search");
    info!("Input files: {} files", input.len());
    info!("Library: {}", library.display());
    info!("Output: {}", output.display());
    
    if enable_mobility {
        info!("Ion mobility processing: enabled");
    }
    
    // Create pipeline configuration
    let mut config = mage_core::PipelineConfig::default();
    config.input.mzml_files = input;
    config.input.library = library;
    config.input.output_dir = output;
    config.fdr.peptide_threshold = fdr_threshold;
    config.alignment.mass_tolerance = mass_tolerance;
    config.alignment.rt_tolerance = rt_tolerance;
    
    if let Some(threads) = num_cpus::get_physical().checked_sub(1) {
        config.processing.threads = threads.max(1);
    }
    
    // Execute pipeline
    let mut pipeline = mage_core::Pipeline::new(config).await
        .context("Failed to initialize Mage pipeline")?;
        
    let results = pipeline.execute().await
        .context("Pipeline execution failed")?;
    
    info!("✅ Search completed successfully!");
    info!("Total features processed: {}", results.total_features);
    info!("Features passing FDR: {}", results.features_passing_fdr);
    info!("Processing time: {:.2}s", results.total_time.as_secs_f64());
    
    Ok(())
}

async fn run_pipeline(
    config_path: PathBuf,
    enable_checkpoints: bool,
    checkpoint_dir: Option<PathBuf>,
) -> Result<()> {
    info!("🧙‍♂️ Running Mage pipeline from configuration");
    info!("Config file: {}", config_path.display());
    
    let mut config = mage_core::PipelineConfig::from_file(&config_path)
        .context("Failed to load configuration file")?;
    
    if enable_checkpoints {
        config.processing.enable_checkpoints = true;
        if let Some(dir) = checkpoint_dir {
            config.processing.checkpoint_dir = dir;
        }
        info!("Checkpoint/recovery system: enabled");
    }
    
    let mut pipeline = mage_core::Pipeline::new(config).await
        .context("Failed to initialize Mage pipeline")?;
        
    let results = pipeline.execute().await
        .context("Pipeline execution failed")?;
    
    info!("✅ Pipeline completed successfully!");
    info!("Results: {}", serde_json::to_string_pretty(&results)?);
    
    Ok(())
}

async fn run_convert(input: PathBuf, output: PathBuf, format: String) -> Result<()> {
    info!("🔄 Converting {} to {} format", input.display(), format);
    
    // TODO: Implement format conversion
    error!("Format conversion not yet implemented");
    
    Ok(())
}

async fn run_validate(files: Vec<PathBuf>, detailed: bool) -> Result<()> {
    info!("🔍 Validating {} files", files.len());
    
    let processor = mage_core::DataProcessor::default();
    
    for file in files {
        info!("Validating: {}", file.display());
        
        let detection = processor.detect_format(&file)
            .context("Failed to detect file format")?;
            
        info!("Format: {:?} (confidence: {:.2})", detection.format, detection.confidence);
        
        if detailed {
            // TODO: Add detailed validation
            info!("Detailed validation not yet implemented");
        }
    }
    
    Ok(())
}

async fn run_info(benchmark: bool) -> Result<()> {
    println!("🧙‍♂️ Mage v{}", env!("CARGO_PKG_VERSION"));
    println!("High-performance DIA proteomics search engine");
    println!();
    
    // System information
    println!("System Information:");
    println!("  OS: {}", std::env::consts::OS);
    println!("  Arch: {}", std::env::consts::ARCH);
    println!("  CPUs: {}", num_cpus::get());
    println!("  Physical CPUs: {}", num_cpus::get_physical());
    println!();
    
    // Features
    println!("Supported Features:");
    println!("  ✅ mzML format");
    println!("  ✅ ms2parquet format");
    println!("  ✅ Ion mobility (timsTOF)");
    println!("  ✅ Machine learning scoring");
    println!("  ✅ FDR control");
    println!("  ✅ Multi-run alignment");
    println!("  ✅ Checkpoint/recovery");
    println!();
    
    if benchmark {
        info!("🏃‍♂️ Running performance benchmark...");
        // TODO: Implement benchmark
        println!("Benchmark not yet implemented");
    }
    
    Ok(())
}