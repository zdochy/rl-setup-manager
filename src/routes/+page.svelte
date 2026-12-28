<script lang="ts">
  import { goto } from "$app/navigation";
  import { api, message, type BackupInfo, type BindingsView, type FieldView, type PresetInfo } from "#lib/api.ts";
  import { accounts } from "#lib/app.svelte.ts";
  import { game } from "#lib/game.svelte.ts";
  import { backupLabel, shown } from "#lib/labels.ts";
  import Button from "#lib/components/Button.svelte";
  import EmptyState from "#lib/components/EmptyState.svelte";
  import Icon from "#lib/components/Icon.svelte";
  import Keyboard80 from "#lib/components/Keyboard80.svelte";
  import PageHeader from "#lib/components/PageHeader.svelte";
  import Panel from "#lib/components/Panel.svelte";

  let fields = $state<FieldView[] | null>(null);
  let binds = $state<BindingsView | null>(null);
  let presets = $state<PresetInfo[]>([]);
  let backups = $state<BackupInfo[]>([]);
  let error = $state<string | null>(null);

  const account = $derived(accounts.selected);
  const closed = $derived(game.state === "closed");

  $effect(() => {
    const a = account;
    if (!closed || !a) {
      fields = null;
      return;
    }
    let stale = false;
    error = null;
    Promise.all([api.current(a), api.presets(), api.backups(), api.bindings(a)]).then(
      ([f, p, b, bv]) => {
        if (stale) return;
        fields = f;
        binds = bv;
        presets = p;
        backups = b;
      },
      (e) => !stale && ((fields = null), (error = message(e))),
    );
    return () => (stale = true);
  });

  /** "5 set, 6 unbound": the file also keeps the keys the player unbound, which are not drawn. */
  const bindText = (rows: { key: string }[] | undefined) => {
    if (!rows) return "-";
    const unbound = rows.filter((r) => r.key === "None").length;
    return unbound ? `${rows.length - unbound} set, ${unbound} unbound` : `${rows.length} set`;
  };

  const find = (suffix: string) => fields?.find((f) => f.id.endsWith(suffix));
  const value = (suffix: string) => {
    const f = find(suffix);
    if (!f) return "-";
    // Not stored: the game uses its default. Say which number when we know it.
    return !f.stored && f.default ? `${shown(f.default)} (default)` : shown(f.value);
  };
  /** Game defaults the save file does not spell out (Height 100, Angle -3). */
  const GAME_DEFAULTS: Record<string, string> = { "/Camera/Height": "100", "/Camera/Pitch": "-3" };
  /** Camera tile: the number big, and a small note when the game default is in use. */
  const tile = (suffix: string): { main: string; note: string } => {
    const f = find(suffix);
    if (!f) return { main: "-", note: "" };
    if (f.stored) return { main: shown(f.value), note: "" };
    const known = f.default ?? GAME_DEFAULTS[suffix];
    return known ? { main: shown(known), note: "default" } : { main: "Game default", note: "" };
  };
  /** "12 bindings" -> 12; nothing stored -> 0. */
  const count = (suffix: string) => Number(/^(\d+) bindings$/.exec(find(suffix)?.value ?? "")?.[1] ?? 0);

  const camera = $derived(
    [
      ["Field of view", "/Camera/FOV"],
      ["Distance", "/Camera/Distance"],
      ["Height", "/Camera/Height"],
      ["Angle", "/Camera/Pitch"],
      ["Stiffness", "/Camera/Stiffness"],
      ["Swivel speed", "/Camera/SwivelSpeed"],
      ["Transition", "/Camera/TransitionSpeed"],
    ].filter(([, s]) => find(s)),
  );
  const tiles = $derived(camera.map(([label, suffix]) => ({ label, suffix, ...tile(suffix) })));
  const mainTiles = $derived(tiles.slice(0, 4));
  const otherTiles = $derived(tiles.slice(4));
  const stored = $derived(fields?.filter((f) => f.stored).length ?? 0);
  const good = $derived(presets.filter((p) => !p.problem).length);
  /** Only the backups of the account you chose; the list is newest first. */
  const mine = $derived(backups.filter((b) => account && b.accounts.includes(account)));
  const latest = $derived(mine[0]?.id);

  const blocked = $derived(
    game.state === "running"
      ? "Rocket League is running. Close it to read your settings."
      : game.state === "unknown"
        ? "Can't tell if the game is running. Restart the app, then try again."
        : !account
          ? "No usable account found."
          : "",
  );
</script>

