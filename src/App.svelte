<script lang="ts">
  import { onMount } from "svelte";
  import {
    dismissItem,
    getBrief,
    getSettings,
    hideToTray,
    saveSettings,
    setAlwaysOnTop,
    setWindowMode,
  } from "./lib/api";
  import type { AppSettings, CatchupBrief } from "./lib/types";
  import HeaderBar from "./lib/components/HeaderBar.svelte";
  import FloatingPill from "./lib/components/FloatingPill.svelte";
  import BriefView from "./lib/components/BriefView.svelte";
  import QuickAskBar from "./lib/components/QuickAskBar.svelte";
  import SettingsDrawer from "./lib/components/SettingsDrawer.svelte";

  let minimized = $state(false);
  let settingsOpen = $state(false);
  let loading = $state(true);
  let errorMsg = $state<string | null>(null);
  let activeTab = $state<"brief" | "attention" | "key_points" | "sources">("brief");

  let brief = $state<CatchupBrief | null>(null);
  let settings = $state<AppSettings>({
    opacity: 0.62,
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

  let attentionCount = $derived(
    brief ? brief.attention.filter((item) => !item.dismissed).length : 0
  );
  let hasCritical = $derived(
    brief
      ? brief.attention.some(
          (item) => item.priority === "critical" && !item.dismissed
        )
      : false
  );

  function applyOpacity(val: number) {
    document.documentElement.style.setProperty("--glass-opacity", String(val));
  }

  async function loadBrief(forceRefresh = false) {
    loading = true;
    errorMsg = null;
    try {
      brief = await getBrief(forceRefresh);
    } catch (err) {
      errorMsg = String(err);
    } finally {
      loading = false;
    }
  }

  onMount(async () => {
    try {
      settings = await getSettings();
      applyOpacity(settings.opacity);
    } catch {
      applyOpacity(settings.opacity);
    }
    await loadBrief(false);
  });

  async function handleMinimizeToPill() {
    minimized = true;
    await setWindowMode("pill");
  }

  async function handleExpandFromPill() {
    await setWindowMode("expanded");
    minimized = false;
  }

  async function handleTogglePin() {
    const next = !settings.always_on_top;
    settings = { ...settings, always_on_top: next };
    await setAlwaysOnTop(next);
    await saveSettings(settings);
  }

  async function handleUpdateSettings(next: AppSettings) {
    settings = await saveSettings(next);
    applyOpacity(settings.opacity);
    await loadBrief(true);
  }

  async function handleToggleDismiss(id: string, next: boolean) {
    if (!brief) return;
    brief = {
      ...brief,
      attention: brief.attention.map((i) =>
        i.id === id ? { ...i, dismissed: next } : i
      ),
      key_points: brief.key_points.map((i) =>
        i.id === id ? { ...i, dismissed: next } : i
      ),
      sources: brief.sources.map((i) =>
        i.id === id ? { ...i, dismissed: next } : i
      ),
    };
    await dismissItem(id, next);
  }
</script>

{#if minimized}
  <FloatingPill
    {attentionCount}
    {hasCritical}
    onExpand={handleExpandFromPill}
  />
{:else}
  <main class="hud-shell">
    <HeaderBar
      awayLabel={brief?.away_label ?? ""}
      alwaysOnTop={settings.always_on_top}
      {loading}
      {settingsOpen}
      onRefresh={() => loadBrief(true)}
      onTogglePin={handleTogglePin}
      onToggleSettings={() => (settingsOpen = !settingsOpen)}
      onMinimizeToPill={handleMinimizeToPill}
      onCloseToTray={hideToTray}
    />

    {#if brief && !settingsOpen}
      <div class="status-strip">
        <div style="display:flex;align-items:center;gap:5px;min-width:0;">
          {#if brief.is_demo_data}
            <span class="chip demo">Demo Data</span>
          {:else}
            <span class="chip outlook">Outlook</span>
            <span class="chip teams">Teams</span>
          {/if}
          <span class="chip engine" style="overflow:hidden;text-overflow:ellipsis;white-space:nowrap;">
            {brief.engine_used}
          </span>
        </div>
        <span style="white-space:nowrap;">
          {brief.filtered_noise} filtered
        </span>
      </div>

      <nav class="tabs" aria-label="Brief sections">
        <button
          class={["tab-btn", { active: activeTab === "brief" }]}
          onclick={() => (activeTab = "brief")}
        >
          Brief
        </button>
        <button
          class={["tab-btn", { active: activeTab === "attention" }]}
          onclick={() => (activeTab = "attention")}
        >
          Attention
          {#if attentionCount > 0}
            <span class="badge">{attentionCount}</span>
          {/if}
        </button>
        <button
          class={["tab-btn", { active: activeTab === "key_points" }]}
          onclick={() => (activeTab = "key_points")}
        >
          Key Points
        </button>
        <button
          class={["tab-btn", { active: activeTab === "sources" }]}
          onclick={() => (activeTab = "sources")}
        >
          Sources
        </button>
      </nav>
    {/if}

    <div class="hud-body">
      {#if settingsOpen}
        <div class="view-panel">
          <SettingsDrawer
            {settings}
            onUpdateSettings={handleUpdateSettings}
            onOpacityPreview={applyOpacity}
            onClose={() => (settingsOpen = false)}
            onCacheCleared={() => loadBrief(true)}
          />
        </div>
      {:else if loading && !brief}
        <div class="empty-state">Scanning missed messages…</div>
      {:else if errorMsg}
        <div class="brief-card critical">
          <div class="card-title">Could not refresh brief</div>
          <p class="card-summary">{errorMsg}</p>
          <div class="action-btns">
            <button class="ghost-btn primary" onclick={() => loadBrief(true)}>
              Retry
            </button>
            <button class="ghost-btn" onclick={() => (settingsOpen = true)}>
              Open Settings
            </button>
          </div>
        </div>
      {:else if brief}
        {#key activeTab}
          <div class="view-panel">
            <BriefView
              {brief}
              {activeTab}
              onTabChange={(tab) => (activeTab = tab)}
              onToggleDismiss={handleToggleDismiss}
            />
          </div>
        {/key}
      {/if}
    </div>

    {#if !settingsOpen}
      <QuickAskBar />
    {/if}
  </main>
{/if}
