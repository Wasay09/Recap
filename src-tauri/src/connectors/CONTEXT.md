# src-tauri/src/connectors/ - Modular Tool Connectors

One job: ingest read-only messages from external PM tools into `SourceItem` records through the `SourceConnector` trait.

## Inputs
- Trait definition: `mod.rs`
- Shared item model: `../models.rs`
- Secrets helper: `../secrets.rs`

Do NOT load: frontend components or unrelated AI/filter code unless adding a new `SourceKind`.

## Process
1. Copy the shape of `mock.rs` (or `microsoft.rs` for OAuth) into `<tool>.rs`.
2. Implement `SourceConnector` returning normalized `SourceItem` items with deep links (`url`) and read-only scopes.
3. Add the variant to `SourceKind` in `../models.rs` and `../../../src/lib/types.ts`, then register in `../lib.rs`.
4. Format timestamps older than 7 days as absolute dates (`%b %-d`).

## Outputs
- Normalized `Vec<SourceItem>` passed into `../filter.rs`.

## Check
Run `cargo check --offline --manifest-path src-tauri/Cargo.toml` and `npm run check`.
