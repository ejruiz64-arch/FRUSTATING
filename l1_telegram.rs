use crate::layer::Layer;
use osxf_core::prelude::*;
use osxf_core::OsxfError;
use std::time::Duration;

pub struct L1Telegram;

impl Layer for L1Telegram {
    fn id(&self) -> u8 {
        1
    }
    fn name(&self) -> &'static str {
        "L1 — Telegram control/alerts"
    }

    fn init(&self) -> Result<()> {
        // Only send if OSXF_TELEGRAM_TEST_TEXT is set (no accidental spam).
        let text = match std::env::var("OSXF_TELEGRAM_TEST_TEXT") {
            Ok(t) => t,
            Err(_) => {
                println!("[L1] OSXF_TELEGRAM_TEST_TEXT not set → skipping test send");
                return Ok(());
            }
        };

        // Load token/chat_id from env or (optionally) from TOML via APP_CONFIG_PATH.
        let token_env = std::env::var("TELEGRAM_TOKEN").ok();
        let chat_env = std::env::var("TELEGRAM_CHAT_ID").ok();

        let (token, chat_id) = if let (Some(t), Some(c)) = (token_env, chat_env) {
            (t, c)
        } else if let Ok(cfg_path) = std::env::var("APP_CONFIG_PATH") {
            let raw = std::fs::read_to_string(&cfg_path)
                .map_err(|e| OsxfError::Other(format!("reading {cfg_path}: {e}")))?;
            let cfg: osxf_core::config::AppConfig = toml::from_str(&raw)
                .map_err(|e| OsxfError::Other(format!("parsing {cfg_path}: {e}")))?;
            let tg = cfg
                .telegram
                .ok_or_else(|| OsxfError::Config("missing [telegram] in config".into()))?;
            (tg.token, tg.chat_id)
        } else {
            return Err(OsxfError::Config(
                "Provide TELEGRAM_TOKEN & TELEGRAM_CHAT_ID env vars, or set APP_CONFIG_PATH to a TOML with [telegram]".into()
            ));
        };

        send_telegram(&token, &chat_id, &text)?;
        println!("[L1] Telegram test message sent");
        Ok(())
    }

    fn run(&self) -> Result<()> {
        Ok(())
    }
}

fn send_telegram(token: &str, chat_id: &str, text: &str) -> Result<()> {
    let url = format!("https://api.telegram.org/bot{token}/sendMessage");
    let client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(10))
        .build()
        .map_err(|e| OsxfError::Other(format!("build client: {e}")))?;

    let resp = client
        .get(&url)
        .query(&[("chat_id", chat_id), ("text", text)])
        .send()
        .map_err(|e| OsxfError::Other(format!("send request: {e}")))?;

    if let Err(e) = resp.error_for_status_ref() {
        return Err(OsxfError::Other(format!("telegram error: {e}")));
    }
    Ok(())
}
