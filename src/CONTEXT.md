# src/ - Svelte 5 Transparent HUD & Floating Pill

One job: render Recap's light see-through overlay, collapsible floating pill, brief tabs, quick ask bar, and settings drawer.

## Inputs
- Reference (every change): `../DESIGN.md`
- Reference (motion/UI): `../.agents/references/ui-cheatsheet.md`
- Reference (perf): `../.agents/references/performance-cheatsheet.md`
- Backend contract: `../src-tauri/src/models.rs` (mirrored by `lib/types.ts`)

Do NOT load: `../src-tauri/src/connectors/` unless changing IPC payloads.

## Process
1. Keep components lightweight (Svelte 5 runes, zero heavy UI libraries).
2. Route all Tauri IPC through `lib/api.ts` so browser preview still works.
3. Follow `../DESIGN.md`: exact CSS transitions, `--ease-out`, `:active` press scale, `tabular-nums`, and all three `@media` accessibility guards.

## Outputs
- Production bundle in `../dist/` via `npm run build`.

## Check
Run `npm run check && npm run build` — must report 0 errors and 0 warnings.
