<script lang="ts">
  import {
    api,
    message,
    type CategoryInfo,
    type ImportReview,
    type PresetInfo,
    type SavedPreset,
    type ShareCode,
  } from "#lib/api.ts";
  import { categoryIcon, labelOf, shown } from "#lib/labels.ts";
  import Button from "#lib/components/Button.svelte";
  import EmptyState from "#lib/components/EmptyState.svelte";
  import Icon from "#lib/components/Icon.svelte";
  import PageHeader from "#lib/components/PageHeader.svelte";
  import Panel from "#lib/components/Panel.svelte";
  import Select from "#lib/components/Select.svelte";

  let presets = $state<PresetInfo[] | null>(null);
  let categories = $state<CategoryInfo[]>([]);
  let loadError = $state<string | null>(null);

  // ---- create a code
  let file = $state<string | null>(null);
  let chosen = $state<string[]>([]);
  let out = $state<ShareCode | null>(null);
  let outError = $state<string | null>(null);
  let copied = $state(false);

  const usable = $derived((presets ?? []).filter((p) => !p.problem));
  const preset = $derived(usable.find((p) => p.file === file));
  const held = $derived(preset?.categories.map((c) => c.category) ?? []);

  $effect(() => {
    Promise.all([api.presets(), api.categories()]).then(
      ([p, c]) => {
        presets = p;
        categories = c;
        file = p.find((x) => !x.problem)?.file ?? null;
      },
      (e) => (loadError = message(e)),
    );
  });

  $effect(() => {
    // A new preset starts with all its categories ticked.
    chosen = [...held];
  });

  $effect(() => {
    const f = file;
    const cats = [...chosen];
    out = null;
    manual = false;
    outError = null;
    copied = false;
    if (!f || !cats.length) return;
    let stale = false;
    api.shareCode(f, cats).then(
      (r) => !stale && (out = r),
      (e) => !stale && (outError = message(e)),
    );
    return () => (stale = true);
  });

  /** Set when the clipboard is refused: only then is the long code shown, to copy by hand. */
  let manual = $state(false);

  async function copy() {
    if (!out) return;
    try {
      await navigator.clipboard.writeText(out.code);
      copied = true;
      setTimeout(() => (copied = false), 2000);
    } catch {
      manual = true;
    }
  }

  // ---- import a code
  let pasted = $state("");
  let review = $state<ImportReview | null>(null);
  let checkError = $state<string | null>(null);
  let name = $state("shared-code");
  let saving = $state(false);
  let saved = $state<SavedPreset | null>(null);
  let saveError = $state<string | null>(null);

  async function check() {
    review = null;
    checkError = null;
    saved = null;
    saveError = null;
    try {
      review = await api.importCheck(pasted);
    } catch (e) {
      checkError = message(e);
    }
  }

  async function save() {
    saving = true;
    saveError = null;
    try {
      saved = await api.importSave(pasted, name);
    } catch (e) {
      saveError = message(e);
    } finally {
      saving = false;
    }
  }

  const label = (id: string) => categories.find((c) => c.id === id)?.label ?? id;
  const list = (cs: { category: string }[]) => cs.map((c) => label(c.category)).join(", ");
  $effect(() => {
    // Editing the pasted text starts over.
    void pasted;
    review = null;
    checkError = null;
    saved = null;
  });
</script>

<PageHeader title="Share & import" lead="A code holds settings and nothing else. No account, no server: send it any way you like." />

