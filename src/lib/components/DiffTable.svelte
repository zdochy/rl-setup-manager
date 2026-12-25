<script lang="ts">
  import type { DiffRow } from "$lib/api";
  import { labelOf, shown } from "$lib/labels";

  let { rows }: { rows: DiffRow[] } = $props();
</script>

<table>
  <thead><tr><th>Setting</th><th class="num">Now</th><th class="num">After</th></tr></thead>
  <tbody>
    {#each rows as r (r.id + (r.label ?? ""))}
      <tr>
        <td>{r.label ?? labelOf(r.id).name}<span class="cat">{labelOf(r.id).category}</span></td>
        <td class={["num", "old", { faint: r.current === "(default)" }]} title={shown(r.current)}>{shown(r.current)}</td>
        <td class="num new" title={shown(r.new)}>{shown(r.new)}</td>
      </tr>
    {/each}
  </tbody>
</table>

<style>
  table {
    width: 100%;
    border-collapse: collapse;
  }
  th {
    padding: 8px 0;
    text-align: left;
    font: 600 var(--fs-xs) / 1 var(--font-display);
    letter-spacing: 0.1em;
    text-transform: uppercase;
    color: var(--text-faint);
    border-bottom: 1px solid var(--line);
  }
  td {
    height: 36px;
    padding: 0;
    border-bottom: 1px solid var(--line-soft);
  }
  tr:last-child td {
    border-bottom: 0;
  }
  .num {
    max-width: 200px;
    padding-left: 16px;
    overflow: hidden;
    text-align: right;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .cat {
    margin-left: 8px;
    font-size: var(--fs-xs);
    color: var(--text-faint);
  }
  .old {
    color: var(--text-faint);
    text-decoration: line-through;
    text-decoration-color: var(--line-strong);
  }
  .new {
    color: var(--blue);
    font-weight: 600;
  }
</style>
