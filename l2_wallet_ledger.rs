use crate::layer::Layer;
use osxf_core::prelude::*;
use osxf_core::OsxfError;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

/// Wallet + Ledger (dev stub, no external deps)
/// - Creates var/data/wallet_id.txt (stable dev ID)
/// - Ensures var/data/ledger.csv with header
/// - Appends an init row
pub struct L2WalletLedger;

impl Layer for L2WalletLedger {
    fn id(&self) -> u8 {
        2
    }
    fn name(&self) -> &'static str {
        "L2 — Wallet + Ledger"
    }

    fn init(&self) -> Result<()> {
        let data_dir = Path::new("var").join("data");
        if !data_dir.exists() {
            fs::create_dir_all(&data_dir)?;
        }

        let wallet_id_path = data_dir.join("wallet_id.txt");
        let wallet_id = ensure_wallet_id(&wallet_id_path)?;

        let ledger_path = data_dir.join("ledger.csv");
        ensure_ledger_header(&ledger_path)?;
        append_ledger_init(&ledger_path, &wallet_id)?;

        println!(
            "[L2] wallet_id: {}  |  files: {}, {}",
            wallet_id,
            display(&wallet_id_path),
            display(&ledger_path)
        );
        Ok(())
    }

    fn run(&self) -> Result<()> {
        Ok(())
    }
}

fn ensure_wallet_id(path: &Path) -> Result<String> {
    if path.exists() {
        let id = fs::read_to_string(path)?.trim().to_string();
        if id.is_empty() {
            return Err(OsxfError::Other(format!(
                "wallet_id file empty: {}",
                display(path)
            )));
        }
        return Ok(id);
    }

    // Pseudo-random dev ID (no external crates)
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    let mut state: u128 = now.as_nanos() ^ (std::process::id() as u128);

    // LCG constants (64-bit) — fine for a dev ID
    const A: u128 = 6364136223846793005;
    const C: u128 = 1442695040888963407;

    const ALPHABET: &[u8] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";
    let mut rand_part = String::with_capacity(24);
    for _ in 0..24 {
        state = state.wrapping_mul(A).wrapping_add(C);
        let idx = ((state >> 32) as u64 % 62) as usize;
        rand_part.push(ALPHABET[idx] as char);
    }

    let ts = now.as_secs();
    let wallet_id = format!("devw-{ts}-{rand_part}");
    fs::write(path, &wallet_id)?;
    Ok(wallet_id)
}

fn ensure_ledger_header(path: &Path) -> Result<()> {
    if path.exists() {
        return Ok(());
    }
    let mut f = OpenOptions::new().create(true).append(true).open(path)?;
    writeln!(f, "timestamp,event,details")?;
    Ok(())
}

fn append_ledger_init(path: &Path, wallet_id: &str) -> Result<()> {
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let mut f = OpenOptions::new().create(true).append(true).open(path)?;
    writeln!(
        f,
        "{ts},wallet_initialized,{{\"wallet_id\":\"{wallet_id}\"}}"
    )?;
    Ok(())
}

fn display(p: &Path) -> String {
    p.to_string_lossy().to_string()
}
