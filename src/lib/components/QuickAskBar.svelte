<script lang="ts">
  import { askFollowUp } from "../api";
  import type { AskResult } from "../types";

  let question = $state("");
  let asking = $state(false);
  let result = $state<AskResult | null>(null);
  let errorMsg = $state<string | null>(null);

  async function onSubmit(e: SubmitEvent) {
    e.preventDefault();
    const q = question.trim();
    if (!q || asking) return;
    asking = true;
    errorMsg = null;
    try {
      result = await askFollowUp(q);
    } catch (err) {
      errorMsg = String(err);
    } finally {
      asking = false;
    }
  }
</script>

<div class="ask-bar">
  {#if result}
    <div class="ask-answer">
      <div class="ask-answer-head">
        <span>{result.engine_used}</span>
        <button class="ghost-btn" onclick={() => (result = null)}>Clear</button>
      </div>
      <div>{result.answer}</div>
    </div>
  {/if}
  {#if errorMsg}
    <div class="ask-answer" style="border-color:rgba(255,107,107,0.4);color:#ffc2c2;">
      {errorMsg}
    </div>
  {/if}
  <form class="ask-form" onsubmit={onSubmit}>
    <input
      class="text-input"
      type="text"
      bind:value={question}
      placeholder="Ask about what you missed… (e.g. launch date, blockers)"
    />
    <button
      class="ghost-btn primary"
      type="submit"
      disabled={asking || !question.trim()}
      style="padding:7px 11px;white-space:nowrap;"
    >
      {asking ? "…" : "Ask"}
    </button>
  </form>
</div>
