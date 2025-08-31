use crate::layer::Layer;
use osxf_core::prelude::*;

/// Cross-wallet exposure guard
pub struct L16CrossWalletExposureGuard;

impl Layer for L16CrossWalletExposureGuard {
    fn id(&self) -> u8 {
        16
    }
    fn name(&self) -> &'static str {
        "L16 — Cross-wallet exposure guard"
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
