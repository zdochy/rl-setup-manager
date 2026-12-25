<script lang="ts">
  import {
    api,
    message,
    type CameraRow,
    type ProLink,
    type ProPlayer,
    type SavedPreset,
  } from "$lib/api";
  import { accounts } from "$lib/app.svelte";
  import { game } from "$lib/game.svelte";
  import { glyph, num, proDate, proInput, shown, slug } from "$lib/labels";
  import Button from "./Button.svelte";
  import Dialog from "./Dialog.svelte";
  import Icon from "./Icon.svelte";
  import Panel from "./Panel.svelte";

  let { id, onback }: { id: string; onback: () => void } = $props();

  let player = $state<ProPlayer | null>(null);
  let error = $state<string | null>(null);
  let compare = $state<CameraRow[] | null>(null);
  let compareError = $state<string | null>(null);

  let name = $state("");
  let busy = $state(false);
  let copyError = $state<string | null>(null);
  let saved = $state<SavedPreset | null>(null);

  const account = $derived(accounts.selected);
  const closed = $derived(game.state === "closed");

  $effect(() => {
    const wanted = id;
    player = null;
    error = null;
    saved = null;
    copyError = null;
    api.proPlayer(wanted).then(
      (p) => {
        if (wanted !== id) return;
        player = p;
        name = slug(p.id);
      },
      (e) => (error = message(e)),
    );
  });

  // Your camera next to the player's. Needs the game closed (the core reads your save file).
  $effect(() => {
    const wanted = id;
    compare = null;
    compareError = null;
    if (!account || !closed) return;
    api.proCameraCompare(account, wanted).then(
      (r) => {
        if (wanted === id) compare = r;
      },
      (e) => (compareError = message(e)),
    );
  });

  const own = (v: number | null, d = 0) => num(v, d);
  const ownRows = $derived(
    player
      ? ([
          ["Field of view", own(player.camera.fov)],
          ["Distance", own(player.camera.distance)],
          ["Height", own(player.camera.height)],
          ["Angle", own(player.camera.angle)],
          ["Stiffness", own(player.camera.stiffness, 2)],
          ["Swivel speed", own(player.camera.swivel_speed, 2)],
          ["Transition speed", own(player.camera.transition_speed, 2)],
        ] as [string, string][]).filter(([, v]) => v !== "-")
      : [],
  );
  // A row whose game value is null stores nothing and has a default we do not know: we cannot say it differs.
  const changes = $derived(compare?.filter((r) => r.differs && r.game !== null).length ?? 0);
  const unknown = $derived(compare?.filter((r) => r.game === null).length ?? 0);

  // Liquipedia opens at once. Sources come from a wiki anyone can edit: any other site shows its
  // domain and waits for a yes.
  let ask = $state<{ which: ProLink; domain: string } | null>(null);

  async function link(which: ProLink, confirmed = false) {
    try {
      if (!confirmed) {
        const info = await api.proLinkInfo(id, which);
        if (!info.direct) {
          ask = { which, domain: info.domain };
          return;
        }
      }
      ask = null;
      await api.openProLink(id, which, confirmed);
    } catch (e) {
      ask = null;
      copyError = message(e);
    }
  }

  async function copy() {
    if (!account || !player) return;
    busy = true;
    copyError = null;
    saved = null;
    try {
      saved = await api.proToPreset(account, player.id, name);
    } catch (e) {
      copyError = message(e);
    } finally {
      busy = false;
    }
  }
</script>

