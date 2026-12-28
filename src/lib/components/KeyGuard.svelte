<script lang="ts" module>
  import type { DiffRow } from "#lib/api.ts";

  const EMPTY = new Set(["default", "(default)", "unbound"]);

  /** Bindings the player set that this change would replace (a default or empty slot loses nothing). */
  export function keysAtRisk(rows: DiffRow[] | null | undefined): DiffRow[] {
    return (rows ?? []).filter((r) => r.id.endsWith("Bindings") && !EMPTY.has(r.current.trim().toLowerCase()));
  }
</script>

<script lang="ts">
  import { shown } from "#lib/labels.ts";

  let {
    rows,
    ack = $bindable(false),
    whole = false,
  }: { rows: DiffRow[] | null | undefined; ack?: boolean; whole?: boolean } = $props();

  const risky = $derived(keysAtRisk(rows));
</script>

{#if risky.length || whole}
  <div class="guard" role="alert">
    {#if risky.length}
      <p class="head">{risky.length} {risky.length === 1 ? "key or button you set is" : "keys or buttons you set are"} replaced</p>
      <ul>
        {#each risky.slice(0, 6) as r (r.id + (r.label ?? ""))}
          <li>{r.label ?? r.id}: <span class="old">{shown(r.current)}</span> becomes <b>{shown(r.new)}</b></li>
        {/each}
        {#if risky.length > 6}<li class="more">and {risky.length - 6} more in the list below</li>{/if}
      </ul>
      <p class="dim">If your pad app sends keyboard keys (a macro or a mapped button), those keys may stop working in the game.</p>
    {/if}
    {#if whole}
      <p class="dim">A restore puts the whole save file back, not only the settings listed. Anything the game saved since this backup is rolled back too.</p>
    {/if}
    <label>
      <input type="checkbox" bind:checked={ack} />
      I checked this
    </label>
  </div>
{/if}

<style>
  .guard {
    display: grid;
    gap: 8px;
    padding: 12px 16px;
    margin-bottom: 16px;
    border: 1px solid var(--line-strong);
    border-radius: var(--radius);
    background: var(--panel-raised);
    font-size: var(--fs-sm);
  }
  p,
  ul {
    margin: 0;
  }
  ul {
    padding-left: 16px;
    color: var(--text-dim);
  }
  .head {
    font-weight: 600;
    color: var(--text);
  }
  .dim,
  .more,
  .old {
    color: var(--text-dim);
  }
  b {
    color: var(--accent);
    font-weight: 600;
  }
  label {
    display: flex;
    gap: 8px;
    align-items: center;
    cursor: pointer;
  }
</style>
