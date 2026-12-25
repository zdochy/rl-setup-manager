<script lang="ts">
  import type { Snippet } from "svelte";

  let {
    title,
    lead,
    onclose,
    busy = false,
    children,
    footer,
  }: { title: string; lead?: string; onclose: () => void; busy?: boolean; children: Snippet; footer: Snippet } = $props();

  function keydown(e: KeyboardEvent) {
    if (e.key === "Escape" && !busy) onclose();
  }
</script>

<svelte:window onkeydown={keydown} />

<div class="scrim">
  <div class="dialog" role="dialog" aria-modal="true" aria-labelledby="dialog-title">
    <div class="head">
      <h2 id="dialog-title">{title}</h2>
      {#if lead}<p>{lead}</p>{/if}
    </div>
    <div class="body">{@render children()}</div>
    <div class="foot">{@render footer()}</div>
  </div>
</div>

<style>
  .scrim {
    position: fixed;
    inset: 0;
    z-index: 10;
    display: grid;
    place-items: center;
    background: var(--scrim);
  }
  .dialog {
    display: flex;
    flex-direction: column;
    width: 560px;
    max-width: calc(100vw - 48px);
    max-height: 88vh;
    background: var(--panel);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius);
    box-shadow: var(--shadow-pop);
  }
  .head {
    padding: 20px 24px 12px;
  }
  h2 {
    margin: 0;
    font: 600 var(--fs-lg) / 1.1 var(--font-display);
    letter-spacing: 0.04em;
    text-transform: uppercase;
  }
  p {
    margin: 6px 0 0;
    color: var(--text-dim);
  }
  .body {
    padding: 0 24px;
    overflow-y: auto;
    min-height: 0;
  }
  .foot {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 16px 24px 20px;
    margin-top: 12px;
    border-top: 1px solid var(--line);
  }
</style>
