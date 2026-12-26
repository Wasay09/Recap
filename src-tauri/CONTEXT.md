# src-tauri/ - Rust Desktop Core & Efficiency Backend

One job: run the native Tauri v2 window/tray/hotkey shell, local SQLite+FTS5 cache, OS Keychain secrets, deterministic pre-filter, and \$0 AI cascade.

## Inputs
- Architecture & constraints: `../AGENTS.md`
- Frontend API mirrors: `../src/lib/types.ts`, `../src/lib/api.ts`
- Connectors: `src/connectors/CONTEXT.md`

Do NOT load: `../src/app.css` or `../.agents/skills/emil-*` for backend-only changes.

## Process
1. Keep idle CPU/RAM near zero: no busy polling loops, unload Ollama (`keep_alive: "0"`).
2. Keep secrets exclusively in OS Keychain (`src/secrets.rs`), never plaintext JSON/SQLite.
3. Keep async Tauri commands returning `Result<T, String>`.

## Outputs
- Verified Rust crate (`pulsebrief`) and Tauri bundle via `npm run tauri build`.

## Check
Run `cargo check --offline --manifest-path src-tauri/Cargo.toml` — must report 0 errors and 0 warnings.
