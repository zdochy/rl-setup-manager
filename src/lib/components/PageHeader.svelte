<script lang="ts">
  import type { Snippet } from "svelte";

  let { title, lead, actions }: { title: string; lead?: string; actions?: Snippet } = $props();
</script>

<header>
  <div>
    <h1>{title}</h1>
    {#if lead}<p>{lead}</p>{/if}
  </div>
  {#if actions}<div class="actions">{@render actions()}</div>{/if}
</header>

<style>
  header {
    display: flex;
    align-items: flex-end;
    justify-content: space-between;
    gap: 16px;
  }
  h1 {
    margin: 0;
    font: 600 var(--fs-xl) / 1.1 var(--font-display);
    letter-spacing: 0.03em;
    text-transform: uppercase;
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
