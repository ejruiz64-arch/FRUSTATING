use crate::layer::Layer;
use osxf_core::prelude::*;

/// Liquidity-symmetric sizer
pub struct L10LiquiditySymmetricSizer;

impl Layer for L10LiquiditySymmetricSizer {
    fn id(&self) -> u8 {
        10
    }
    fn name(&self) -> &'static str {
        "L10 — Liquidity-symmetric sizer"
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
