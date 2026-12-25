<script lang="ts">
  import { api, message, type ProPage } from "$lib/api";
  import { isOld, num, proDate, proInput } from "$lib/labels";
  import Button from "$lib/components/Button.svelte";
  import Icon from "$lib/components/Icon.svelte";
  import PageHeader from "$lib/components/PageHeader.svelte";
  import Panel from "$lib/components/Panel.svelte";
  import ProPlayer from "$lib/components/ProPlayer.svelte";

  const PAGE = 50;
  /** Well-known players, as listed in the data (a shortcut for the search, nothing more). */
  const QUICK = ["Atomic", "Firstkiller", "Vatira", "Kaydop", "GarrettG", "Daniel", "BeastMode", "Rw9", "Seikoo", "Extra"];

  let query = $state("");
  let input = $state<"all" | "controller" | "keyboard">("all");
  let onlyDeadzone = $state(false);
  let offset = $state(0);
  let page = $state<ProPage | null>(null);
  let error = $state<string | null>(null);
  let selected = $state<string | null>(null);

  // Typing waits a moment before asking; a new filter goes back to the first page.
  let wanted = $state("");
  $effect(() => {
    const q = query;
    const t = setTimeout(() => {
      wanted = q;
      offset = 0;
    }, 200);
    return () => clearTimeout(t);
  });

  $effect(() => {
    const [q, i, d, o] = [wanted, input, onlyDeadzone, offset];
    let stale = false;
    api.prosList(q, i === "all" ? null : i, d, o, PAGE).then(
      (p) => {
        if (stale) return;
        page = p;
        error = null;
      },
      (e) => {
        if (!stale) error = message(e);
      },
    );
    return () => (stale = true);
  });

  const from = $derived(page && page.total ? offset + 1 : 0);
  const to = $derived(page ? offset + page.rows.length : 0);
  const filtered = $derived(page !== null && page.total !== page.all);
</script>

