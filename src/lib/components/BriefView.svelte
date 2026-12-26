<script lang="ts">
  import type { BriefItem, CatchupBrief, SourceItem } from "../types";
  import { openExternalUrl } from "../api";
  import { formatCount, formatTimestamp } from "../format";

  let {
    brief,
    activeTab,
    onTabChange,
    onToggleDismiss,
  }: {
    brief: CatchupBrief;
    activeTab: "brief" | "attention" | "key_points" | "sources";
    onTabChange: (tab: "brief" | "attention" | "key_points" | "sources") => void;
    onToggleDismiss: (id: string, next: boolean) => void;
  } = $props();

  let sourceFilter = $state<"all" | "outlook" | "teams">("all");

  let activeAttention = $derived(
    brief.attention.filter((item) => !item.dismissed)
  );
  let filteredSources = $derived(
    brief.sources.filter((item) =>
      sourceFilter === "all" ? true : item.source === sourceFilter
    )
  );

  function sourceLabel(s: "outlook" | "teams"): string {
    return s === "outlook" ? "Outlook" : "Teams";
  }

  function renderTagClass(tag: string): string {
    const t = tag.toLowerCase();
    if (t.includes("block") || t.includes("urgent") || t.includes("crit")) {
      return "blocker";
    }
    if (t.includes("dead") || t.includes("approv") || t.includes("due")) {
      return "deadline";
    }
    return "";
  }
</script>

{#snippet briefCard(item: BriefItem)}
  <article
    class={[
      "brief-card",
      {
        critical: item.priority === "critical" && !item.dismissed,
        high: item.priority === "high" && !item.dismissed,
        dismissed: item.dismissed,
      },
    ]}
  >
    <div class="card-top">
      <div class="card-meta">
        <span class="chip {item.source}">{sourceLabel(item.source)}</span>
        <span class="truncate">{item.sender} · {formatTimestamp(item.timestamp)}</span>
      </div>
    </div>

    <div class="card-title">{item.title}</div>
    <p class="card-summary">{item.summary}</p>

    <div class="card-actions">
      <div class="tag-row">
        {#each item.tags as tag}
          <span class="mini-tag {renderTagClass(tag)}">{tag}</span>
        {/each}
      </div>
      <div class="action-btns">
        <button
          class="ghost-btn"
          onclick={() => onToggleDismiss(item.id, !item.dismissed)}
        >
          {item.dismissed ? "Restore" : "Done"}
        </button>
        {#if item.url}
          <button
            class="ghost-btn primary"
            onclick={() => openExternalUrl(item.url)}
          >
            Open ↗
          </button>
        {/if}
      </div>
    </div>
  </article>
{/snippet}

{#snippet sourceCard(item: SourceItem)}
  <article
    class={[
      "brief-card",
      {
        critical: item.priority === "critical" && !item.dismissed,
        high: item.priority === "high" && !item.dismissed,
        dismissed: item.dismissed,
      },
    ]}
  >
    <div class="card-top">
      <div class="card-meta">
        <span class="chip {item.source}">{sourceLabel(item.source)}</span>
        <span class="truncate">{item.channel_or_folder}</span>
      </div>
      <span style="font-size:10px;color:var(--text-muted);flex-shrink:0;">
        {formatTimestamp(item.timestamp)}
      </span>
    </div>
    <div class="card-title">{item.title}</div>
    <p class="card-summary">{item.sender}: {item.preview}</p>
    <div class="card-actions">
      <div class="tag-row">
        <span class="mini-tag">Score {item.score}</span>
        {#each item.tags.slice(0, 2) as tag}
          <span class="mini-tag {renderTagClass(tag)}">{tag}</span>
        {/each}
      </div>
      <div class="action-btns">
        {#if item.url}
          <button
            class="ghost-btn primary"
            onclick={() => openExternalUrl(item.url)}
          >
            Open ↗
          </button>
        {/if}
      </div>
    </div>
  </article>
{/snippet}

{#if activeTab === "brief"}
  <div class="headline-card">
    <div class="headline-label">What You Missed</div>
    <p class="headline-text">{brief.headline}</p>
  </div>

  <div class="metrics-row">
    <button class="metric-box" onclick={() => onTabChange("attention")}>
      <div class="metric-num danger">{activeAttention.length}</div>
      <div class="metric-label">Needs Attention</div>
    </button>
    <button class="metric-box" onclick={() => onTabChange("key_points")}>
      <div class="metric-num accent">{brief.key_points.length}</div>
      <div class="metric-label">Key Points</div>
    </button>
    <button class="metric-box" onclick={() => onTabChange("sources")}>
      <div class="metric-num">{brief.total_scanned}</div>
      <div class="metric-label">Scanned</div>
    </button>
  </div>

  {#if activeAttention.length > 0}
    <div class="section-label">
      <span>Top Priorities</span>
      <button class="ghost-btn" onclick={() => onTabChange("attention")}>
        View all
      </button>
    </div>
    {#each activeAttention.slice(0, 3) as item (item.id)}
      {@render briefCard(item)}
    {/each}
  {:else}
    <div class="empty-state">All {formatCount(brief.attention.length, "urgent item")} handled. You're caught up.</div>
  {/if}

  {#if brief.key_points.length > 0}
    <div class="section-label">
      <span>Key Points & Decisions</span>
    </div>
    {#each brief.key_points.slice(0, 2) as item (item.id)}
      {@render briefCard(item)}
    {/each}
  {/if}
{:else if activeTab === "attention"}
  {#if brief.attention.length === 0}
    <div class="empty-state">No blockers or urgent mentions detected.</div>
  {:else}
    {#each brief.attention as item (item.id)}
      {@render briefCard(item)}
    {/each}
  {/if}
{:else if activeTab === "key_points"}
  {#if brief.key_points.length === 0}
    <div class="empty-state">No notable key points or decisions yet.</div>
  {:else}
    {#each brief.key_points as item (item.id)}
      {@render briefCard(item)}
    {/each}
  {/if}
{:else}
  <div style="display:flex;gap:4px;margin-bottom:2px;">
    {#each ["all", "outlook", "teams"] as filter}
      <button
        class={["ghost-btn", { primary: sourceFilter === filter }]}
        onclick={() => (sourceFilter = filter as "all" | "outlook" | "teams")}
      >
        {filter === "all"
          ? `All (${brief.sources.length})`
          : filter === "outlook"
            ? "Outlook"
            : "Teams"}
      </button>
    {/each}
  </div>
  {#if filteredSources.length === 0}
    <div class="empty-state">No messages match this filter.</div>
  {:else}
    {#each filteredSources as item (item.id)}
      {@render sourceCard(item)}
    {/each}
  {/if}
{/if}
