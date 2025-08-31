use crate::layer::Layer;
use osxf_core::prelude::*;
use std::fs::OpenOptions;
use std::io::Write;
use std::time::{SystemTime, UNIX_EPOCH};

/// L19 — Signal marketplace (stub)
pub struct L19SignalMarketplace;

impl Layer for L19SignalMarketplace {
    fn id(&self) -> u8 { 19 }
    fn name(&self) -> &'static str { "L19 — Signal marketplace" }

    fn init(&self) -> Result<()> {
        std::fs::create_dir_all("var/log")?;
        Ok(())
    }

    fn run(&self) -> Result<()> {
        let ts = now_epoch();
        let offers = env_u32("OSXF_SIGNALS_OFFERS", 0);
        let line = format!(r#"{},market_ready,{{"offers":{}}}"#, ts, offers);

        let mut f = OpenOptions::new().create(true).append(true).open("var/log/market.log")?;
        writeln!(f, "{}", line)?;
        Ok(())
    }
}

fn now_epoch() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs()
}
fn env_u32(key: &str, default: u32) -> u32 {
    std::env::var(key).ok().and_then(|s| s.parse().ok()).unwrap_or(default)
}
