# Recap — Workspace Router

Lightweight, **100% free (\$0)**, Cluely-style transparent desktop HUD for project managers (Outlook & Microsoft Teams), built with **Tauri v2 + Rust + Svelte 5**.

> Entry file follows ICM invariants (small, stable router; no content payload). Tool-specific pointer: `GEMINI.md`.

## Where Everything Lives

| Path | Job |
| --- | --- |
| `src/` | Svelte 5 transparent HUD & pill (`src/CONTEXT.md`) |
| `src-tauri/` | Rust backend: SQLite/FTS5, Keychain, \$0 AI (`src-tauri/CONTEXT.md`) |
| `src-tauri/src/connectors/` | Modular connectors (`src-tauri/src/connectors/CONTEXT.md`) |
| `website/` | Free static download site for Vercel (`website/CONTEXT.md`) |
| `.github/workflows/release.yml` | Builds free `.dmg`, `.msi`/`.exe`, `.AppImage`/`.deb` on `v*` tag |
| `DESIGN.md` | UI, translucent material & motion rules (Emil Kowalski + Apple Design) |
| `README.md` | Local run instructions, free Entra setup, and Ollama setup |
| `.agents/skills/` | Installed agent skills (`icm-architect` + `emilkowalski/skills`) |
| `.agents/references/` | Quick UI & animation performance cheatsheets |

## Task Routing

| Task | Read first |
| --- | --- |
| Build or restructure folders / docs / workflows | `.agents/skills/icm-architect/SKILL.md` |
| Design or polish UI components & interactions | `DESIGN.md`, `.agents/skills/emil-design-eng/SKILL.md` |
| Translucent glass, typography, springs, or gestures | `DESIGN.md`, `.agents/skills/apple-design/SKILL.md` |
| Build or review animations / performance | `.agents/skills/animate/SKILL.md`, `.agents/skills/review-animations/SKILL.md`, `.agents/references/performance-cheatsheet.md` |
| Stress-test edge cases or layout shifts | `.agents/skills/break-ui/SKILL.md`, `.agents/skills/fix-layout-shift/SKILL.md` |
| Add a new PM tool connector (Slack, Gmail, Jira…) | `src-tauri/src/connectors/mod.rs` |
| Change Microsoft 365 email-first OAuth / `DEFAULT_MS_CLIENT_ID` | `src-tauri/src/connectors/microsoft.rs` |
| Change \$0 AI cascade (Ollama / Gemini / Groq / Rust rules) | `src-tauri/src/ai.rs` |

## Project Constraints

1. **\$0 cost:** Never introduce paid APIs, hosted backends, or required subscriptions.
2. **Low CPU/RAM:** No busy loops; unload Ollama (`keep_alive: "0"`); animate only `transform` and `opacity`.
3. **One home per fact:** Source trees (`src/`, `src-tauri/`) stay in standard Tauri/Vite paths so builds work cleanly; do not move build roots into numbered folders.
4. **Verify before finishing:** `npm run check && npm run build` and `cargo check --offline --manifest-path src-tauri/Cargo.toml`.
