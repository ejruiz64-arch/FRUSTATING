# Omega Sniper X Fusion — Layered Stub Workspace (L0–L19)

This is a **clean, compiling Rust workspace** that stubs **20 layers** (L0–L19). 
Each layer is a no-op implementation you can fill in progressively. The `app` binary loads and initializes every layer in order.

## Structure
- `core/` → `osxf_core` library with shared types, errors, and config structs.
- `layers/` → `osxf_layers` library exposing the Layer trait and 20 stub layer modules.
- `app/` → `osxf_app` binary that prints and initializes all layers (stubs only).

## Windows Prereqs
- Rust (stable)
- (Optional for later) OpenSSL 1.1.1w — **not required** for this stub build.

## Build & Run
```powershell
# from the workspace root
cargo build

# run the app; optionally pass a config file
cargo run -p app -- config/config.toml
```

If `config/config.toml` is present, it will be parsed and reported as loaded.
