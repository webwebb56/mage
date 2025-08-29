//! False Discovery Rate (FDR) control for Mage
//!
//! Statistical methods for controlling FDR in proteomics searches using
//! target-decoy competition with efficient streaming algorithms.

pub mod control;
pub mod statistics;
pub mod accumulator;

pub use control::{FDRController, FDRConfig, FDRResult};
pub use statistics::{FDRStats, DiscriminativeStats};
pub use accumulator::{FDRAccumulator, AccumulatorStats};