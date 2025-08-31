use crate::layer::Layer;
use osxf_core::prelude::*;
use std::fs::OpenOptions;
use std::io::{Write, BufRead, BufReader};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};
use std::fs;

/// Execution engine (multi-RPC, priority fees, jitter) — dry-run stub
/// NOTE: Intentionally routes through guard semantics first (L7-before-L6 safety).
/// We don't place real orders yet; we only log allow/deny decisions to `var/log/exec.log`
/// and emit a DRY-RUN order plan into `var/log/orders.log` by consuming L4/L5 outputs.
pub struct L6ExecutionEngine;

impl Layer for L6ExecutionEngine {
    fn id(&self) -> u8 { 6 }
    fn name(&self) -> &'static str { "L6 — Execution engine (multi-RPC, priority fees, jitter)" }

    fn init(&self) -> Result<()> {
        // nothing to init yet (RPC wiring comes later)
        Ok(())
    }

    fn run(&self) -> Result<()> {
        let dry_run = env_bool("OSXF_EXEC_DRY_RUN", true);
        let kill = env_bool("HALT", false) || env_bool("OSXF_KILL_SWITCH", false);

        let ts = now_epoch();
        let log_path    = Path::new("var").join("log").join("exec.log");
        let orders_path = Path::new("var").join("log").join("orders.log");
        let details_allow = format!(
            r#"{{"layer":6,"stage":"run","dry_run":{},"candidate":"MOCK","action":"ALLOW"}}"#,
            dry_run
        );
        let details_deny  = r#"{"layer":6,"stage":"run","dry_run":true,"candidate":"MOCK","action":"DENY","reason":"kill_switch"}"#.to_string();

        fs::create_dir_all("var/log")?;

        // Pre-trade check (guard semantics). We don't call L7 directly yet—just mirror its kill toggle idea.
        let (event, details) = if kill {
            ("exec_skipped", details_deny)
        } else {
            ("exec_prepared", details_allow)
        };

        let mut f = OpenOptions::new().create(true).append(true).open(&log_path)?;
        writeln!(f, "{},{},{}", ts, event, details)?;

        // If we're allowed to proceed and in dry-run mode, produce an order plan
        if !kill && dry_run {
            // Read inputs
            let allow     = read_l4_allow_list("var/log/filters.log").unwrap_or_default();
            let positions = read_l5_positions("var/log/allocator.log").unwrap_or_default();

            // Zip the allow list with positions (truncate to the shortest)
            let n = std::cmp::min(allow.len(), positions.len());
            if n > 0 {
                let mut of = OpenOptions::new().create(true).append(true).open(&orders_path)?;
                for i in 0..n {
                    let sym = &allow[i];
                    let (alloc_notional, risk_notional) = positions[i];
                    // JSON lines (no serde)
                    let line = format!(
                        "{{\"layer\":6,\"stage\":\"order_plan\",\"ts\":{},\"symbol\":\"{}\",\"alloc_notional\":{:.2},\"risk_notional\":{:.2},\"action\":\"BUY\",\"source\":{{\"filters\":\"var/log/filters.log\",\"allocator\":\"var/log/allocator.log\"}}}}",
                        ts,
                        escape_json(sym),
                        alloc_notional,
                        risk_notional
                    );
                    writeln!(of, "{}", line)?;
                }
            } else {
                // Nothing to plan; still create the file to signal execution
                let mut of = OpenOptions::new().create(true).append(true).open(&orders_path)?;
                let line = format!(
                    "{{\"layer\":6,\"stage\":\"order_plan\",\"ts\":{},\"note\":\"no_candidates_or_positions\"}}",
                    ts
                );
                writeln!(of, "{}", line)?;
            }
        }

        Ok(())
    }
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

fn now_epoch() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

/* ------------------------ L6 Helpers (no-serde) ------------------------ */

fn read_last_non_empty_line(path: &str) -> Option<String> {
    let p = Path::new(path);
    if !p.exists() { return None; }
    let f = OpenOptions::new().read(true).open(p).ok()?;
    let r = BufReader::new(f);
    let mut last: Option<String> = None;
    for line in r.lines() {
        if let Ok(l) = line {
            let t = l.trim();
            if !t.is_empty() { last = Some(t.to_string()); }
        }
    }
    last
}

/// From L4's CSV last line (`ts,filters_ready,{"allow":[...],"deny":[...]...}`) extract the allow list.
fn read_l4_allow_list(filters_log: &str) -> Option<Vec<String>> {
    let line = read_last_non_empty_line(filters_log)?;
    // Split CSV into 3 fields: ts, event, details_json
    let mut parts = line.splitn(3, ',');
    let _ts = parts.next()?;
    let _ev = parts.next()?;
    let details = parts.next()?.trim();
    Some(extract_string_array(details, "\"allow\""))
}

/// From L5's CSV last line (`ts,plan,....,{positions_json}`) extract (alloc_notional, risk_notional) per position.
fn read_l5_positions(alloc_log: &str) -> Option<Vec<(f64, f64)>> {
    let line = read_last_non_empty_line(alloc_log)?;
    let mut parts = line.splitn(7, ','); // we expect 7 parts; last is JSON array
    let _ts = parts.next()?;
    let _ev = parts.next()?;
    let _equity = parts.next()?;
    let _maxp = parts.next()?;
    let _cap = parts.next()?;
    let _riskbps = parts.next()?;
    let json = parts.next()?.trim();
    Some(extract_alloc_pairs(json))
}

/// Extract string array for a given key from a compact JSON (no nesting beyond array of strings).
fn extract_string_array(json: &str, key: &str) -> Vec<String> {
    // Find key
    if let Some(pos) = json.find(key) {
        if let Some(start) = json[pos..].find('[') {
            let start_idx = pos + start + 1;
            if let Some(end_rel) = json[start_idx..].find(']') {
                let inner = &json[start_idx..start_idx+end_rel];
                // Arrays are simple strings → split on commas
                return inner
                    .split(',')
                    .filter_map(|s| {
                        let t = s.trim().trim_matches('"').to_string();
                        if t.is_empty() { None } else { Some(t) }
                    })
                    .collect();
            }
        }
    }
    vec![]
}

/// Extract (alloc_notional, risk_notional) pairs from positions JSON array without serde.
fn extract_alloc_pairs(json: &str) -> Vec<(f64, f64)> {
    let mut out = Vec::new();
    // Tiny tolerant parser: scan objects {...}
    let bytes = json.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'{' {
            if let Some(end) = json[i+1..].find('}') {
                let obj = &json[i+1..i+1+end];
                let alloc = extract_number_after(obj, "\"alloc_notional\":");
                let risk  = extract_number_after(obj, "\"risk_notional\":");
                if let (Some(a), Some(r)) = (alloc, risk) {
                    out.push((a, r));
                }
                i += end + 2;
                continue;
            }
        }
        i += 1;
    }
    out
}

fn extract_number_after(hay: &str, needle: &str) -> Option<f64> {
    let pos = hay.find(needle)? + needle.len();
    let tail = &hay[pos..];
    // read until first char that's not part of number
    let mut num = String::new();
    for ch in tail.chars() {
        if ch.is_ascii_digit() || ch == '.' {
            num.push(ch);
        } else {
            break;
        }
    }
    num.parse::<f64>().ok()
}

fn escape_json(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}
