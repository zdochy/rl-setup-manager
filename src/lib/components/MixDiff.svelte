<script lang="ts">
  import type { CategoryInfo, MixGroup } from "$lib/api";
  import { labelOf, shown } from "$lib/labels";

  let { groups, categories }: { groups: MixGroup[]; categories: CategoryInfo[] } = $props();
  const name = (id: string) => categories.find((c) => c.id === id)?.label ?? id;
  function age(g: MixGroup): string {
    const when = g.saved
      ? new Date(g.saved * 1000).toLocaleDateString("en-GB", { day: "numeric", month: "short" })
      : "";
    return `${name(g.category)} comes from ${g.name}${when ? `, saved ${when}` : ""}, before your last game save. Check it still has your latest settings.`;
  }
</script>

<table>
  <thead><tr><th>Setting</th><th class="num">Now</th><th class="num">After</th></tr></thead>
  <tbody>
    {#each groups as g (g.category)}
      <tr class="group">
        <td colspan="3">{name(g.category)}<span>from {g.name}{g.rows.length ? "" : " · already matches"}</span></td>
      </tr>
      {#if g.older_than_game}
        <tr class="note"><td colspan="3">{age(g)}</td></tr>
      {/if}
      {#each g.rows as r (r.id + (r.label ?? ""))}
        <tr>
          <td>{r.label ?? labelOf(r.id).name}</td>
          <td class={["num", "old", { faint: r.current === "(default)" }]} title={shown(r.current)}>{shown(r.current)}</td>
          <td class="num new" title={shown(r.new)}>{shown(r.new)}</td>
        </tr>
      {/each}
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
  .group td {
    padding-top: 6px;
    font: 600 var(--fs-xs) / 1 var(--font-display);
    letter-spacing: 0.1em;
    text-transform: uppercase;
    color: var(--text-dim);
    border-bottom: 1px solid var(--line);
  }
  .group span {
    margin-left: 8px;
    font: 400 var(--fs-xs) var(--font-body);
    letter-spacing: 0;
    text-transform: none;
    color: var(--text-faint);
  }
  .note td {
    height: auto;
    padding: 8px 0;
    font-size: var(--fs-xs);
    color: var(--text-dim);
  }
  .num {
    max-width: 200px;
    padding-left: 16px;
    overflow: hidden;
    text-align: right;
    text-overflow: ellipsis;
    white-space: nowrap;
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