{#if error}
  <p class="error">{error}</p>
  <div><Button onclick={onback}>Back to the list</Button></div>
{:else if !player}
  <p class="faint">Loading</p>
{:else}
  <div class="hero">
    <div>
      <h2>{player.id}</h2>
      <div class="meta">
        <span>{player.team ?? "No team listed"}</span>
        <span>{proInput(player.input)}</span>
        <button class="link" onclick={() => link("page")}><Icon name="external" size={14} /> Liquipedia: {player.page_title}</button>
        <span>
          {player.page_revision ? `Page revision ${player.page_revision}, ` : ""}read {proDate(player.read_at?.slice(0, 10), true)}
        </span>
      </div>
    </div>
    <Button onclick={onback}>Back to the list</Button>
  </div>

  <div class="body">
    <Panel title="Camera" icon="camera" flush>
      {#snippet aside()}
        {#if compare}{changes} of {compare.length} differ from your game{unknown ? `, ${unknown} unknown (default not known)` : ""}
        {:else if !closed}Close the game to compare{/if}
      {/snippet}
      <div class="diff">
        {#if compare}
          {#each compare as r (r.label)}
            <span class="k">{r.label}</span>
            <span class={["v", { same: !r.differs }]}>
              {#if r.differs}
                <span class="old">{shown(r.game ?? "(default)")}</span><span class="arrow">→</span><span class="new">{shown(r.pro)}</span>
              {:else}{shown(r.pro)}{/if}
            </span>
          {/each}
        {:else}
          {#each ownRows as [k, v] (k)}
            <span class="k">{k}</span><span class="v">{v}</span>
          {/each}
        {/if}
      </div>
      {#if compareError}<p class="error">{compareError}</p>{/if}
      <p class="sub">
        Also in the data: ball camera {player.ball_camera ?? "not listed"}, camera shake {player.camera_shake === null ? "not listed" : player.camera_shake ? "on" : "off"}
      </p>
      <p class="from">
        Set on {proDate(player.camera_date, true)}
        {#if player.camera_has_source}· <button class="link" onclick={() => link("camera")}>source</button>{/if}
      </p>
    </Panel>

    <Panel title="Controller" icon="controller" flush>
      {#snippet aside()}For reference{/snippet}
      {#if player.deadzone}
        <div class="diff">
          {#if player.deadzone.shape}<span class="k">Deadzone shape</span><span class="v same">{player.deadzone.shape}</span>{/if}
          {#if player.deadzone.deadzone !== null}<span class="k">Deadzone</span><span class="v">{num(player.deadzone.deadzone, 2)}</span>{/if}
          {#if player.deadzone.dodge_deadzone !== null}<span class="k">Dodge deadzone</span><span class="v">{num(player.deadzone.dodge_deadzone, 2)}</span>{/if}
          {#if player.deadzone.steering_sensitivity !== null}<span class="k">Steering sensitivity</span><span class="v">{num(player.deadzone.steering_sensitivity, 2)}</span>{/if}
          {#if player.deadzone.aerial_sensitivity !== null}<span class="k">Aerial sensitivity</span><span class="v">{num(player.deadzone.aerial_sensitivity, 2)}</span>{/if}
        </div>
        <p class="from">
          Set on {proDate(player.deadzone_date, true)}
          {#if player.deadzone_has_source}· <button class="link" onclick={() => link("deadzone")}>source</button>{/if}
        </p>
      {:else}
        <p class="sub">No deadzone listed for this player.</p>
      {/if}
      {#if player.buttons.length}
        <p class="sub">Buttons or keys, as listed</p>
        <div class="btns">
          {#each player.buttons as b (b.action)}
            <span class="k">{b.action}</span><span class="v"><span class="kbd">{glyph(b.key)}</span></span>
          {/each}
        </div>
        {#if player.buttons_has_source}
          <p class="from"><button class="link" onclick={() => link("controls")}>source</button></p>
        {/if}
      {/if}
    </Panel>

    <div class="side">
      <Panel title="Copy to my presets" flush>
        <div class="pick on"><span class="box"><Icon name="check" size={12} /></span><span class="grow">Camera</span><span class="dim">{ownRows.length} settings</span></div>
        <div class="pick off"><span class="box"></span><span class="grow">Controller</span><span>not copied yet</span></div>
        <div class="pick off"><span class="box"></span><span class="grow">Keyboard &amp; mouse</span><span>not in the data</span></div>
        <div class="pick off"><span class="box"></span><span class="grow">Video</span><span>not in the data</span></div>
      </Panel>
      <form
        class="copy"
        onsubmit={(e) => {
          e.preventDefault();
          copy();
        }}
      >
        <input bind:value={name} maxlength="60" autocomplete="off" aria-label="Name of the new preset" />
        <Button variant="primary" type="submit" disabled={busy || !name.trim() || !account || !closed}>Copy camera</Button>
        {#if !closed}
          <span class="hint">Close Rocket League to copy: the app reads your save file to keep your other camera settings.</span>
        {:else}
          <span class="hint">
            Creates {name.trim() || "..."}.preset.json with the Camera category. Settings the player does not list stay as in your game. Nothing in the game changes. To use it, pick it in Mix and apply.
          </span>
        {/if}
        {#if copyError}<span class="error">{copyError}</span>{/if}
        {#if saved}<span class="ok">Saved to {saved.path}. <a href="/presets">Open My presets</a></span>{/if}
        <span class="hint">Controller settings are not copied yet: we have not confirmed that Liquipedia lists the same numbers as the game menu.</span>
      </form>
    </div>
  </div>
  {#if ask}
    <Dialog title="Open another site?" lead="This link comes from a wiki that anyone can edit." onclose={() => (ask = null)}>
      <p class="domain">{ask.domain}</p>
      <p class="hint">It opens in your browser. Only continue if you trust this site.</p>
      {#snippet footer()}
        <Button variant="ghost" onclick={() => (ask = null)}>Cancel</Button>
        <Button variant="primary" onclick={() => ask && link(ask.which, true)}>Open {ask?.domain}</Button>
      {/snippet}
    </Dialog>
  {/if}
  <p class="credit">Data from Liquipedia, licensed CC BY-SA 3.0. Values outside the game's ranges were removed.</p>
{/if}

<style>
  .hero {
    display: flex;
    align-items: flex-end;
    justify-content: space-between;
    gap: 16px;
    padding-bottom: 20px;
    border-bottom: 1px solid var(--line);
  }
  h2 {
    margin: 0;
    font: 600 var(--fs-xxl) / 1 var(--font-display);
    letter-spacing: 0.03em;
    text-transform: uppercase;
    overflow-wrap: anywhere;
  }
  .meta {
    display: flex;
    flex-wrap: wrap;
    gap: 8px 20px;
    margin-top: 10px;
    color: var(--text-dim);
    font-size: var(--fs-xs);
  }
  .body {
    display: grid;
    grid-template-columns: 1fr 1fr 320px;
    gap: 20px;
    align-items: start;
  }
  .diff,
  .btns {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    padding: 0 16px;
  }
  .btns {
    grid-template-columns: minmax(0, 1fr) auto minmax(0, 1fr) auto;
    column-gap: 24px;
  }
  .diff > span,
  .btns > span {
    display: flex;
    align-items: center;
    min-height: 34px;
    border-bottom: 1px solid var(--line-soft);
  }
  .k {
    color: var(--text-dim);
    white-space: nowrap;
  }
  .v {
    justify-content: flex-end;
    font-weight: 500;
    font-variant-numeric: tabular-nums;
  }
  .same {
    color: var(--text-faint);
  }
  .old {
    color: var(--text-faint);
    text-decoration: line-through;
  }
  .arrow {
    margin: 0 8px;
    color: var(--text-faint);
  }
  .new {
    color: var(--blue);
  }
  .kbd {
    padding: 2px 8px;
    font-size: var(--fs-xs);
    font-weight: 600;
    border: 1px solid var(--line-strong);
    border-radius: var(--radius);
    background: var(--panel-raised);
  }
  .sub,
  .from {
    margin: 0;
    padding: 10px 16px;
    font-size: var(--fs-xs);
    color: var(--text-faint);
  }
  .sub {
    border-top: 1px solid var(--line);
  }
  .from {
    border-top: 1px solid var(--line);
  }
  .diff + .sub,
  .diff + .from,
  .btns + .from {
    margin-top: 12px;
  }
  .link {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    padding: 0;
    font: inherit;
    color: var(--text-dim);
    background: none;
    border: 0;
    text-decoration: underline;
    text-decoration-color: var(--line-strong);
    cursor: pointer;
  }
  .link:hover {
    color: var(--text);
  }
  .side {
    display: flex;
    flex-direction: column;
    gap: 20px;
  }
  .pick {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 10px 16px;
    border-bottom: 1px solid var(--line);
    font-size: var(--fs-xs);
  }
  .pick .grow {
    flex: 1;
    font-size: var(--fs-sm);
  }
  .pick:last-child {
    border-bottom: 0;
  }
  .pick.off {
    color: var(--text-faint);
  }
  .box {
    display: grid;
    place-items: center;
    width: 16px;
    height: 16px;
    border: 1px solid var(--line-strong);
    border-radius: var(--radius);
  }
  .pick.on .box {
    background: var(--text);
    border-color: var(--text);
    color: var(--bg);
  }
  .dim {
    color: var(--text-dim);
  }
  .copy {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  input {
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
  .copy :global(button) {
    width: 100%;
    height: 40px;
  }
  .hint {
    font-size: var(--fs-xs);
    color: var(--text-faint);
  }
  .error {
    margin: 0;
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
  .domain {
    margin: 0 0 8px;
    font: 600 var(--fs-lg) / 1.2 var(--font-display);
    letter-spacing: 0.04em;
    overflow-wrap: anywhere;
  }
  .credit {
    margin: 0;
    font-size: var(--fs-xs);
    color: var(--text-faint);
  }
  .faint {
    color: var(--text-faint);
  }
</style>
