<script lang="ts">
  import { onMount } from "svelte";
  import {
    checkOllama,
    clearCache,
    disconnectMicrosoft,
    finishMicrosoftEmailLogin,
    openExternalUrl,
    pollMicrosoftLogin,
    saveApiKey,
    startMicrosoftEmailLogin,
    startMicrosoftLogin,
  } from "../api";
  import type {
    AppSettings,
    DeviceCodeResponse,
    OllamaStatus,
  } from "../types";

  let {
    settings,
    onUpdateSettings,
    onOpacityPreview,
    onClose,
    onCacheCleared,
  }: {
    settings: AppSettings;
    onUpdateSettings: (next: AppSettings) => Promise<void>;
    onOpacityPreview: (val: number) => void;
    onClose: () => void;
    onCacheCleared: () => Promise<void>;
  } = $props();

  let draft = $state<AppSettings>({
    opacity: 0.82,
    always_on_top: true,
    away_threshold_minutes: 30,
    sync_on_wake: true,
    use_demo_data: true,
    ai_mode: "auto",
    ollama_url: "http://127.0.0.1:11434",
    ollama_model: "qwen2.5:3b",
    ms_email: "",
    ms_client_id: "",
    ms_tenant_id: "common",
    include_teams_channels: false,
    gemini_key_set: false,
    groq_key_set: false,
    ms_connected: false,
    ms_builtin_client_configured: false,
  });
  let ollama = $state<OllamaStatus | null>(null);
  let geminiKey = $state("");
  let groqKey = $state("");
  let statusMessage = $state<string | null>(null);
  let deviceAuth = $state<DeviceCodeResponse | null>(null);
  let authStatus = $state<string | null>(null);
  let signingIn = $state(false);
  let pollTimer: number | null = null;

  $effect(() => {
    draft = { ...settings };
  });

  onMount(() => {
    void refreshOllama();
    return () => {
      if (pollTimer !== null) {
        clearInterval(pollTimer);
      }
    };
  });

  async function refreshOllama() {
    try {
      ollama = await checkOllama();
    } catch {
      ollama = {
        available: false,
        models: [],
        recommended_model: "qwen2.5:3b",
      };
    }
  }

  async function commitSettings() {
    await onUpdateSettings({ ...draft });
    statusMessage = "Saved.";
    setTimeout(() => {
      if (statusMessage === "Saved.") statusMessage = null;
    }, 1800);
  }

  async function handleSaveKey(provider: "gemini" | "groq") {
    const val = provider === "gemini" ? geminiKey.trim() : groqKey.trim();
    const updated = await saveApiKey(provider, val);
    draft = { ...updated };
    if (provider === "gemini") geminiKey = "";
    else groqKey = "";
    await onUpdateSettings(updated);
    statusMessage = val
      ? `${provider === "gemini" ? "Gemini" : "Groq"} free key stored in OS Keychain.`
      : `${provider === "gemini" ? "Gemini" : "Groq"} key cleared.`;
  }

  async function startMsEmailAuth() {
    const email = draft.ms_email.trim();
    if (!email || !email.includes("@")) {
      authStatus = "Enter your Outlook or Microsoft Teams email address first.";
      return;
    }
    signingIn = true;
    authStatus = "Opening Microsoft sign-in in your browser…";
    try {
      await onUpdateSettings({ ...draft });
      const started = await startMicrosoftEmailLogin(email);
      await openExternalUrl(started.auth_url);
      authStatus = `Finish signing in as ${started.email} in your browser…`;
      const res = await finishMicrosoftEmailLogin();
      if (res.status === "authorized") {
        authStatus = `Connected${res.account_email ? ` as ${res.account_email}` : ""}.`;
        draft = {
          ...draft,
          ms_email: res.account_email || email,
          ms_connected: true,
          use_demo_data: false,
        };
        await onUpdateSettings({ ...draft });
      } else {
        authStatus = res.message;
      }
    } catch (err) {
      authStatus = String(err);
    } finally {
      signingIn = false;
    }
  }

  async function startMsDeviceFallback() {
    await onUpdateSettings({ ...draft });
    authStatus = "Requesting device login code…";
    try {
      const code = await startMicrosoftLogin();
      deviceAuth = code;
      authStatus = "Waiting for sign-in confirmation…";
      if (pollTimer !== null) clearInterval(pollTimer);
      pollTimer = window.setInterval(async () => {
        try {
          const res = await pollMicrosoftLogin(code.device_code);
          if (res.status === "authorized") {
            if (pollTimer !== null) clearInterval(pollTimer);
            pollTimer = null;
            deviceAuth = null;
            authStatus = `Connected${res.account_email ? ` as ${res.account_email}` : ""}.`;
            draft = {
              ...draft,
              ms_email: res.account_email || draft.ms_email,
              ms_connected: true,
              use_demo_data: false,
            };
            await onUpdateSettings({ ...draft });
          } else if (res.status === "expired" || res.status === "error") {
            if (pollTimer !== null) clearInterval(pollTimer);
            pollTimer = null;
            deviceAuth = null;
            authStatus = res.message;
          }
        } catch (err) {
          if (pollTimer !== null) clearInterval(pollTimer);
          pollTimer = null;
          authStatus = String(err);
        }
      }, Math.max(code.interval, 3) * 1000);
    } catch (err) {
      authStatus = String(err);
    }
  }

  async function handleDisconnectMs() {
    const updated = await disconnectMicrosoft();
    draft = { ...updated };
    await onUpdateSettings(updated);
    authStatus = "Microsoft 365 disconnected & tokens removed from Keychain.";
  }

  async function handleClearCache() {
    await clearCache();
    await onCacheCleared();
    statusMessage = "Local SQLite cache cleared.";
  }
