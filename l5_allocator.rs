use crate::layer::Layer;
use osxf_core::prelude::*;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

/// L5 — Allocator
/// Consumes global equity/risk settings and produces an allocation plan.
/// Output CSV → `var/log/allocator.log`
///   ts,plan,<equity>,<max_positions>,<cap_bps>,<risk_bps>,[{"alloc_notional":...,"risk_notional":...}]
pub struct L5Allocator;

impl Layer for L5Allocator {
    fn id(&self) -> u8 { 5 }
    fn name(&self) -> &'static str { "L5 — Allocator" }

    fn init(&self) -> Result<()> {
        std::fs::create_dir_all("var/log")?;
        Ok(())
    }

    fn run(&self) -> Result<()> {
        let ts = now_epoch();

        let equity = env_f64("OSXF_EQUITY", 1_000.0);
        let mut max_positions = env_u32("OSXF_ALLOC_MAX_POSITIONS", 5);
        let cap_bps = env_u32("OSXF_ALLOC_CAP_BPS", 2_000);
        let risk_bps = env_u32("OSXF_RISK_BPS", 100);

        // clamps
        let equity = clamp_f64(equity, 0.0, 1_000_000_000.0);
        max_positions = clamp_u32(max_positions, 1, 1000);
        let cap_bps = clamp_u32(cap_bps, 1, 100_00);
        let risk_bps = clamp_u32(risk_bps, 1, 100_00);

        if equity <= 0.0 {
            write_line(ts, equity, 0, cap_bps, risk_bps, &[])?;
            return Ok(());
        }

        let base_per_pos = (equity / max_positions as f64).max(0.0);
        let cap_fraction = (cap_bps as f64) / 10_000.0;
        let cap_per_pos = equity * cap_fraction;
        let per_pos_alloc = base_per_pos.min(cap_per_pos);
        let per_pos_alloc = if per_pos_alloc > 0.0 { per_pos_alloc } else { equity * cap_fraction };
        let risk_per_pos = equity * (risk_bps as f64) / 10_000.0;

        let mut positions = Vec::with_capacity(max_positions as usize);
        for _ in 0..max_positions {
            positions.push((round2(per_pos_alloc), round2(risk_per_pos)));
        }

        write_line(ts, equity, max_positions, cap_bps, risk_bps, &positions)?;
        Ok(())
    }
}

/* -------------------- helpers -------------------- */

fn now_epoch() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs()
}

fn env_f64(key: &str, default: f64) -> f64 {
    std::env::var(key)
        .ok()
        .and_then(|s| s.trim().parse::<f64>().ok())
        .filter(|v: &f64| v.is_finite() && *v >= 0.0) // explicit type
        .unwrap_or(default)
}

fn env_u32(key: &str, default: u32) -> u32 {
    std::env::var(key).ok().and_then(|s| s.trim().parse::<u32>().ok()).unwrap_or(default)
}

fn clamp_f64(v: f64, lo: f64, hi: f64) -> f64 {
    if !v.is_finite() { return lo; }
    v.max(lo).min(hi)
}

fn clamp_u32(v: u32, lo: u32, hi: u32) -> u32 {
    v.max(lo).min(hi)
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

fn write_line(
    ts: u64,
    equity: f64,
    max_positions: u32,
    cap_bps: u32,
    risk_bps: u32,
    positions: &[(f64, f64)],
) -> Result<()> {
    let path = Path::new("var").join("log").join("allocator.log");
    let mut f = OpenOptions::new().create(true).append(true).open(path)?;
    let json = to_positions_json(positions);
    let line = format!("{},plan,{:.2},{},{},{},{}", ts, equity, max_positions, cap_bps, risk_bps, json);
    writeln!(f, "{}", line)?;
    Ok(())
}

fn to_positions_json(positions: &[(f64, f64)]) -> String {
    let mut out = String::from("[");
    for (i, (alloc, risk)) in positions.iter().enumerate() {
        if i > 0 { out.push(','); }
        out.push_str(&format!(
            "{{\"alloc_notional\":{:.2},\"risk_notional\":{:.2}}}",
            alloc, risk
        ));
    }
    out.push(']');
    out
}
