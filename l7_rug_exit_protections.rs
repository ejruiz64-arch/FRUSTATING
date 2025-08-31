use crate::layer::Layer;
use osxf_core::prelude::*;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

/// Rug/Exit protections — stub (Airbag #1)
///
/// Logs guard thresholds and "armed" state to `var/log/guards.log`.
/// Env toggles only for now (no config changes required):
///   OSXF_GUARD_ENABLED=true         # master enable (default true)
///   OSXF_LP_PULL_BPS_TRIP=1000      # exit if LP down ≥ 10%
///   OSXF_TAX_SPIKE_BPS_TRIP=800     # exit if taxes spike ≥ 8%
///   OSXF_TRADING_HALT_EXIT=true     # exit if token trading is halted
pub struct L7RugExitProtections;

impl Layer for L7RugExitProtections {
    fn id(&self) -> u8 {
        7
    }

    fn name(&self) -> &'static str {
        "L7 — Rug/Exit protections"
    }

    fn init(&self) -> Result<()> {
        fs::create_dir_all("var/log")?;
        Ok(())
    }

    fn run(&self) -> Result<()> {
        let ts = now_epoch();
        let log_path = Path::new("var").join("log").join("guards.log");

        let enabled = env_bool("OSXF_GUARD_ENABLED", true);
        let lp_pull_bps = env_u32("OSXF_LP_PULL_BPS_TRIP", 1000);
        let tax_spike_bps = env_u32("OSXF_TAX_SPIKE_BPS_TRIP", 800);
        let trading_halt_exit = env_bool("OSXF_TRADING_HALT_EXIT", true);

        let details = format!(
            "{{\"layer\":7,\
              \"stage\":\"run\",\
              \"enabled\":{},\
              \"lp_pull_bps_trip\":{},\
              \"tax_spike_bps_trip\":{},\
              \"trading_halt_exit\":{}}}",
            enabled, lp_pull_bps, tax_spike_bps, trading_halt_exit
        );

        let mut f = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&log_path)?;
        writeln!(f, "{ts},guards_armed,{details}")?;
        println!("[L7] guards_armed → {}", log_path.to_string_lossy());
        Ok(())
    }
}

fn now_epoch() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

fn env_bool(key: &str, default: bool) -> bool {
    match std::env::var(key) {
        Ok(v) => {
            let s = v.trim().to_ascii_lowercase();
            matches!(s.as_str(), "1" | "true" | "yes" | "y" | "on")
        }
        Err(_) => default,
    }
}

fn env_u32(key: &str, default: u32) -> u32 {
    std::env::var(key)
        .ok()
        .and_then(|v| v.parse::<u32>().ok())
        .unwrap_or(default)
}
