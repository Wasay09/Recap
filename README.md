# Recap

**Return already caught up.**

Recap is a lightweight, **100% free** desktop overlay for project managers. It floats over any app in light, see-through glass and summarizes every **Outlook email** and **Microsoft Teams message** you missed while away.

---

## Download

Get the latest installer directly from **https://recap-website-flame.vercel.app/**:

- **macOS (Apple Silicon):** `Recap_*_aarch64.dmg`
- **Windows (10 / 11):** `Recap_*_x64-setup.exe` *(or `.msi`)*
- **Linux:** `Recap_*_amd64.AppImage` *(or `.deb` / `.rpm`)*

> **First-time open note:** Recap is free and doesn't use paid signing certificates.
> - **macOS:** Drag Recap to **Applications**, then right-click → **Open** once (or allow it in **System Settings → Privacy & Security → Open Anyway**). If macOS says the app is damaged, run `xattr -cr /Applications/Recap.app` once in Terminal.
> - **Windows:** If SmartScreen appears, click **More info → Run anyway** once.

---

## What It Does

- **Catch-up brief:** Shows *What You Missed*, *Needs Attention* (blockers, deadlines, `@mentions`), and *Key Points* with one-click links back to the original email or message.
- **See-through floating window:** Draggable anywhere on screen, stays on top of whatever tool you're using, with adjustable transparency in Settings.
- **Floating pill minimize (`—`):** Shrinks Recap into a tiny draggable pill displaying your urgent count. Click the pill anytime to open it back up.
- **Quick shortcut:** Press **`Cmd + Shift + Space`** (macOS) or **`Ctrl + Shift + Space`** (Windows / Linux) to show or hide Recap instantly.
- **Quick Ask:** Ask follow-up questions against your recent missed messages right from the bottom bar.

---

## Getting Started

1. **Open Recap** — Demo Data is turned on by default so you can explore the interface right away.
2. **Connect your account** — Open the **Settings** gear icon, enter your Outlook / Microsoft Teams email, and click **Sign in with Microsoft** for read-only access.
3. **Optional free AI upgrade** — Recap works out of the box with instant built-in summaries. For smarter offline summaries, install [Ollama](https://ollama.com/) (free) and run `ollama pull qwen2.5:3b`, or paste a free-tier Google Gemini or Groq API key in Settings.

---

## Privacy & Cost

- **\$0 forever:** No subscriptions, no accounts, no paid servers.
- **Read-only & local-first:** Recap never sends emails or messages on your behalf. Cached summaries stay on your device, and credentials are stored securely in your OS Keychain. Clear everything anytime with **Clear Cache** in Settings.
- **Ultra-lightweight:** Built with native desktop technology so it uses minimal CPU and RAM while sitting idle.