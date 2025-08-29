# Mage Quick Start Guide 🧙‍♂️⚡

Welcome to Mage! This guide will help you get started with lightning-fast DIA proteomics analysis.

## Installation

### From Source
```bash
git clone https://github.com/webwebb56/mage.git
cd mage
cargo build --release
```

### Using Cargo
```bash
cargo install --git https://github.com/webwebb56/mage mage-cli
```

## Basic Usage

### Command Line Interface

**Simple search with mzML files:**
```bash
mage search \
  --input data/sample1.mzML,data/sample2.mzML \
  --library library/human.speclib \
  --output results/ \
  --fdr-threshold 0.01
```

**Search with ms2parquet (timsTOF) files:**
```bash
mage search \
  --input data/timstof_sample.parquet \
  --library library/human.speclib \
  --output results/ \
  --enable-mobility \
  --fdr-threshold 0.01
```

**Complete pipeline from configuration:**
```bash
mage pipeline --config experiment.toml
```

### Configuration File

Create `experiment.toml`:

```toml
[input]
mzml_files = ["data/sample1.mzML", "data/sample2.mzML"]
library = "library/human_tryptic.speclib"
output_dir = "results/experiment_001"

[fdr]
peptide_threshold = 0.01
protein_threshold = 0.01

[alignment]
mass_tolerance = 10.0  # ppm
rt_tolerance = 30.0    # seconds
mobility_tolerance = 2.0  # ms (for timsTOF)

[processing]
threads = 8
max_memory_mb = 4096
enable_checkpoints = true
```

### Library Usage

```rust
use mage_core::{Pipeline, PipelineConfig};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Load configuration
    let config = PipelineConfig::from_file("experiment.toml")?;
    
    // Create and run pipeline
    let mut pipeline = Pipeline::new(config).await?;
    let results = pipeline.execute().await?;
    
    println!("Processed {} features", results.total_features);
    println!("Features passing FDR: {}", results.features_passing_fdr);
    
    Ok(())
}
```

## Key Features

### 🚀 **High Performance**
- SIMD-optimized spectral matching
- Parallel processing with work-stealing
- Memory-efficient streaming for large datasets

### 🤖 **Machine Learning**
- Integrated XGBoost and neural network scoring
- Confidence-based ensemble models
- Graceful degradation with fallback scoring

### 📊 **Multi-format Support**
- Native mzML parsing
- High-performance ms2parquet support
- Automatic format detection

### 🧬 **Ion Mobility**
- Comprehensive timsTOF support
- Mobility-aware feature processing
- CCS calculation and calibration

### 📈 **Statistical Control**
- Rigorous FDR control with target-decoy competition
- Multiple competition methods (standard, picked protein)
- Separate FDR by charge state

### 🔧 **Production Ready**
- Checkpoint/recovery system for fault tolerance
- Memory management with automatic spilling
- Comprehensive logging and monitoring

## Performance Tips

### For Large Datasets
```toml
[processing]
threads = 16  # Use all available cores
max_memory_mb = 8192  # Allow more memory
batch_size = 2000  # Larger batches for better throughput
enable_checkpoints = true  # Enable fault tolerance
```

### For High-Accuracy Results
```toml
[alignment]
mass_tolerance = 5.0  # Tighter tolerance for high-res MS
rt_tolerance = 20.0   # Tighter RT window

[fdr]
peptide_threshold = 0.005  # Stricter FDR
separate_charge_fdr = true  # Better FDR control
```

### For timsTOF Data
```toml
[input]
parquet_files = ["data/timstof_sample.parquet"]

[alignment]
mobility_tolerance = 1.5  # Ion mobility tolerance

[processing]
enable_parallel = true  # Parallel mobility processing
```

## Getting Help

- **Documentation**: [https://docs.rs/mage-core](https://docs.rs/mage-core)
- **Examples**: See `examples/` directory
- **Issues**: [https://github.com/webwebb56/mage/issues](https://github.com/webwebb56/mage/issues)
- **CLI Help**: `mage --help`

## What's Next?

1. **Try the Examples**: Start with `examples/basic_search.rs`
2. **Read the Docs**: Check out the full documentation
3. **Join the Community**: Report issues and feature requests
4. **Benchmark**: Compare performance with your current workflow

Happy searching! 🧙‍♂️✨