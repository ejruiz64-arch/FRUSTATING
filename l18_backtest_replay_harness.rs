use crate::layer::Layer;
use osxf_core::prelude::*;

/// Backtest replay harness
pub struct L18BacktestReplayHarness;

impl Layer for L18BacktestReplayHarness {
    fn id(&self) -> u8 {
        18
    }
    fn name(&self) -> &'static str {
        "L18 — Backtest replay harness"
    }
    fn init(&self) -> Result<()> {
        // TODO: wire real init for this layer
        Ok(())
    }
    fn run(&self) -> Result<()> {
        // TODO: wire real runtime for this layer
        Ok(())
    }
}
