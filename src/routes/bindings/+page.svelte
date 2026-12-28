<script lang="ts">
  import { api, message, type BindRow, type BindingsView, type FieldView } from "#lib/api.ts";
  import { accounts } from "#lib/app.svelte.ts";
  import { game } from "#lib/game.svelte.ts";
  import { shown } from "#lib/labels.ts";
  import { capOf, keyboardSVG, mouseSVG, onDrawing, padKeyOf, padSVG, type KeyLayout, type PadKey, type PadLayout, type PadSkin } from "#lib/pads.ts";
  import EmptyState from "#lib/components/EmptyState.svelte";
  import PageHeader from "#lib/components/PageHeader.svelte";
  import Panel from "#lib/components/Panel.svelte";

  let view = $state<BindingsView | null>(null);
  let error = $state<string | null>(null);
  let fields = $state<FieldView[] | null>(null);
  let device = $state<"controller" | "keyboard">("controller");
  let pad = $state<PadLayout>("xbox");
  let skin = $state<PadSkin>("carbon");
  let keys = $state<KeyLayout>("qwerty");

  // Pad buttons the game cannot see on their own: the player sets them to send a keyboard key in the pad's app and types it here.
  const EXTRA = [["tl", "Left top button"], ["tr", "Right top button"], ["pl", "Back paddle left"], ["pr", "Back paddle right"]] as const;
  const KEY = "rlsm.extra";
  const load = (): Record<string, string> => {
    try {
      const v = JSON.parse(localStorage.getItem(KEY) ?? "{}");
      return v && typeof v === "object" ? Object.fromEntries(Object.entries(v).filter(([, t]) => typeof t === "string").map(([k, t]) => [k, (t as string).slice(0, 16)])) : {};
    } catch {
      return {};
    }
  };
  let extra = $state<Record<string, string>>(load());
  function setExtra(id: string, value: string) {
    extra[id] = value.trim().slice(0, 16);
    try {
      localStorage.setItem(KEY, JSON.stringify(extra));
    } catch {
      // Storage refused (full or off): the value stays for this visit only.
    }
  }
  const hasExtra = $derived(pad === "tarantula" || pad === "royale");
  /** What the game does on the keyboard key typed for one extra button. */
  const extraAction = (id: string) => {
    const t = (extra[id] ?? "").toLowerCase();
    if (!t) return null;
    if (!view) return "Close the game to check this key";
    const hits = bound(view?.keyboard ?? []).filter((r) => [r.key, capOf(r.key)].some((k) => k.toLowerCase() === t)).map((r) => r.action_label);
    return hits.length ? hits.join(" / ") : "Nothing on this key";
  };

  const account = $derived(accounts.selected);
  const closed = $derived(game.state === "closed");

  $effect(() => {
    const a = account;
    if (!closed || !a) {
      view = null;
      return;
    }
    let stale = false;
    error = null;
    api.current(a).then(
      (f) => !stale && (fields = f),
      () => !stale && (fields = null),
    );
    api.bindings(a).then(
      (v) => !stale && (view = v),
      (e) => !stale && ((view = null), (error = message(e))),
    );
    return () => (stale = true);
  });

  /** Your own controller feel, as the game menu shows it. */
  const feel = $derived(
    (
      [
        ["Deadzone", "/ControllerDeadzone"],
        ["Dodge deadzone", "/DodgeInputThreshold"],
        ["Steering sensitivity", "/SteeringSensitivity"],
        ["Aerial sensitivity", "/AirControlSensitivity"],
      ] as const
    ).map(([label, suffix]) => ({ label, value: shown(fields?.find((f) => f.id.endsWith(suffix))?.value ?? "-") })),
  );

  const bound = (rows: BindRow[]) => rows.filter((r) => r.key !== "None");

  /** Several actions on one key are joined, in file order. */
  function group<T extends string>(rows: { id: T | null; text: string }[]): Partial<Record<T, string>> {
    const out: Partial<Record<T, string>> = {};
    for (const r of rows) if (r.id) out[r.id] = out[r.id] ? `${out[r.id]} / ${r.text}` : r.text;
    return out;
  }

  const kb = $derived.by(() => {
    const all = bound(view?.keyboard ?? []).map((r) => ({ id: capOf(r.key), text: r.action_label, row: r }));
    const drawn = all.filter((r) => onDrawing(r.id));
    return {
      list: Object.entries(group(drawn.map((r) => ({ id: r.row.key_label, text: r.text })))),
      keys: group(all.filter((r) => onDrawing(r.id) && !/^M\d$/.test(r.id))),
      mouse: group(all.filter((r) => /^M[1-5]$/.test(r.id))),
      other: all.filter((r) => !onDrawing(r.id)).map((r) => r.row),
    };
  });
  const pd = $derived.by(() => {
    const all = bound(view?.controller ?? []).map((r) => ({ id: padKeyOf(r.key), text: r.action_label, row: r }));
    return {
      on: group<PadKey>(all),
      other: all.filter((r) => !r.id).map((r) => r.row),
    };
  });

  function clashes(rows: BindRow[]): string[] {
    const by = new Map<string, string[]>();
    for (const r of bound(rows)) by.set(r.key_label, [...(by.get(r.key_label) ?? []), r.action_label]);
    // One stick direction normally steers on the ground and yaws, pitches or rolls in the air: not a conflict.
    const movement = (a: string) => /^(Steer|Yaw|Pitch|Roll)\b/i.test(a);
    const axis = (k: string) => /\((positive|negative)\)/.test(k);
    return [...by]
      .filter(([k, a]) => a.length > 1 && !(axis(k) && a.every(movement)))
      .map(([k, a]) => `${k}: ${a.join(", ")}`);
  }
  const clash = $derived(clashes(device === "keyboard" ? (view?.keyboard ?? []) : (view?.controller ?? [])));
  const other = $derived(device === "keyboard" ? kb.other : pd.other);

  const blocked = $derived(
    game.state === "running"
      ? "Rocket League is running. Close it to read your bindings."
      : game.state === "unknown"
        ? "Can't tell if the game is running. Restart the app, then try again."
        : !account
          ? "No usable account found."
          : "",
  );
