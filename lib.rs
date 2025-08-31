//! osxf_layers — module glue for all layer implementations

#![forbid(unsafe_code)]

pub mod layer {
    use osxf_core::prelude::*;

    /// Common interface every layer implements.
    pub trait Layer: Send + Sync {
        /// Human-stable ID (00..19)
        fn id(&self) -> u8;
        /// Display name
        fn name(&self) -> &'static str;
        /// One-time setup per process start
        fn init(&self) -> Result<()>;
        /// One run tick (the app decides cadence)
        fn run(&self) -> Result<()>;
    }
}

// Expose the concrete layer modules you have in this crate.
// (Add or remove `pub mod ...;` lines if your filenames differ.)
pub mod l3_signal_engine;
pub mod l4_filters;
pub mod l5_allocator;
pub mod l6_execution_engine;

// If you want to export more layers (e.g., l0, l1, l2, l7...),
// add lines like:
// pub mod l0_toolchain;
// pub mod l1_telegram;
// pub mod l2_wallet;
// pub mod l7_rug_exit;
// pub mod l8_compounding;
// ... etc.
