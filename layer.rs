use osxf_core::prelude::*;

pub trait Layer: Send + Sync {
    fn id(&self) -> u8;
    fn name(&self) -> &'static str;
    fn init(&self) -> Result<()> {
        Ok(())
    }
    fn run(&self) -> Result<()> {
        Ok(())
    }
}