</script>

<div style="display:flex;align-items:center;justify-content:space-between;margin-bottom:2px;">
  <span class="section-label" style="margin:0;">Settings</span>
  <button class="ghost-btn" onclick={onClose}>Back to Brief</button>
</div>

{#if statusMessage}
  <div class="chip engine" style="align-self:flex-start;">{statusMessage}</div>
{/if}

<!-- Microsoft 365 Connector (Email-First) -->
<section class="settings-group">
  <div class="settings-title">
    <span>Outlook & Microsoft Teams</span>
    <span class="chip {draft.ms_connected ? 'engine' : 'demo'}">
      {draft.ms_connected ? "Connected" : "Demo Mode"}
    </span>
  </div>

  <label class="settings-row">
    <span>Use Demo PM Data (preview without login)</span>
    <input type="checkbox" bind:checked={draft.use_demo_data} onchange={commitSettings} />
  </label>

  <div>
    <label class="field-label" for="ms-email">
      Outlook / Microsoft Teams Email Address
    </label>
    <input
      id="ms-email"
      class="text-input"
      type="email"
      bind:value={draft.ms_email}
      placeholder="you@company.com or you@outlook.com"
      disabled={draft.ms_connected}
    />
  </div>

  <label class="settings-row">
    <span>Also read Teams channels (in addition to chats & DMs)</span>
    <input type="checkbox" bind:checked={draft.include_teams_channels} onchange={commitSettings} />
  </label>

  <div style="display:flex;gap:6px;flex-wrap:wrap;">
    {#if draft.ms_connected}
      <button class="ghost-btn danger" onclick={handleDisconnectMs}>Disconnect</button>
    {:else}
      <button
        class="ghost-btn primary"
        onclick={startMsEmailAuth}
        disabled={signingIn}
      >
        {signingIn ? "Waiting for Microsoft…" : "Sign in with Microsoft"}
      </button>
    {/if}
  </div>

  <p class="helper-note">
    Microsoft requires a one-time browser approval for security — PulseBrief only requests
    read-only access and stores your session in the OS Keychain.
  </p>

  <details style="margin-top:2px;">
    <summary class="helper-note" style="cursor:pointer;color:var(--text-secondary);">
      Advanced (Developer / Self-Hosted App ID)
    </summary>
    <div style="display:flex;flex-direction:column;gap:6px;margin-top:6px;">
      <p class="helper-note">
        {#if draft.ms_builtin_client_configured}
          Official PulseBrief App ID is built in — leave blank unless using your own registration.
        {:else}
          Dev build: paste a free Entra Public Client ID once here (or into
          <code>DEFAULT_MS_CLIENT_ID</code> before release so users never see this).
        {/if}
      </p>
      <div style="display:grid;grid-template-columns:1fr 90px;gap:6px;">
        <input
          class="text-input"
          bind:value={draft.ms_client_id}
          placeholder="Optional Client ID override"
        />
        <input
          class="text-input"
          bind:value={draft.ms_tenant_id}
          placeholder="common"
        />
      </div>
      <div style="display:flex;gap:6px;">
        <button class="ghost-btn" onclick={commitSettings}>Save Override</button>
        {#if !draft.ms_connected}
          <button class="ghost-btn" onclick={startMsDeviceFallback}>
            Use Device Code instead
          </button>
        {/if}
      </div>
    </div>
  </details>

  {#if deviceAuth}
    <div class="device-code-box">
      <div style="font-size:10.5px;color:var(--text-secondary);">
        Enter this code at Microsoft Device Login:
      </div>
      <div class="code-value">{deviceAuth.user_code}</div>
      <button
        class="ghost-btn primary"
        style="align-self:flex-start;"
        onclick={() => openExternalUrl(deviceAuth!.verification_uri)}
      >
        Open {deviceAuth.verification_uri} ↗
      </button>
    </div>
  {/if}

  {#if authStatus}
    <p class="helper-note" style="color:var(--text-secondary);">{authStatus}</p>
  {/if}
</section>

<!-- 100% Free AI Engine -->
<section class="settings-group">
  <div class="settings-title">
    <span>AI Engine (100% Free / $0)</span>
    <span class="chip engine">
      {ollama?.available ? "Ollama Detected" : "Zero-Cost Ready"}
    </span>
  </div>

  <div>
    <label class="field-label" for="ai-mode">Summarization Strategy</label>
    <select id="ai-mode" class="select-input" bind:value={draft.ai_mode} onchange={commitSettings}>
      <option value="auto">Auto (Ollama → Free Key → Rust Rules)</option>
      <option value="ollama">Local Ollama only ($0, private, offline)</option>
      <option value="gemini">Google Gemini Free Tier BYOK ($0)</option>
      <option value="groq">Groq Free Tier BYOK ($0)</option>
      <option value="extractive">Instant Rust Rules only ($0, 0 MB AI)</option>
    </select>
  </div>

  <div>
    <div class="settings-row" style="margin-bottom:3px;">
      <label class="field-label" for="ollama-model" style="margin:0;">Local Ollama Model</label>
      <button class="ghost-btn" onclick={refreshOllama}>Detect</button>
    </div>
    <input
      id="ollama-model"
      class="text-input"
      bind:value={draft.ollama_model}
      placeholder="qwen2.5:3b"
    />
    <p class="helper-note" style="margin-top:4px;">
      {#if ollama?.available}
        Detected models: {ollama.models.length ? ollama.models.join(", ") : "none yet"}.
        Unloads immediately after summarizing to keep RAM low.
      {:else}
        Optional: install Ollama free & run <code>ollama pull qwen2.5:3b</code>.
        Until then, PulseBrief uses free BYOK or built-in instant Rust rules.
      {/if}
    </p>
  </div>

  <div style="display:flex;gap:6px;align-items:flex-end;">
    <div style="flex:1;">
      <label class="field-label" for="gemini-key">
        Gemini Free API Key {draft.gemini_key_set ? "(stored in Keychain)" : ""}
      </label>
      <input
        id="gemini-key"
        class="text-input"
        type="password"
        bind:value={geminiKey}
        placeholder="AIza…"
      />
    </div>
    <button class="ghost-btn" onclick={() => handleSaveKey("gemini")}>Save</button>
  </div>

  <div style="display:flex;gap:6px;align-items:flex-end;">
    <div style="flex:1;">
      <label class="field-label" for="groq-key">
        Groq Free API Key {draft.groq_key_set ? "(stored in Keychain)" : ""}
      </label>
      <input
        id="groq-key"
        class="text-input"
        type="password"
        bind:value={groqKey}
        placeholder="gsk_…"
      />
    </div>
    <button class="ghost-btn" onclick={() => handleSaveKey("groq")}>Save</button>
  </div>
</section>

<!-- Overlay & Efficiency -->
<section class="settings-group">
  <div class="settings-title">
    <span>Overlay & Efficiency</span>
    <span class="chip">Cmd/Ctrl + Shift + Space</span>
  </div>

  <div class="settings-row">
    <span>Glass Opacity ({Math.round(draft.opacity * 100)}%)</span>
    <input
      type="range"
      min="0.45"
      max="0.95"
      step="0.02"
      bind:value={draft.opacity}
      oninput={() => onOpacityPreview(draft.opacity)}
      onchange={commitSettings}
    />
  </div>

  <div class="settings-row">
    <span>Away threshold (minutes)</span>
    <input
      class="text-input"
      type="number"
      min="5"
      max="720"
      style="width:76px;text-align:right;padding:4px 8px;"
      bind:value={draft.away_threshold_minutes}
      onchange={commitSettings}
    />
  </div>

  <label class="settings-row">
    <span>Refresh brief when waking from sleep</span>
    <input type="checkbox" bind:checked={draft.sync_on_wake} onchange={commitSettings} />
  </label>

  <div style="display:flex;justify-content:space-between;align-items:center;padding-top:2px;">
    <span class="helper-note">Cache lives locally in SQLite</span>
    <button class="ghost-btn danger" onclick={handleClearCache}>Clear Cache</button>
  </div>
</section>
