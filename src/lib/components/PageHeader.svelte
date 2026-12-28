<script lang="ts">
  import type { Snippet } from "svelte";
  import { page } from "$app/state";
  import { partFor } from "$lib/pieces";
  import SnakePiece from "./SnakePiece.svelte";

  let { title, lead, actions, snake = true }: { title: string; lead?: string; actions?: Snippet; snake?: boolean } = $props();
  const part = $derived(partFor(page.url.pathname, 2));
</script>

<header>
  {#if snake}<div class="snake"><SnakePiece x={part.x} y={part.y} w={420} h={110} zoom={0.5} fade="left" /></div>{/if}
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
    top: -20px;
    right: -28px;
    overflow: hidden;
    opacity: 0.45;
    pointer-events: none;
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
