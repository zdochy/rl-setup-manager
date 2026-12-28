<script lang="ts">
  import type { Snippet } from "svelte";

  let { title, lead, actions, snake = true }: { title: string; lead?: string; actions?: Snippet; snake?: boolean } = $props();
</script>

<header>
  {#if snake}<img class="snake" src="/snake/gold.svg" alt="" />{/if}
  <div class="text">
    <h1>{title}</h1>
    {#if lead}<p>{lead}</p>{/if}
  </div>
  {#if actions}<div class="actions">{@render actions()}</div>{/if}
</header>

<style>
  header {
    position: relative;
    display: flex;
    align-items: flex-end;
    justify-content: space-between;
    gap: 16px;
  }
  .snake {
    position: absolute;
    top: -34px;
    right: -28px;
    height: 150px;
    width: auto;
    opacity: 0.34;
    pointer-events: none;
    mask-image: linear-gradient(to right, transparent, black 28%);
  }
  .text,
  .actions {
    position: relative;
  }
  h1 {
    margin: 0;
    font: 600 var(--fs-xl) / 1.1 var(--font-display);
  }
  p {
    margin: 6px 0 0;
    color: var(--text-dim);
  }
  .actions {
    display: flex;
    gap: 12px;
  }
</style>
