<script lang="ts">
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { isTauri } from "../api";
  import { formatCount } from "../format";

  let {
    attentionCount = 0,
    hasCritical = false,
    onExpand,
  }: {
    attentionCount: number;
    hasCritical: boolean;
    onExpand: () => void;
  } = $props();

  let startX = 0;
  let startY = 0;
  let startedDrag = false;
  let isDown = false;

  function onPointerDown(e: PointerEvent) {
    if (e.button !== 0) return;
    isDown = true;
    startedDrag = false;
    startX = e.screenX;
    startY = e.screenY;
  }

  async function onPointerMove(e: PointerEvent) {
    if (!isDown || startedDrag) return;
    const dist = Math.hypot(e.screenX - startX, e.screenY - startY);
    if (dist > 4) {
      startedDrag = true;
      isDown = false;
      if (isTauri()) {
        try {
          await getCurrentWindow().startDragging();
        } catch {
          // ignore if window manager blocks drag
        }
      }
    }
  }

  function onPointerUp() {
    if (isDown && !startedDrag) {
      onExpand();
    }
    isDown = false;
    startedDrag = false;
  }

  function onKeyDown(e: KeyboardEvent) {
    if (e.key === "Enter" || e.key === " ") {
      e.preventDefault();
      onExpand();
    }
  }
</script>

<div
  class="floating-pill"
  role="button"
  tabindex="0"
  aria-label={attentionCount > 0
    ? `Open PulseBrief, ${formatCount(attentionCount, "urgent item")}`
    : "Open PulseBrief, all caught up"}
  title="Click to open PulseBrief · Drag to move"
  onpointerdown={onPointerDown}
  onpointermove={onPointerMove}
  onpointerup={onPointerUp}
  onkeydown={onKeyDown}
>
  <div style="display:flex;align-items:center;gap:7px;min-width:0;">
    <span class={["pulse-dot", { urgent: hasCritical }]}></span>
    <span
      style="font-size:12px;font-weight:600;letter-spacing:-0.01em;white-space:nowrap;"
    >
      PulseBrief
    </span>
  </div>
  {#if attentionCount > 0}
    <span class="badge">{attentionCount}</span>
  {:else}
    <span class="badge teal">✓</span>
  {/if}
</div>