<PageHeader snake={false} title="Current setup" lead="What your game uses right now. Nothing is written until you apply.">
  {#snippet actions()}
    <Button icon="plus" disabled={!fields} onclick={() => goto("/presets")}>Save as preset</Button>
    <Button variant="primary" onclick={() => goto("/pros")}>Browse pro presets</Button>
  {/snippet}
</PageHeader>

{#if blocked}
  <Panel><EmptyState icon="camera" title="Game files not read">{blocked}</EmptyState></Panel>
{:else if error}
  <Panel><EmptyState icon="camera" title="Could not read your settings">{error}</EmptyState></Panel>
{:else if !fields}
  <Panel><p class="faint pp">Loading</p></Panel>
{:else}
  <div class="grid">
    <div class="col">
      <Panel title="Camera" icon="camera" flush>
        {#snippet aside()}{stored} of {fields?.length ?? 0} settings stored{/snippet}
        <div class="hero">
          <img class="snake" src="/snake/gold.svg" alt="" />
          <div class="cam">
            {#each mainTiles as t (t.suffix)}
              <div><div class="label">{t.label}</div><div class={["big", { unset: t.main === "Game default" }]}>{t.main}</div></div>
            {/each}
          </div>
        </div>
        {#if otherTiles.length}
          <div class="more">
            {#each otherTiles as t (t.suffix)}
              <div><div class="label">{t.label}</div><div class="mid">{t.main}{#if t.note}<span class="note">{t.note}</span>{/if}</div></div>
            {/each}
          </div>
        {/if}
      </Panel>

      <div class="trio">
        <section class="card">
          <h2><Icon name="controller" size={18} />Controller</h2>
          <div class="art"><img src="/pads/xbox.svg" alt="" /></div>
          <div class="foot">{bindText(binds?.controller)}</div>
        </section>
        <section class="card">
          <h2><Icon name="keyboard" size={18} />Keyboard & mouse</h2>
          <div class="art"><Keyboard80 /></div>
          <div class="foot">{bindText(binds?.keyboard)}</div>
        </section>
        <section class="card">
          <h2><Icon name="video" size={18} />Video</h2>
          <div class="art">
            <div class="res"><div class="big2">{value("/Resolution").replace("x", " × ")}</div><div class="faint">Max {value("/MaxFPS")} FPS</div></div>
          </div>
          <div class="foot">Resolution</div>
        </section>
      </div>
    </div>

    <div class="col">
      <Panel title="Your game" flush>
        <div class="kv">
          <div class="k">Account</div><div class="v">{accounts.current ? accounts.label(accounts.current) : "-"}</div>
          <div class="k">Game</div><div class="v">Closed, safe to apply</div>
          <div class="k">Presets</div><div class="v"><a href="/presets">{good} saved</a></div>
        </div>
      </Panel>
      <section class="callout">
        <Icon name="backup" size={18} />
        <div class="grow">
          {#if latest}
            <b>Last backup {backupLabel(latest)}</b>
            <div class="xs">Taken before a change. {mine.length} kept.</div>
          {:else}
            <b>No backup yet</b>
            <div class="xs">One is taken before every change.</div>
          {/if}
        </div>
        <Button onclick={() => goto("/backups")}>Backups</Button>
      </section>
    </div>
  </div>
{/if}

<style>
  .grid {
    display: grid;
    grid-template-columns: 1fr 340px;
    gap: 20px;
    align-items: start;
  }
  .col {
    display: flex;
    flex-direction: column;
    gap: 20px;
    min-width: 0;
  }
  .hero {
    position: relative;
    display: flex;
    align-items: flex-end;
    height: 270px;
    overflow: hidden;
    border-radius: 0 0 var(--radius-lg) var(--radius-lg);
  }
  .snake {
    position: absolute;
    top: 0;
    right: -90px;
    height: 100%;
    width: auto;
    pointer-events: none;
  }
  .cam {
    position: relative;
    display: grid;
    grid-template-columns: repeat(4, 100px);
    padding: 0 0 28px 24px;
  }
  .more {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    border-top: 1px solid var(--line);
  }
  .more > div {
    padding: 12px 24px;
  }
  .mid {
    margin-top: 4px;
    font: 500 var(--fs-md) var(--font-display);
    font-variant-numeric: tabular-nums;
  }
  .label {
    font: 600 var(--fs-xs) var(--font-display);
    color: var(--text-faint);
  }
  .big {
    margin-top: 8px;
    font: 300 var(--fs-xxl) / 1.1 var(--font-display);
    font-variant-numeric: tabular-nums;
  }
  .big.unset {
    font-size: var(--fs-md);
    font-weight: 400;
    line-height: 1.8;
    color: var(--text-faint);
  }
  .note {
    margin-left: 8px;
    font-size: var(--fs-xs);
    font-weight: 400;
    color: var(--text-faint);
  }
  .trio {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(170px, 1fr));
    gap: 20px;
  }
  .card {
    display: flex;
    flex-direction: column;
    height: 220px;
    padding: 16px 20px;
    background: var(--panel);
    border: 1px solid var(--line);
    border-radius: var(--radius-lg);
  }
  .card h2 {
    display: flex;
    align-items: center;
    gap: 10px;
    margin: 0;
    font: 600 var(--fs-sm) / 1 var(--font-display);
    color: var(--text-dim);
  }
  .art {
    flex: 1;
    min-height: 0;
    display: grid;
    place-items: center;
    padding: 8px 0;
  }
  .art img {
    max-width: 100%;
    max-height: 100%;
  }
  .res {
    text-align: center;
  }
  .big2 {
    font: 300 var(--fs-lg) / 1.2 var(--font-display);
    white-space: nowrap;
    letter-spacing: -0.02em;
    font-variant-numeric: tabular-nums;
  }
  .foot {
    display: flex;
    justify-content: space-between;
    gap: 8px;
    font-size: var(--fs-xs);
    color: var(--text-dim);
    white-space: nowrap;
  }
  .kv {
    display: grid;
    grid-template-columns: 1fr auto;
  }
  .kv > div {
    display: flex;
    align-items: center;
    min-height: 38px;
    padding: 0 16px;
    border-bottom: 1px solid var(--line-soft);
  }
  .kv > div:nth-last-child(-n + 2) {
    border-bottom: 0;
  }
  .k {
    color: var(--text-dim);
  }
  .v {
    justify-content: flex-end;
    font-weight: 500;
    text-align: right;
    white-space: nowrap;
  }
  .k {
    min-width: 0;
  }
  .v a {
    color: var(--text);
  }
  .callout {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 14px 16px;
    color: var(--text-dim);
    background: var(--panel);
    border: 1px solid var(--line);
    border-radius: var(--radius);
  }
  .callout b {
    color: var(--text);
    font-weight: 600;
  }
  .grow {
    flex: 1;
    min-width: 0;
  }
  .xs {
    font-size: var(--fs-xs);
  }
  .faint {
    color: var(--text-faint);
  }
  .pp {
    margin: 0;
    padding: 16px;
  }
</style>
