<script lang="ts">
  import { activityLabel } from "#lib/accounts.ts";
  import { accounts } from "#lib/app.svelte.ts";

  const first = $derived(accounts.newer[0]);
</script>

{#if first}
  <p>
    {accounts.label(first)} was used more recently ({activityLabel(first.last_modified).toLowerCase()}).
    <button onclick={() => (accounts.menuOpen = true)}>Switch account</button>
    if that is the one you play on.
  </p>
{/if}

<style>
  p {
    margin: -8px 0 -4px;
    font-size: var(--fs-xs);
    color: var(--text-dim);
  }
  button {
    padding: 0;
    font: inherit;
    font-weight: 500;
    color: var(--text);
    background: none;
    border: 0;
    cursor: pointer;
    text-decoration: underline;
    text-underline-offset: 2px;
  }
</style>
