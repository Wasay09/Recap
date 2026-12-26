<script lang="ts">
  let {
    awayLabel,
    alwaysOnTop,
    loading,
    settingsOpen,
    onRefresh,
    onTogglePin,
    onToggleSettings,
    onMinimizeToPill,
    onCloseToTray,
  }: {
    awayLabel: string;
    alwaysOnTop: boolean;
    loading: boolean;
    settingsOpen: boolean;
    onRefresh: () => void;
    onTogglePin: () => void;
    onToggleSettings: () => void;
    onMinimizeToPill: () => void;
    onCloseToTray: () => void;
  } = $props();
</script>

<header class="hud-header" data-tauri-drag-region>
  <div class="brand-group" data-tauri-drag-region>
    <span class="pulse-dot" data-tauri-drag-region></span>
    <span class="brand-title" data-tauri-drag-region>PulseBrief</span>
    {#if awayLabel}
      <span class="away-pill" data-tauri-drag-region>{awayLabel}</span>
    {/if}
  </div>

  <div class="header-controls">
    <button
      class="icon-btn"
      title="Refresh catch-up brief"
      onclick={onRefresh}
      disabled={loading}
      aria-label="Refresh"
    >
      <svg
        class={{ spin: loading }}
        width="13"
        height="13"
        viewBox="0 0 24 24"
        fill="none"
        stroke="currentColor"
        stroke-width="2"
        stroke-linecap="round"
        stroke-linejoin="round"
      >
        <path d="M21 12a9 9 0 1 1-2.64-6.36" />
        <path d="M21 3v6h-6" />
      </svg>
    </button>

    <button
      class={["icon-btn", { active: alwaysOnTop }]}
      title={alwaysOnTop ? "Pinned always on top" : "Pin always on top"}
      onclick={onTogglePin}
      aria-label="Toggle always on top"
    >
      <svg
        width="13"
        height="13"
        viewBox="0 0 24 24"
        fill={alwaysOnTop ? "currentColor" : "none"}
        stroke="currentColor"
        stroke-width="1.9"
        stroke-linecap="round"
        stroke-linejoin="round"
      >
        <path d="M12 17v5" />
        <path
          d="M9 10.76a2 2 0 0 1-1.11 1.79l-1.78.9A2 2 0 0 0 5 15.24V16a1 1 0 0 0 1 1h12a1 1 0 0 0 1-1v-.76a2 2 0 0 0-1.11-1.79l-1.78-.9A2 2 0 0 1 15 10.76V7a1 1 0 0 1 1-1 1 1 0 0 0 0-2H8a1 1 0 0 0 0 2 1 1 0 0 1 1 1z"
        />
      </svg>
    </button>

    <button
      class={["icon-btn", { active: settingsOpen }]}
      title="Settings"
      onclick={onToggleSettings}
      aria-label="Settings"
    >
      <svg
        width="13"
        height="13"
        viewBox="0 0 24 24"
        fill="none"
        stroke="currentColor"
        stroke-width="1.9"
        stroke-linecap="round"
        stroke-linejoin="round"
      >
        <circle cx="12" cy="12" r="3" />
        <path
          d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 0 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 0 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 0 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 0 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 0 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 0 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 0 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9c.26.6.85 1 1.51 1H21a2 2 0 0 1 0 4h-.09c-.66 0-1.25.4-1.51 1z"
        />
      </svg>
    </button>

    <!-- Browser-style Minimize button -> collapses into floating pill -->
    <button
      class="icon-btn"
      title="Minimize to floating pill"
      onclick={onMinimizeToPill}
      aria-label="Minimize to floating pill"
    >
      <svg
        width="13"
        height="13"
        viewBox="0 0 24 24"
        fill="none"
        stroke="currentColor"
        stroke-width="2.2"
        stroke-linecap="round"
      >
        <path d="M5 12h14" />
      </svg>
    </button>

    <button
      class="icon-btn close-btn"
      title="Hide to menu bar / tray (Cmd+Shift+Space to reopen)"
      onclick={onCloseToTray}
      aria-label="Hide to tray"
    >
      <svg
        width="13"
        height="13"
        viewBox="0 0 24 24"
        fill="none"
        stroke="currentColor"
        stroke-width="2.1"
        stroke-linecap="round"
      >
        <path d="M18 6 6 18M6 6l12 12" />
      </svg>
    </button>
  </div>
</header>