</script>

<PageHeader title="Bindings" lead="What each button and key does in your game now, on a drawing of your controller or keyboard. Read only." />

{#if blocked}
  <Panel><EmptyState icon="controller" title="No bindings to show">{blocked}</EmptyState></Panel>
{:else if error}
  <Panel><EmptyState icon="controller" title="Could not read your bindings">{error}</EmptyState></Panel>
{:else if !view}
  <Panel><p class="faint pp">Loading</p></Panel>
{:else}
  <div class="tabs" role="tablist" aria-label="Device">
    {#each [["controller", "Controller"], ["keyboard", "Keyboard & mouse"]] as [id, label] (id)}
      <button role="tab" aria-selected={device === id} class={{ on: device === id }} onclick={() => (device = id as typeof device)}>{label}</button>
    {/each}
  </div>

  <Panel title={device === "controller" ? "Controller" : "Keyboard and mouse"}>
    {#snippet aside()}
      <div class="tabs small" role="group" aria-label={device === "controller" ? "Controller layout" : "Keyboard layout"}>
        {#if device === "controller"}
          {#each [["xbox", "Xbox"], ["playstation", "PlayStation"], ["switch", "Switch"], ["tarantula", "GameSir Tarantula"], ["royale", "GameSir Royale 2"]] as [id, label] (id)}
            <button aria-pressed={pad === id} class={{ on: pad === id }} onclick={() => (pad = id as PadLayout)}>{label}</button>
          {/each}
        {:else}
          {#each [["qwerty", "QWERTY"], ["azerty", "AZERTY"]] as [id, label] (id)}
            <button aria-pressed={keys === id} class={{ on: keys === id }} onclick={() => (keys = id as KeyLayout)}>{label}</button>
          {/each}
        {/if}
      </div>
    {/snippet}
    {#if device === "controller"}
      <div class="stage pads">{@html padSVG(pad, pd.on, skin)}</div>
      {#if pad === "xbox"}
        <div class="skins tabs small" role="group" aria-label="Xbox pad colour">
          {#each [["carbon", "Carbon"], ["red", "Red"], ["camo", "Camo"], ["marble", "Marble"]] as [id, label] (id)}
            <button aria-pressed={skin === id} class={{ on: skin === id }} onclick={() => (skin = id as PadSkin)}>{label}</button>
          {/each}
        </div>
      {/if}
      {#if hasExtra}
        <div class="extra">
          <h3>Extra buttons</h3>
          {#each EXTRA as [id, name] (id)}
            <div class="xrow">
              <span class="xname">{name}</span>
              <label>Sends key <input value={extra[id] ?? ""} maxlength="16" placeholder="none" aria-label="{name}: key it sends" onchange={(e) => setExtra(id, e.currentTarget.value)} /></label>
              <span class="xact">{#if extraAction(id)}{extraAction(id)}{:else}Not set{/if}</span>
            </div>
          {/each}
          <p class="note">The game does not see these buttons on their own. Set each one to send a keyboard key in the pad's own app, type that key here, and this shows what the game does on it. Saved on this PC only.</p>
        </div>
      {/if}
      <p class="note">The game stores only the buttons you changed. A button shown as Default uses the game's own setting.</p>
      <p class="feel">
        {#each feel as s (s.label)}<span>{s.label} <b>{s.value}</b></span>{/each}
      </p>
    {:else}
      <div class="stage">
        <div class="kbw">{@html keyboardSVG(kb.keys, keys)}</div>
        <div class="mw">{@html mouseSVG(kb.mouse)}</div>
      </div>
      {#if kb.list.length}
        <dl class="keys" aria-label="Every key on the drawing">
          {#each kb.list as [key, does] (key)}<div><dt>{key}</dt><dd>{does}</dd></div>{/each}
        </dl>
      {/if}
    {/if}
  </Panel>

  <div class="info">
    <Panel title="Not on the drawing">
      {#if other.length}
        <ul>
          {#each other as r (r.action + r.key)}<li><span class="k">{r.key_label}</span><span>{r.action_label}</span></li>{/each}
        </ul>
      {:else}
        <p class="faint pp">Every binding is on the drawing.</p>
      {/if}
    </Panel>
    <Panel title="Conflicts">
      {#if clash.length}
        <ul>{#each clash as c (c)}<li><span>{c}</span></li>{/each}</ul>
      {:else}
        <p class="faint pp">No key does two things.</p>
      {/if}
    </Panel>
  </div>
{/if}

<style>
  .tabs {
    display: flex;
    width: fit-content;
    margin-bottom: 20px;
    border: 1px solid var(--line);
    border-radius: var(--radius);
  }
  .tabs button {
    height: 32px;
    padding: 0 14px;
    font: 500 var(--fs-sm) var(--font-body);
    color: var(--text-dim);
    background: none;
    border: 0;
    border-right: 1px solid var(--line);
    cursor: pointer;
  }
  .tabs button:last-child {
    border-right: 0;
  }
  .tabs button.on {
    color: var(--text);
    background: var(--panel-raised);
    box-shadow: inset 0 -2px 0 var(--text-dim);
  }
  .tabs button:focus-visible {
    outline: 1px solid var(--text-dim);
    outline-offset: -3px;
  }
  .tabs.small {
    margin: 0;
  }
  .stage {
    display: flex;
    gap: 40px;
    align-items: center;
    justify-content: center;
    padding: 32px 24px;
  }
  .stage.pads {
    padding: 28px 20px 12px;
  }
  .kbw {
    flex: 0 1 664px;
    min-width: 0;
  }
  .mw {
    flex: 0 0 150px;
  }
  .keys {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(280px, 1fr));
    gap: 0 32px;
    margin: 0;
    padding: 12px 24px 16px;
    border-top: 1px solid var(--line);
  }
  .keys div {
    display: grid;
    grid-template-columns: 128px 1fr;
    gap: 12px;
    padding: 6px 0;
  }
  .keys dt {
    color: var(--text-dim);
  }
  .keys dd {
    margin: 0;
    color: var(--text);
  }
  .pads :global(svg) {
    max-width: 860px;
  }
  .extra {
    margin: 0 20px 16px;
    border-top: 1px solid var(--line);
  }
  .extra h3 {
    margin: 16px 0 8px;
    font-size: var(--fs-md);
    font-weight: 600;
  }
  .xrow {
    display: grid;
    grid-template-columns: 180px 220px 1fr;
    align-items: center;
    gap: 16px;
    padding: 8px 0;
    border-top: 1px solid var(--line-soft);
  }
  .xrow label {
    display: flex;
    align-items: center;
    gap: 8px;
    color: var(--text-dim);
  }
  .xrow input {
    width: 96px;
    height: 32px;
    padding: 0 8px;
    border: 1px solid var(--line-strong);
    border-radius: var(--radius);
    background: var(--panel-raised);
    color: var(--text);
    font: inherit;
  }
  .xrow input:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: 1px;
  }
  .xact {
    color: var(--text);
    font-weight: 600;
  }
  .extra .note {
    padding: 8px 0 0;
  }
  .tabs.skins {
    display: flex;
    width: fit-content;
    margin: 0 auto 16px;
  }
  .note {
    margin: 0;
    padding: 0 20px 20px;
    font-size: var(--fs-xs);
    color: var(--text-faint);
    text-align: left;
  }
  .feel {
    display: flex;
    flex-wrap: wrap;
    gap: 4px 24px;
    margin: 0;
    padding: 0 20px 20px;
    font-size: var(--fs-xs);
    color: var(--text-dim);
  }
  .feel b {
    color: var(--text);
    font-weight: 500;
  }
  .info {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 20px;
    margin-top: 20px;
  }
  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: flex;
    gap: 12px;
    align-items: center;
    min-height: 36px;
    padding: 0 16px;
    color: var(--text-dim);
    border-bottom: 1px solid var(--line);
  }
  li:last-child {
    border-bottom: 0;
  }
  .k {
    min-width: 64px;
    color: var(--text);
    font-weight: 500;
  }
  .faint {
    color: var(--text-faint);
  }
  .pp {
    margin: 0;
    padding: 16px;
  }

  .stage :global(svg) {
    display: block;
    width: 100%;
    height: auto;
    margin: 0 auto;
    overflow: visible;
  }
  :global(.pad .lead) { fill: none; stroke: var(--line-strong); stroke-width: 1; }
  :global(.pad .lead.mapped) { stroke: var(--accent); }
  :global(.pad .pin) { fill: var(--text-dim); }
  :global(.pad .pin.mapped) { fill: var(--accent); }
  :global(.pad .ring) { fill: none; stroke: var(--accent); stroke-width: 1.5; }
  :global(.pad .lbl) { dominant-baseline: central; }
  :global(.pad .lbl.l) { text-anchor: end; }
  :global(.pad .act) { fill: var(--text); font: 600 14px var(--font-body); }
  :global(.pad .act.none) { fill: var(--text-faint); font-weight: 400; }
  :global(.pad .key) { fill: var(--text-faint); font: 600 11px var(--font-display); letter-spacing: 0.1em; }
  :global(.kb .keycap) { fill: var(--panel); stroke: var(--line); stroke-width: 1; }
  :global(.kb .keycap.mapped) { fill: var(--panel-raised); stroke: var(--line-strong); }
  :global(.kb .legend) { fill: var(--text-dim); font: 600 11px var(--font-body); }
  :global(.kb .legend.off) { fill: var(--text-faint); }
  :global(.kb .more) { fill: var(--text-dim); font: 500 10px var(--font-body); text-anchor: end; }
  :global(.kb .bind) { fill: var(--text); font: 500 10px var(--font-body); }
</style>
