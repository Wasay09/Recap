# Recap

A lightweight, **100% free**, Cluely-style transparent desktop HUD for project managers that summarizes what you missed while away across **Outlook** and **Microsoft Teams**.

Built with **Tauri v2 + Rust + Svelte 5** for minimal CPU/RAM usage, native frosted-glass vibrancy, and a tiny downloadable binary.

## Key Features

- **Cluely-Style Floating Overlay:** Frameless, translucent, draggable always-on-top glass HUD with adjustable opacity and a global hotkey (`Cmd + Shift + Space` on macOS, `Ctrl + Shift + Space` on Windows/Linux).
- **Floating Pill Minimize (`—`):** Clicking the minimize button collapses the HUD into a tiny draggable pill displaying your urgent attention count; click it to expand back.
- **Close to Menu Bar / Tray (`×`):** Keeps Recap quietly out of the way in your tray/menu bar.
- **Outlook & Microsoft Teams Connector:** Read-only Microsoft Graph integration using OAuth 2.0 **Device Code Flow** ($0 backend cost). Demo Mode is enabled out of the box so you can preview immediately.
- **100% Free ($0) Hybrid AI Engine:**
  1. **Local Ollama** (default if installed — private, offline, unloads immediately after summarizing to save RAM).
  2. **Free-Tier Cloud BYOK** (optional Google Gemini or Groq free-tier API key, stored in your OS Keychain).
  3. **Instant Rust Extractive Fallback** (works immediately with zero AI installed and zero API keys).
- **Local SQLite + FTS5 Cache:** Fast follow-up Quick Ask search, deterministic noise filtering, and OS Keychain secret storage (no plaintext tokens on disk).

## Development

Prerequisites:
- Node.js 20+
- Rust stable (`rustup`)

```bash
npm install
npm run tauri dev
```

To build a release binary locally:

```bash
npm run tauri build
```

## Free Download Website (Vercel) & Auto-Built Installers ($0)

End users never need `npm run tauri dev` or a terminal:

1. **Publish real double-clickable installers (free on GitHub Actions):**
   Push a version tag to GitHub:
   ```bash
   git tag v0.1.0 && git push origin v0.1.0
   ```
   `.github/workflows/release.yml` automatically builds macOS (`.dmg` for Apple Silicon & Intel), Windows (`.msi` / `.exe`), and Linux (`.AppImage` / `.deb`) installers and uploads them to **GitHub Releases**.
2. **Host the download website (free on Vercel):**
   Import `https://github.com/Wasay09/Recap` on [vercel.com](https://vercel.com/), set **Root Directory** to `website`, leave Framework Preset as **Other**, and click **Deploy**. Every download button automatically points to `releases/latest`.

## Connecting Real Outlook & Microsoft Teams ($0 Setup)

Microsoft does not allow any app to read a mailbox or Teams chats from *only* an email address without the user approving sign-in (for security). Instead, **you register one single free Microsoft Entra app once** for Recap, bake its public Client ID into `DEFAULT_MS_CLIENT_ID` in `src-tauri/src/connectors/microsoft.rs`, and then **every user who downloads Recap only enters their email address and clicks "Sign in with Microsoft"** (using OAuth 2.0 + PKCE loopback with `login_hint` — $0 backend cost).

One-time free developer setup:
1. Go to the [Microsoft Entra Admin Center](https://entra.microsoft.com/) (free account works).
2. **App registrations → New registration**:
   - Name: `Recap`
   - Supported account types: Accounts in any organizational directory and personal Microsoft accounts.
   - Redirect URI: **Mobile and desktop applications** → `http://127.0.0.1`
3. Under **Authentication → Advanced settings**, enable **Allow public client flows**.
4. Under **API permissions → Add a permission → Microsoft Graph → Delegated permissions**, add:
   - `User.Read`
   - `Mail.Read`
   - `Chat.Read`
   - *(Optional, may require IT admin approval)* `ChannelMessage.Read.All`, `Team.ReadBasic.All`, `Channel.ReadBasic.All`
5. Paste the **Application (Client) ID** into `DEFAULT_MS_CLIENT_ID` in `src-tauri/src/connectors/microsoft.rs` (or into Settings → Advanced during local testing).

## Adding Local AI ($0, Private, Offline)

Install [Ollama](https://ollama.com/) (free) and pull a lightweight model:

```bash
ollama pull qwen2.5:3b
```

Recap auto-detects Ollama and unloads the model after summarizing (`keep_alive: "0"`) to keep RAM usage minimal.

## Adding More Connectors Later

All integrations implement the `SourceConnector` trait in `src-tauri/src/connectors/mod.rs`. Drop in a new module (e.g., `slack.rs`, `gmail.rs`, `jira.rs`, `linear.rs`, `asana.rs`, `notion.rs`) and register it in `lib.rs`.
