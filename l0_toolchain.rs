use crate::layer::Layer;
use osxf_core::prelude::*;
use osxf_core::OsxfError; // <-- bring OsxfError into scope
use std::{fs, path::Path, process::Command};

/// Toolchain & Multi-Wallet base
pub struct L0Toolchain;

impl Layer for L0Toolchain {
    fn id(&self) -> u8 {
        0
    }
    fn name(&self) -> &'static str {
        "L0 — Toolchain & Multi-Wallet base"
    }

    fn init(&self) -> Result<()> {
        // 1) Print rustc version (sanity check — no external deps)
        match Command::new("rustc").arg("--version").output() {
            Ok(out) => {
                let v = String::from_utf8_lossy(&out.stdout);
                println!("[L0] rustc: {}", v.trim());
            }
            Err(e) => {
                return Err(OsxfError::Other(format!(
                    "rustc not found or not runnable: {e}"
                )));
            }
        }

        // 2) Create local runtime directories for later layers
        let dirs = ["var/log", "var/data", "var/cache"];
        for d in dirs {
            let p = Path::new(d);
            if !p.exists() {
                fs::create_dir_all(p)?;
            }
        }
        println!("[L0] ensured runtime dirs: var/log, var/data, var/cache");

        Ok(())
    }

    fn run(&self) -> Result<()> {
        // No-op for now
        Ok(())
    }
}
