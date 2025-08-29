# Mage Architecture 🏗️

This document provides an overview of Mage's architecture and design principles.

## High-Level Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                     Mage CLI (mage-cli)                    │
├─────────────────────────────────────────────────────────────┤
│                   Mage Core (mage-core)                    │
│  ┌─────────────┐ ┌─────────────┐ ┌─────────────┐ ┌────────┐ │
│  │    Data     │ │     ML      │ │     FDR     │ │Pipeline│ │
│  │ Processing  │ │   Scoring   │ │  Control    │ │Manager │ │
│  └─────────────┘ └─────────────┘ └─────────────┘ └────────┘ │
│  ┌─────────────────────────────────────────────────────────┐ │
│  │              Infrastructure Layer                      │ │
│  │   Error Handling │ Logging │ Memory Mgmt │ Threading   │ │
│  └─────────────────────────────────────────────────────────┘ │
└─────────────────────────────────────────────────────────────┘
```

## Core Components

### 1. Data Processing (`mage-core::data`)

**Purpose**: Multi-format mass spectrometry data ingestion and processing

**Key Components**:
- `DataProcessor`: Main processing engine with format detection
- `FormatDetection`: Automatic file format identification
- `ExtractedFeature`: Core data structure for MS features
- `MobilityInfo`: Ion mobility data handling for timsTOF

**Supported Formats**:
- **mzML**: Standard XML format with lightweight parsing
- **ms2parquet**: High-performance columnar format for timsTOF data

**Design Principles**:
- Format-agnostic processing pipeline
- Memory-efficient streaming for large files
- Automatic format detection with confidence scoring
- Zero-copy parsing where possible

### 2. Machine Learning (`mage-core::ml`)

**Purpose**: High-performance feature scoring with ensemble models

**Architecture**:
```
Feature Extraction → Model Ensemble → Score Fusion → Confidence Estimation
       ↓                    ↓              ↓               ↓
 Extract Features    [Neural Net]    Weighted Sum     Quality Score
 (Spectral, RT,     [XGBoost]       (70% NN,         (0.0 - 1.0)
  Mobility, etc.)   [LightGBM]       30% XGB)
```

**Key Components**:
- `MLScorer`: Main scoring engine with ensemble support
- `FeatureExtractor`: Converts raw features to ML feature vectors
- `ModelEnsemble`: Manages multiple ML models with weighted voting
- `ScoringResult`: Rich results with confidence and model breakdown

**Features**:
- Ensemble scoring with configurable weights
- Graceful degradation with fallback heuristic scoring
- Batch processing for optimal throughput
- Model-agnostic interface for pluggable ML backends

### 3. FDR Control (`mage-core::fdr`)

**Purpose**: Statistical false discovery rate control with target-decoy competition

**Architecture**:
```
Scored Features → FDR Accumulator → Competition Analysis → Threshold Calculation
       ↓               ↓                    ↓                    ↓
  Batch Input    Memory Management   Target/Decoy Split    Final Results
  (Streaming)    (Spill to disk)     (Multiple methods)    (Passing Features)
```

**Key Components**:
- `FDRController`: Main FDR calculation engine
- `FDRAccumulator`: Memory-efficient feature accumulation
- `CompetitionMethod`: Multiple FDR calculation strategies
- `FDRStats`: Comprehensive statistics and validation

**Methods Supported**:
- Standard target-decoy competition
- Picked protein FDR
- Separate FDR by charge state
- Combined competition strategies

### 4. Pipeline Management (`mage-core::pipeline`)

**Purpose**: High-level workflow orchestration and execution management

**Execution Flow**:
```
Configuration → Validation → Stage Execution → Results Aggregation
     ↓              ↓              ↓                ↓
 Load Config   Check Files   [Data Processing]   Generate Reports
 (TOML/API)    Validate      [ML Scoring]        Export Results
               Parameters    [FDR Control]       Statistics