<div class="two">
  <Panel title="Create a code" icon="share">
    {#if loadError}
      <p class="error pad">{loadError}</p>
    {:else if presets === null}
      <p class="pad faint">Loading</p>
    {:else if usable.length === 0}
      <EmptyState icon="presets" title="No preset to share">Save a preset first, then pick it here.</EmptyState>
    {:else}
      <div class="col">
        <div class="row">
          <span class="dim">Preset</span>
          <div class="pick">
            <Select
              label="Preset to share"
              bind:value={file}
              options={usable.map((p) => ({ value: p.file, label: p.name }))}
            />
          </div>
        </div>
        <div class="chips">
          {#each categories.filter((c) => held.includes(c.id)) as c (c.id)}
            <label class={["chip", { on: chosen.includes(c.id) }]}>
              <input type="checkbox" value={c.id} bind:group={chosen} />
              <Icon name={categoryIcon(c.id)} size={14} />{c.label}
            </label>
          {/each}
        </div>
        {#if outError}
          <p class="error">{outError}</p>
        {:else if !chosen.length}
          <p class="faint">Pick at least one category.</p>
        {:else if out}
          {#if manual}
            <p class="faint">The app could not use the clipboard. Select the code and copy it yourself.</p>
            <p class="code" aria-label="Your code">{out.code}</p>
          {/if}
          <div class="row between">
            <span class="xs faint">{out.chars} characters · {list(out.categories)} · version 1</span>
            <Button variant="primary" icon="copy" onclick={copy}>{copied ? "Copied" : "Copy code"}</Button>
          </div>
        {/if}
      </div>
    {/if}
  </Panel>

  <Panel title="Import a code" icon="import">
    {#snippet aside()}At most 6,000 characters{/snippet}
    <div class="col">
      <textarea
        bind:value={pasted}
        rows="4"
        maxlength="7000"
        spellcheck="false"
        autocomplete="off"
        placeholder="Paste a code that starts with RLSM1-"
        aria-label="Code to import"
      ></textarea>
      {#if checkError}<p class="error">{checkError}</p>{/if}
      {#if !review}
        <div class="row end"><Button variant="primary" disabled={!pasted.trim()} onclick={check}>Check code</Button></div>
      {:else}
        <div class="checks">
          <div><Icon name="check" size={14} />Format and version<span class="r">RLSM v1</span></div>
          <div><Icon name="check" size={14} />Every setting known and typed<span class="r">{review.fields} / {review.fields}</span></div>
          {#each review.clamped as c (c.id)}
            <div><Icon name="alert" size={14} />Out of range, set to the limit<span class="r">{labelOf(c.id).name} {shown(c.from)} → {shown(c.to)}</span></div>
          {/each}
          <div><Icon name="check" size={14} />Checksum<span class="r">valid</span></div>
        </div>
        <p class="xs dim">Contains <b>{list(review.categories)}</b>. Saved as a preset; nothing is applied. You will see what changes before anything is.</p>
        {#if saved}
          <p class="ok">Saved to {saved.path}. <a href="/presets">Open My presets</a></p>
        {:else}
          <form class="row" onsubmit={(e) => { e.preventDefault(); save(); }}>
            <input bind:value={name} maxlength="60" autocomplete="off" aria-label="Name of the new preset" />
            <Button type="submit" disabled={saving || !name.trim()}>Save as preset</Button>
          </form>
        {/if}
        {#if saveError}<p class="error">{saveError}</p>{/if}
      {/if}
    </div>
  </Panel>
</div>

<style>
  .two {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 20px;
    align-items: start;
  }
  .col {
    display: flex;
    flex-direction: column;
    gap: 16px;
  }
  .row {
    display: flex;
    align-items: center;
    gap: 12px;
  }
  .row.between {
    justify-content: space-between;
  }
  .row.end {
    justify-content: flex-end;
  }
  .pick {
    flex: 1;
    min-width: 0;
  }
  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .chip {
    position: relative;
    display: inline-flex;
    align-items: center;
    gap: 6px;
    height: 28px;
    padding: 0 10px;
    font-size: var(--fs-xs);
    color: var(--text-faint);
    border: 1px solid var(--line);
    border-radius: var(--radius);
    cursor: pointer;
  }
  .chip input {
    position: absolute;
    inset: 0;
    opacity: 0;
    pointer-events: none;
  }
  .chip.on {
    color: var(--text);
    background: var(--panel-raised);
    border-color: var(--line-strong);
  }
  .chip:focus-within {
    outline: 1px solid var(--text-dim);
    outline-offset: 2px;
  }
  .code {
    margin: 0;
    padding: 16px;
    overflow-wrap: anywhere;
    max-height: 220px;
    overflow-y: auto;
    font: 500 var(--fs-md) / 1.7 var(--font-body);
    letter-spacing: 0.12em;
    user-select: all;
    background: var(--bg);
    border: 1px solid var(--line);
    border-radius: var(--radius);
  }
  textarea,
  input {
    width: 100%;
    padding: 12px 14px;
    font: 500 var(--fs-sm) / 1.7 var(--font-body);
    letter-spacing: 0.08em;
    color: var(--text);
    background: var(--bg);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius);
  }
  input {
    flex: 1;
    min-width: 0;
    height: 34px;
    padding: 0 12px;
    letter-spacing: normal;
    background: var(--panel-raised);
  }
  textarea {
    min-height: 92px;
    resize: vertical;
  }
  textarea:focus-visible,
  input:focus-visible {
    outline: 1px solid var(--text-dim);
    outline-offset: 2px;
  }
  .checks > div {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 9px 0;
    border-bottom: 1px solid var(--line);
    color: var(--text-dim);
  }
  .checks > div:last-child {
    border-bottom: 0;
  }
  .r {
    margin-left: auto;
    font-size: var(--fs-xs);
    color: var(--text-faint);
  }
  p {
    margin: 0;
  }
  .pad {
    padding: 16px;
  }
  .xs {
    font-size: var(--fs-xs);
  }
  .dim {
    color: var(--text-dim);
  }
  .dim b {
    color: var(--text);
    font-weight: 600;
  }
  .faint {
    color: var(--text-faint);
  }
  .error {
    font-size: var(--fs-xs);
    color: var(--danger);
  }
  .ok {
    overflow-wrap: anywhere;
    font-size: var(--fs-xs);
    color: var(--ok);
  }
  .ok a {
    color: var(--text-dim);
  }
</style>
