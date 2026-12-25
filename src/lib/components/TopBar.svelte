<script lang="ts">
  import { accounts } from "$lib/app.svelte";
  import { game, type GameState } from "$lib/game.svelte";

  let { title }: { title: string } = $props();

  const labels: Record<GameState, [string, string]> = {
    closed: ["Game closed", "safe to apply"],
    running: ["Game running", "close it to apply"],
    unknown: ["Game state unknown", "writing disabled"],
  };
  const [state, hint] = $derived(labels[game.state]);
</script>

<header>
  <span class="title">{title}</span>
  <span class="spacer"></span>
  <span class="status" role="status">
    <span class="dot {game.state}"></span><b>{state}</b><span>{hint}</span>
  </span>
  <span class="sep"></span>
  <span class="status">
    Account
    {#if accounts.current}<b>{accounts.label(accounts.current)}</b>
    {:else}<b class="dim">{game.state === "closed" ? (accounts.loaded ? "none usable" : "reading") : "not read"}</b>{/if}
  </span>
</header>

<style>
  header {
    display: flex;
    align-items: center;
    gap: 24px;
    padding: 0 24px;
    background: var(--bg);
    border-bottom: 1px solid var(--line);
  }
  .title {
    font: 600 var(--fs-md) / 1 var(--font-display);
    letter-spacing: 0.05em;
    text-transform: uppercase;
    color: var(--text-dim);
  }
  .spacer {
    flex: 1;
  }
  .status {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: var(--fs-xs);
    color: var(--text-dim);
  }
  b {
    font-weight: 500;
    color: var(--text);
  }
  b.dim {
    color: var(--text-dim);
  }
  .dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
  }
  .dot.closed {
    background: var(--ok);
  }
  .dot.running {
    background: var(--danger);
  }
  .dot.unknown {
    background: var(--warn);
  }
  .sep {
    width: 1px;
    height: 20px;
    background: var(--line);
  }
</style>