```

**Key Components**:
- `Pipeline`: Main orchestration class
- `PipelineConfig`: Comprehensive configuration management
- `PipelineExecutor`: Stage execution with monitoring
- `ExecutionStats`: Performance and timing metrics

## Design Principles

### 1. **Performance First**
- **Zero-copy parsing**: Minimize memory allocations
- **SIMD optimization**: Vectorized operations for spectral matching
- **Work-stealing parallelism**: Efficient multi-threading with Rayon
- **Memory management**: Automatic spilling and batch processing

### 2. **Fault Tolerance**
- **Checkpoint/recovery**: Save state for long-running analyses
- **Graceful degradation**: Continue processing with reduced functionality
- **Comprehensive error handling**: Rich error context and recovery
- **Memory limits**: Prevent OOM with automatic memory management

### 3. **Extensibility**
- **Plugin architecture**: Easy addition of new ML models
- **Format abstraction**: Simple addition of new data formats
- **Modular design**: Components can be used independently
- **Configuration-driven**: Behavior controlled via configuration

### 4. **Production Ready**
- **Logging and monitoring**: Comprehensive observability
- **Memory safety**: Rust's ownership system prevents common bugs
- **Performance monitoring**: Built-in benchmarking and profiling
- **Robust testing**: Unit, integration, and performance tests

## Memory Management Strategy

### Streaming Processing
```
Input Data → Batch Processing → Memory Monitoring → Spill Management
    ↓              ↓                    ↓              ↓
Large Files   Fixed-size chunks   Track usage    Write to disk
(GB scale)    (1k-10k features)   (MB tracking)  (When needed)
```

**Key Features**:
- **Batch processing**: Fixed memory footprint regardless of dataset size
- **Memory monitoring**: Real-time memory usage tracking
- **Automatic spilling**: Transparent disk storage for large datasets
- **Configurable limits**: User-controlled memory thresholds

### FDR Accumulator Memory Management
- **Circular buffer**: Efficient feature storage and retrieval
- **Score-based eviction**: Keep high-scoring features in memory
- **Compression**: Compact storage for feature data
- **Lazy loading**: Load features from disk only when needed

## Threading Model

### Parallel Processing Architecture
```
Main Thread → Work Distribution → Worker Threads → Result Aggregation
     ↓              ↓                   ↓              ↓
 Coordination   Task Scheduling    Parallel Work   Merge Results
 (Pipeline)     (Rayon pool)      (CPU cores)     (Thread-safe)
```

**Features**:
- **Work-stealing**: Dynamic load balancing across threads
- **NUMA awareness**: Thread affinity for large systems
- **Configurable parallelism**: User-controlled thread counts
- **Lock-free data structures**: Minimize contention

## Error Handling Strategy

### Comprehensive Error Context
```rust
pub enum MageError {
    DataProcessing { source: DataError, context: String },
    MLScoring { source: MLError, confidence: f64 },
    FDRControl { source: FDRError, stats: FDRStats },
    Pipeline { stage: PipelineStage, cause: Box<MageError> },
    IO { path: PathBuf, source: std::io::Error },
}
```

**Principles**:
- **Rich context**: Detailed error information for debugging
- **Recovery paths**: Continue processing when possible
- **User-friendly messages**: Clear explanations for common issues
- **Structured errors**: Machine-readable error classification

## Configuration System

### Hierarchical Configuration
```
Default Values → Config File → CLI Arguments → Environment Variables
      ↓              ↓             ↓                 ↓
  Sensible      User Saved    Command Line      Runtime
  Defaults      Settings      Override          Override
```

**Features**:
- **TOML format**: Human-readable configuration files
- **Validation**: Comprehensive parameter checking
- **Documentation**: Self-documenting configuration options
- **Version compatibility**: Forward/backward compatibility

## Performance Characteristics

### Benchmarked Performance
- **Throughput**: 10,000-50,000 features/second (typical)
- **Memory usage**: 2-8 GB for large datasets (configurable)
- **Scalability**: Linear scaling with CPU cores
- **I/O efficiency**: >80% of theoretical disk bandwidth

### Optimization Strategies
- **Profile-guided optimization**: Real-world performance data
- **CPU cache optimization**: Data structure layout
- **Branch prediction**: Minimize conditional branches
- **SIMD utilization**: Vectorized mathematical operations

## Future Architecture Considerations

### Planned Enhancements
1. **GPU acceleration**: CUDA/OpenCL for ML scoring
2. **Distributed processing**: Multi-node cluster support
3. **Real-time processing**: Streaming data ingestion
4. **Advanced mobility**: 4D data structure support

### Extension Points
1. **Custom ML models**: Plugin interface for user models
2. **Additional formats**: New data format support
3. **Statistical methods**: Alternative FDR calculation methods
4. **Export formats**: Additional result output formats

This architecture provides a solid foundation for high-performance proteomics analysis while maintaining flexibility for future enhancements and user customization.