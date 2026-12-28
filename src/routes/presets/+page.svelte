<script lang="ts">
  import { untrack } from "svelte";
  import {
    api,
    message,
    type CategoryInfo,
    type DiffRow,
    type FieldView,
    type MixGroup,
    type PresetInfo,
  } from "#lib/api.ts";
  import { accounts } from "#lib/app.svelte.ts";
  import { game } from "#lib/game.svelte.ts";
  import { categoryIcon, labelOf, shown } from "#lib/labels.ts";
  import Button from "#lib/components/Button.svelte";
  import CategoryChips from "#lib/components/CategoryChips.svelte";
  import Icon from "#lib/components/Icon.svelte";
  import MixDiff from "#lib/components/MixDiff.svelte";
  import Select from "#lib/components/Select.svelte";
  import Dialog from "#lib/components/Dialog.svelte";
  import DiffTable from "#lib/components/DiffTable.svelte";
  import KeyGuard, { keysAtRisk } from "#lib/components/KeyGuard.svelte";
  import EmptyState from "#lib/components/EmptyState.svelte";
  import PageHeader from "#lib/components/PageHeader.svelte";
  import Panel from "#lib/components/Panel.svelte";

  let presets = $state<PresetInfo[] | null>(null);
  let listError = $state<string | null>(null);
  let current = $state<FieldView[]>([]);
  let currentError = $state<string | null>(null);

  let categories = $state<CategoryInfo[]>([]);
  let picks = $state<Record<string, string | null>>({});
  let saveCats = $state<string[]>([]);

  type MixReview = {
    groups: MixGroup[] | null;
    error: string | null;
    busy: boolean;
    done: { changed: number } | null;
  };
  let mixReview = $state<MixReview | null>(null);

  let naming = $state(false);
  let name = $state("");
  let saving = $state(false);
  let saveError = $state<string | null>(null);
  let saved = $state<{ file: string; path: string } | null>(null);

  type Review = {
    preset: PresetInfo;
    rows: DiffRow[] | null;
    error: string | null;
    busy: boolean;
    done: { changed: number; backup: string } | null;
  };
  let review = $state<Review | null>(null);
  let ack = $state(false);

  const account = $derived(accounts.selected);
  const closed = $derived(game.state === "closed");
  const stored = $derived(
    current.filter((f) => f.stored && !f.id.endsWith("Bindings")).map((f) => ({ ...labelOf(f.id), ...f })),
  );

  async function loadPresets() {
    try {
      presets = await api.presets();
      listError = null;
      // Forget picks whose preset file is gone or refused.
      for (const [c, f] of Object.entries(picks)) {
        if (f && !presets.some((p) => p.file === f && !p.problem)) picks[c] = null;
      }
    } catch (e) {
      listError = message(e);
    }
  }

  async function loadCurrent() {
    if (!account || !closed) return;
    try {
      current = await api.current(account);
      currentError = null;
    } catch (e) {
      currentError = message(e);
    }
  }

  $effect(() => {
    loadPresets();
    api
      .categories()
      .then((c) => {
        categories = c;
        saveCats = c.map((x) => x.id);
        picks = Object.fromEntries(c.map((x) => [x.id, picks[x.id] ?? null]));
      })
      .catch(() => {});
  });

  const picked = $derived(Object.values(picks).filter(Boolean).length);
  const mixChoices = $derived(categories.map((c) => ({ category: c.id, preset: picks[c.id] ?? null })));
  function sourcesFor(c: CategoryInfo) {
    const list = (presets ?? [])
      .filter((p) => !p.problem && p.categories.some((x) => x.category === c.id))
      .map((p) => ({
        value: p.file as string | null,
        label: p.name,
        hint: String(p.categories.find((x) => x.category === c.id)?.fields ?? ""),
      }));
    return [...list, { value: null, label: "Keep what's in the game" }];
  }
  function summary(c: CategoryInfo): string {
    const file = picks[c.id];
    if (!file) return "Stays as in the game";
    const p = presets?.find((x) => x.file === file);
    const n = p?.categories.find((x) => x.category === c.id)?.fields ?? 0;
    return `${n} settings from ${p?.name ?? file}`;
  }

  async function openMix() {
    ack = false;
    mixReview = { groups: null, error: null, busy: true, done: null };
    if (!closed) {
      mixReview.busy = false;
      return;
    }
    if (!account) {
      mixReview.error = "No usable account found.";
      mixReview.busy = false;
      return;
    }
    try {
      mixReview.groups = await api.previewMix(account, mixChoices);
    } catch (e) {
      mixReview.error = message(e);
    }
    mixReview.busy = false;
  }

  async function applyMix() {
    if (!mixReview || !account || mixReview.busy) return;
    mixReview.busy = true;
    mixReview.error = null;
    try {
      mixReview.done = await api.applyMix(account, mixChoices);
      loadCurrent();
    } catch (e) {
      mixReview.error = message(e);
    }
    mixReview.busy = false;
  }
  const groups = $derived(mixReview?.groups ?? null);
  const rows = $derived(review?.rows ?? null);
  const fieldsIn = (list: DiffRow[]) => new Set(list.map((r) => r.id)).size;
  const mixRows = $derived(mixReview?.groups?.flatMap((g) => g.rows) ?? []);
  const mixChanges = $derived(mixReview?.groups?.reduce((n, g) => n + g.rows.length, 0) ?? 0);
  $effect(() => {
    // Re-read when the account changes or the game closes.
    void account;
    void closed;
    loadCurrent();
  });

  async function save() {
    if (!account || !name.trim() || !saveCats.length) return;
    saving = true;
    saveError = null;
    saved = null;
    try {
      saved = await api.saveCurrent(
        account,
        name.trim(),
        saveCats.length === categories.length ? null : saveCats,
      );
      naming = false;
      name = "";
      await loadPresets();
    } catch (e) {
      saveError = message(e);
    } finally {
      saving = false;
    }
  }

  async function open(preset: PresetInfo) {
    ack = false;
    review = { preset, rows: null, error: null, busy: true, done: null };
    if (!closed) {
      review.busy = false;
      return;
    }
    if (!account) {
      review.error = "No usable account found.";
      review.busy = false;
      return;
    }
    try {
      review.rows = await api.preview(account, preset.file);
    } catch (e) {
      review.error = message(e);
    }
    review.busy = false;
  }

  async function apply() {
    if (!review || !account || review.busy) return;
    review.busy = true;
    review.error = null;
    try {
      review.done = await api.apply(account, review.preset.file);
      loadCurrent();
    } catch (e) {
      review.error = message(e);
    }
    review.busy = false;
  }

  // A preview opened while the game was running has nothing to show. Fill it in when the game closes.
  $effect(() => {
    if (!closed) return;
    const m = untrack(() => mixReview);
    if (m && !m.groups && !m.error && !m.busy && !m.done) openMix();
    const r = untrack(() => review);
    if (r && !r.rows && !r.error && !r.busy && !r.done) open(r.preset);
  });

  const blockedText = $derived(
    game.state === "running"
      ? "Rocket League is running. Close it, then apply."
      : game.state === "unknown"
        ? "Can't tell if the game is running. Restart the app, then try again."
        : !account
          ? "No usable account found."
          : "",
  );