{#if selected}
  <ProPlayer id={selected} onback={() => (selected = null)} />
{:else}
  <PageHeader
    title="Pro presets"
    lead={`${page ? page.all.toLocaleString("en-US") : "..."} players from Liquipedia. Settings change often: each row shows the date its camera was set.`}
  />

  <div class="filters">
    <label class="search">
      <Icon name="search" size={16} />
      <input bind:value={query} placeholder="Player or team" maxlength="60" autocomplete="off" aria-label="Search players" />
    </label>
    <div class="seg" role="group" aria-label="Input">
      {#each [["all", "All inputs"], ["controller", "Controller"], ["keyboard", "Keyboard & mouse"]] as const as [v, label] (v)}
        <button class={{ on: input === v }} onclick={() => ((input = v), (offset = 0))}>{label}</button>
      {/each}
    </div>
    <div class="seg">
      <button class={{ on: onlyDeadzone }} aria-pressed={onlyDeadzone} onclick={() => ((onlyDeadzone = !onlyDeadzone), (offset = 0))}>Has deadzone</button>
    </div>
    <span class="grow"></span>
    <span class="dim">Sorted by name</span>
  </div>

  <div class="quick" role="group" aria-label="Well-known players">
    <span class="faint">Well-known</span>
    {#each QUICK as name (name)}
      <button class={{ on: query === name }} onclick={() => (query = query === name ? "" : name)}>{name}</button>
    {/each}
  </div>

  <Panel flush>
    {#if error}
      <p class="error">{error}</p>
    {:else if !page}
      <p class="empty faint">Loading</p>
    {:else if page.rows.length === 0}
      <p class="empty faint">No player matches{filtered ? " these filters" : ""}.</p>
    {:else}
      <div class="scroll"><table>
        <thead>
          <tr>
            <th>Player</th><th>Team</th><th>Plays on</th>
            <th class="num">FOV</th><th class="num">Distance</th><th class="num">Height</th><th class="num">Angle</th>
            <th class="num">Stiffness</th><th class="num">Swivel</th><th class="num">Transition</th><th class="num">Camera set</th>
          </tr>
        </thead>
        <tbody>
          {#each page.rows as r (r.id)}
            <tr tabindex="0" onclick={() => (selected = r.id)} onkeydown={(e) => e.key === "Enter" && (selected = r.id)}>
              <td class="p">{r.id}</td>
              <td class={r.team ? "dim" : "faint"}>{r.team ?? "No team listed"}</td>
              <td class={r.input ? "dim" : "faint"}>{proInput(r.input)}</td>
              <td class="num">{num(r.camera.fov)}</td>
              <td class="num">{num(r.camera.distance)}</td>
              <td class="num">{num(r.camera.height)}</td>
              <td class="num">{num(r.camera.angle)}</td>
              <td class="num">{num(r.camera.stiffness, 2)}</td>
              <td class="num">{num(r.camera.swivel_speed, 2)}</td>
              <td class="num">{num(r.camera.transition_speed, 2)}</td>
              <td class={["num", isOld(r.camera_date) ? "dim" : "faint"]}>
                {proDate(r.camera_date)}{#if isOld(r.camera_date)} <span class="faint">· old</span>{/if}
              </td>
            </tr>
          {/each}
        </tbody>
      </table></div>
      <div class="foot">
        <span>
          Showing {from.toLocaleString("en-US")} to {to.toLocaleString("en-US")} of {page.total.toLocaleString("en-US")}{filtered ? ` (filtered from ${page.all.toLocaleString("en-US")})` : ""}
        </span>
        <span class="nav">
          <Button disabled={offset === 0} onclick={() => (offset = Math.max(0, offset - PAGE))}>Previous</Button>
          <Button disabled={!page || offset + PAGE >= page.total} onclick={() => (offset += PAGE)}>Next {PAGE}</Button>
        </span>
      </div>
    {/if}
  </Panel>

  <p class="credit">
    Player settings from Liquipedia, licensed CC BY-SA 3.0. Each section keeps its date and source; each player keeps the page revision it was read from. Click a row to open the player.
  </p>
{/if}

<style>
  .filters {
    display: flex;
    align-items: center;
    gap: 12px;
  }
  .quick {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
    margin: 12px 0 16px;
    font-size: var(--fs-sm);
  }
  .quick button {
    height: 28px;
    padding: 0 12px;
    font: 500 var(--fs-sm) / 1 var(--font-body);
    color: var(--text-dim);
    background: none;
    border: 1px solid var(--line);
    border-radius: var(--radius);
    cursor: pointer;
  }
  .quick button:hover {
    color: var(--text);
    border-color: var(--line-strong);
  }
  .quick button.on {
    color: var(--text);
    background: var(--panel-raised);
    border-color: var(--line-strong);
  }
  .quick button:focus-visible {
    outline: 1px solid var(--text-dim);
    outline-offset: 2px;
  }
  .grow {
    flex: 1;
  }
  .filters > span.dim {
    white-space: nowrap;
  }
  .search {
    display: flex;
    align-items: center;
    gap: 8px;
    width: 300px;
    height: 34px;
    padding: 0 12px;
    color: var(--text-dim);
    background: var(--panel-raised);
    border: 1px solid var(--line);
    border-radius: var(--radius);
  }
  .search:focus-within {
    border-color: var(--line-strong);
  }
  .search input {
    flex: 1;
    min-width: 0;
    font: inherit;
    color: var(--text);
    background: none;
    border: 0;
    outline: 0;
  }
  .seg {
    display: inline-flex;
    border: 1px solid var(--line);
    border-radius: var(--radius);
  }
  .seg button {
    height: 32px;
    padding: 0 12px;
    font: 500 var(--fs-sm) / 1 var(--font-body);
    color: var(--text-dim);
    background: none;
    border: 0;
    border-right: 1px solid var(--line);
    white-space: nowrap;
    cursor: pointer;
  }
  .seg button:last-child {
    border-right: 0;
  }
  .seg button:hover {
    color: var(--text);
  }
  .seg button.on {
    color: var(--text);
    background: var(--panel-raised);
    box-shadow: inset 0 -2px 0 var(--text-dim);
  }
  .scroll {
    overflow-x: auto;
  }
  table {
    width: 100%;
    border-collapse: collapse;
  }
  th {
    padding: 10px 12px;
    text-align: left;
    font: 600 var(--fs-xs) / 1 var(--font-display);
    letter-spacing: 0.1em;
    text-transform: uppercase;
    color: var(--text-faint);
    border-bottom: 1px solid var(--line);
    white-space: nowrap;
  }
  td {
    height: 44px;
    padding: 0 12px;
    border-bottom: 1px solid var(--line-soft);
    white-space: nowrap;
  }
  td.p {
    max-width: 180px;
    overflow: hidden;
    text-overflow: ellipsis;
    font-weight: 600;
  }
  tbody tr {
    cursor: pointer;
  }
  tbody tr:hover td,
  tbody tr:focus-visible td {
    background: var(--panel-raised);
  }
  tbody tr:focus-visible {
    outline: 1px solid var(--line-strong);
    outline-offset: -1px;
  }
  .num {
    text-align: right;
    font-variant-numeric: tabular-nums;
  }
  td.num {
    font-weight: 500;
  }
  .foot {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 12px 16px;
    border-top: 1px solid var(--line);
    font-size: var(--fs-xs);
    color: var(--text-dim);
  }
  .nav {
    display: flex;
    gap: 8px;
  }
  .empty,
  .error {
    margin: 0;
    padding: 24px 16px;
  }
  .error {
    color: var(--danger);
  }
  .dim {
    color: var(--text-dim);
  }
  .faint {
    color: var(--text-faint);
  }
  .credit {
    margin: 0;
    font-size: var(--fs-xs);
    color: var(--text-faint);
  }
</style>
