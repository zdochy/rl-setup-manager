<script lang="ts">
  import { activityLabel } from "$lib/accounts";
  import { accounts } from "$lib/app.svelte";
</script>

<section>
  <h2>Which account do you play on?</h2>
  <p class="dim">
    We found {accounts.recent.length} account{accounts.recent.length === 1 ? "" : "s"} you can use. Nothing is shown or changed
    until you choose one.
  </p>
  <div class="list">
    {#each accounts.recent as a (a.account)}
      <button onclick={() => accounts.choose(a.account)}>
        <b>{accounts.label(a)}</b>
        <span>{activityLabel(a.last_modified)}{a.camera ? ` · ${a.camera}` : ""}</span>
      </button>
    {/each}
  </div>
  <p class="xs dim">Most recent first. Your choice is remembered on this PC.</p>
</section>

<style>
  section {
    max-width: 560px;
    padding: 24px 0;
  }
  h2 {
    margin: 0 0 8px;
    font: 600 var(--fs-lg) / 1.1 var(--font-display);
    letter-spacing: 0.04em;
    text-transform: uppercase;
  }
  .dim {
    color: var(--text-dim);
  }
  .xs {
    font-size: var(--fs-xs);
  }
  .list {
    margin: 16px 0 8px;
    background: var(--panel);
    border: 1px solid var(--line);
    border-radius: var(--radius);
  }
  button {
    display: flex;
    gap: 8px;
    align-items: baseline;
    width: 100%;
    padding: 10px 12px;
    text-align: left;
    font: inherit;
    color: var(--text);
    background: transparent;
    border: 0;
    border-bottom: 1px solid var(--line-soft);
    cursor: pointer;
    transition: background 120ms ease-out;
  }
  button:last-child {
    border-bottom: 0;
  }
  button:hover {
    background: var(--panel-raised);
  }
  b {
    font-weight: 500;
  }
  span {
    font-size: var(--fs-xs);
    color: var(--text-dim);
  }
</style>