</script>

<PageHeader title="My presets" lead="Files in Documents\RL Setup Manager\presets. Apply shows what will change first.">
  {#snippet actions()}
    <Button
      variant="primary"
      icon="plus"
      disabled={!account || !closed}
      title={closed ? "" : "Close Rocket League first"}
      onclick={() => {
        naming = true;
        saveError = null;
      }}>Save current settings</Button
    >
  {/snippet}
</PageHeader>

<div class="split">
  <Panel>
    {#if naming}
      <form
        class="save"
        onsubmit={(e) => {
          e.preventDefault();
          save();
        }}
      >
        <label for="preset-name">Name of the new preset</label>
        <!-- svelte-ignore a11y_autofocus -->
        <input id="preset-name" bind:value={name} maxlength="60" autocomplete="off" autofocus />
        <Button type="submit" disabled={saving || !name.trim() || !saveCats.length}>Save</Button>
        <Button variant="ghost" onclick={() => (naming = false)}>Cancel</Button>
      </form>
      <div class="pickcats">
        <span class="lead">Save these categories</span>
        {#each categories as c (c.id)}
          <label class={{ on: saveCats.includes(c.id) }}>
            <input type="checkbox" value={c.id} bind:group={saveCats} />
            <span class="box">{#if saveCats.includes(c.id)}<Icon name="check" size={12} />{/if}</span>
            {c.label}
          </label>
        {/each}
      </div>
      {#if saveError}<p class="error">{saveError}</p>{/if}
    {/if}

    {#if saved}<p class="saved">Saved to {saved.path}</p>{/if}

    {#if listError}
      <p class="error pad">{listError}</p>
    {:else if presets === null}
      <p class="pad faint">Loading</p>
    {:else if presets.length === 0}
      <EmptyState icon="presets" title="No presets yet">Save your current settings to make the first one.</EmptyState>
    {:else}
      <table>
        <thead><tr><th>Name</th><th>Contains</th><th class="num">Settings</th><th></th></tr></thead>
        <tbody>
          {#each presets as p (p.file)}
            <tr class={{ bad: p.problem, fresh: p.file === saved?.file }}>
              <td>
                <span class="name">{#if p.problem}<span class="dot"></span>{/if}<b>{p.problem ? p.file : p.name}</b></span>
                <div class="sub">{p.problem ? `Refused: ${p.problem} Nothing was changed.` : p.account ? `${p.file} · from ${accounts.namesOf([p.account])}` : p.file}</div>
              </td>
              <td>{#if !p.problem}<CategoryChips all={categories} held={p.categories} />{/if}</td>
              <td class="num dim">{p.problem ? "-" : p.fields}</td>
              <td class="act"><Button disabled={!!p.problem} onclick={() => open(p)}>Preview and apply</Button></td>
            </tr>
          {/each}
        </tbody>
      </table>
    {/if}
  </Panel>

  <div class="side">
  <Panel title="Mix and apply" icon="mix" flush>
    {#snippet aside()}Pick a source per category{/snippet}
    <div class="mix">
      {#each categories as c (c.id)}
        <div class={["mixrow", { keep: !picks[c.id] }]}>
          <Icon name={categoryIcon(c.id)} size={20} />
          <div class="what"><b>{c.label}</b><span>{summary(c)}</span></div>
          <Select label={`${c.label} source`} options={sourcesFor(c)} bind:value={picks[c.id]} />
        </div>
      {/each}
    </div>
    <div class="mixfoot">
      <span class="note"><Icon name="backup" size={16} />Nothing is written before you see what changes.</span>
      <Button variant="primary" disabled={!picked || !account || !closed} onclick={openMix}>
        Preview mix of {picked} {picked === 1 ? "category" : "categories"}
      </Button>
      {#if !closed}<span class="note">Close Rocket League first.</span>{/if}
    </div>
  </Panel>

  <Panel title="In your game now" icon="camera">
    {#snippet aside()}{current.length ? `${stored.length} stored` : ""}{/snippet}
    {#if !closed}
      <p class="faint">Close Rocket League to read your settings.</p>
    {:else if currentError}
      <p class="error">{currentError}</p>
    {:else if !current.length}
      <p class="faint">Loading</p>
    {:else}
      <div class="kv">
        {#each stored as f (f.id)}
          <span class="k" title={f.name}>{f.name}</span><span class="v" title={shown(f.value)}>{shown(f.value)}</span>
        {/each}
      </div>
      <p class="note">From the newest save file. Settings the game stores no value for are left out.</p>
    {/if}
  </Panel>
  </div>
</div>

{#if mixReview}
  <Dialog
    title="Apply this mix"
    lead={mixReview.done
      ? `${mixReview.done.changed} settings changed.`
      : groups
        ? mixChanges
          ? `${mixChanges} changes in ${groups.filter((g) => g.rows.length).length} of ${groups.length} categories. The other categories stay as they are.`
          : "Nothing to change: your game already matches this mix."
        : ""}
    onclose={() => (mixReview = null)}
    busy={mixReview.busy}
  >
    {#if mixReview.done}
      <p class="done">A backup was taken first. Undo it from Backups.</p>
    {:else if groups && mixChanges}
      <KeyGuard rows={mixRows} bind:ack />
      <MixDiff {groups} {categories} />
    {:else if mixReview.busy && !groups}
      <p class="faint">Reading your files</p>
    {:else if !closed && !groups}
      <p class="dim">Close Rocket League to see what will change.</p>
    {/if}
    {#if mixReview.error}<p class="error">{mixReview.error}</p>{/if}
    {#snippet footer()}
      {#if mixReview!.done}
        <span class="grow"></span>
        <Button variant="primary" onclick={() => (mixReview = null)}>Close</Button>
      {:else}
        <span class="note grow">
          {#if !closed || !account}<span class="dot {game.state}"></span>{blockedText}{:else}A backup is taken first. Undo it from Backups.{/if}
        </span>
        <Button onclick={() => (mixReview = null)}>Cancel</Button>
        <Button variant="primary" disabled={!closed || !account || !mixChanges || mixReview!.busy || (keysAtRisk(mixRows).length > 0 && !ack)} onclick={applyMix}>
          Apply {mixChanges} changes
        </Button>
      {/if}
    {/snippet}
  </Dialog>
{/if}

{#if review}
  <Dialog
    title={`Apply ${review.preset.name}`}
    lead={review.done
      ? `${review.done.changed} settings changed.`
      : rows
        ? rows.length
          ? `${rows.length} changes. The other ${Math.max(0, review.preset.fields - fieldsIn(rows))} settings in this preset already match your game.`
          : "Nothing to change: your game already matches this preset."
        : ""}
    onclose={() => (review = null)}
    busy={review.busy}
  >
    {#if review.done}
      <p class="done">A backup was taken first. Undo it from Backups.</p>
    {:else if rows && rows.length}
      <KeyGuard {rows} bind:ack />
      <DiffTable {rows} />
    {:else if review.busy && !rows}
      <p class="faint">Reading your files</p>
    {:else if !closed && !rows}
      <p class="dim">Close Rocket League to see what will change.</p>
    {/if}
    {#if review.error}<p class="error">{review.error}</p>{/if}
    {#snippet footer()}
      {#if review!.done}
        <span class="grow"></span>
        <Button variant="primary" onclick={() => (review = null)}>Close</Button>
      {:else}
        <span class="note grow">
          {#if !closed || !account}<span class="dot {game.state}"></span>{blockedText}{:else}A backup is taken first. Undo it from Backups.{/if}
        </span>
        <Button onclick={() => (review = null)}>Cancel</Button>
        <Button
          variant="primary"
          disabled={!closed || !account || !rows?.length || review!.busy || (keysAtRisk(rows).length > 0 && !ack)}
          onclick={apply}>Apply {rows?.length ?? 0} changes</Button
        >
      {/if}
    {/snippet}
  </Dialog>
{/if}

<style>
  .split {
    display: grid;
    grid-template-columns: minmax(0, 1fr) 460px;
    gap: 20px;
    align-items: start;
  }
  /* Below this width the table would not fit beside the mix panel. */
  @media (max-width: 1500px) {
    .split {
      grid-template-columns: minmax(0, 1fr);
    }
  }
  .split :global(section) {
    overflow: hidden;
  }
  table {
    width: 100%;
    border-collapse: collapse;
  }
  th {
    padding: 10px 16px;
    text-align: left;
    font: 600 var(--fs-xs) / 1 var(--font-display);
    color: var(--text-faint);
    border-bottom: 1px solid var(--line);
  }
  td {
    padding: 10px 16px;
    border-bottom: 1px solid var(--line-soft);
  }
  tr:last-child td {
    border-bottom: 0;
  }
  tr.fresh td {
    background: var(--panel-raised);
  }
  tr:hover td {
    background: var(--panel-raised);
  }
  .num {
    text-align: right;
    width: 90px;
  }
  .act {
    text-align: right;
    width: 1%;
  }
  .name {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .sub {
    margin-top: 2px;
    font-size: var(--fs-xs);
    color: var(--text-faint);
    white-space: normal;
  }
  .dim {
    color: var(--text-dim);
  }
  .faint {
    color: var(--text-faint);
  }
  tr.bad td {
    color: var(--text-dim);
  }
  .dot {
    width: 8px;
    height: 8px;
    flex: none;
    border-radius: 50%;
    background: var(--danger);
  }
  .dot.closed {
    background: var(--ok);
  }
  .dot.unknown {
    background: var(--warn);
  }
  .save {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 12px 16px;
    background: var(--panel-raised);
    border-bottom: 1px solid var(--line);
  }
  .save label {
    font-size: var(--fs-xs);
    color: var(--text-dim);
    white-space: nowrap;
  }
  input {
    flex: 1;
    min-width: 0;
    height: 34px;
    padding: 0 12px;
    font: inherit;
    color: var(--text);
    background: var(--panel-raised);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius);
  }
  input:focus-visible {
    outline: 1px solid var(--text-dim);
    outline-offset: 2px;
  }
  .error {
    margin: 0;
    padding: 8px 16px;
    font-size: var(--fs-xs);
    color: var(--danger);
  }
  .pad {
    padding: 16px;
  }
  .saved {
    overflow-wrap: anywhere;
    margin: 0;
    padding: 8px 16px;
    font-size: var(--fs-xs);
    color: var(--ok);
    border-bottom: 1px solid var(--line);
  }
  .kv {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    max-height: 460px;
    overflow-y: auto;
    padding-right: 12px;
  }
  .kv > span {
    display: flex;
    align-items: center;
    min-height: 34px;
    border-bottom: 1px solid var(--line-soft);
  }
  .kv > .k {
    display: block;
    line-height: 34px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: var(--text-dim);
  }
  .kv > .v {
    display: block;
    max-width: 170px;
    padding-left: 16px;
    font-weight: 500;
    line-height: 34px;
    text-align: right;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .note {
    display: flex;
    align-items: center;
    gap: 8px;
    margin: 12px 0 0;
    font-size: var(--fs-xs);
    color: var(--text-dim);
  }
  .grow {
    flex: 1;
    margin: 0;
  }
  .side {
    display: flex;
    flex-direction: column;
    gap: 20px;
    min-width: 0;
  }
  .mix {
    display: flex;
    flex-direction: column;
  }
  .mixrow {
    display: grid;
    grid-template-columns: 20px minmax(0, 1fr) auto;
    gap: 12px;
    align-items: center;
    padding: 12px 16px;
    border-bottom: 1px solid var(--line);
  }
  .mixrow.keep > :global(svg),
  .mixrow.keep b {
    color: var(--text-faint);
  }
  .what {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }
  .what span {
    overflow: hidden;
    font-size: var(--fs-xs);
    color: var(--text-dim);
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .mixfoot {
    display: flex;
    flex-direction: column;
    gap: 12px;
    padding: 16px;
  }
  .pickcats {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
    padding: 0 16px 12px;
    background: var(--panel-raised);
    border-bottom: 1px solid var(--line);
  }
  .pickcats .lead {
    margin-right: 4px;
    font-size: var(--fs-xs);
    color: var(--text-dim);
  }
  .pickcats label {
    display: flex;
    align-items: center;
    gap: 6px;
    height: 28px;
    padding: 0 10px 0 8px;
    font-size: var(--fs-xs);
    color: var(--text-faint);
    border: 1px solid var(--line);
    border-radius: var(--radius);
    cursor: pointer;
  }
  .pickcats label.on {
    color: var(--text);
    border-color: var(--line-strong);
  }
  .pickcats label:has(input:focus-visible) {
    outline: 1px solid var(--text-dim);
    outline-offset: 2px;
  }
  .pickcats input {
    position: absolute;
    opacity: 0;
    pointer-events: none;
  }
  .box {
    display: grid;
    place-items: center;
    width: 16px;
    height: 16px;
    border: 1px solid var(--line-strong);
    border-radius: var(--radius);
  }
  .on .box {
    color: var(--bg);
    background: var(--text);
    border-color: var(--text);
  }
  .done {
    margin: 0;
    color: var(--text-dim);
  }
</style>
