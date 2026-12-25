<script lang="ts">
  import { accountName, activityLabel } from "$lib/accounts";
  import { accounts } from "$lib/app.svelte";
  import Icon from "./Icon.svelte";

  let root: HTMLElement | undefined = $state();
  let draft = $state("");
  // The field follows the chosen account (and what is saved for it).
  $effect(() => {
    draft = accounts.selected ? (accounts.names[accounts.selected] ?? "") : "";
  });

  function outside(e: MouseEvent) {
    if (accounts.menuOpen && root && !root.contains(e.target as Node)) accounts.menuOpen = false;
  }
  function keydown(e: KeyboardEvent) {
    if (e.key === "Escape") accounts.menuOpen = false;
  }
</script>

<svelte:window onclick={outside} onkeydown={keydown} />

<span class="acct" bind:this={root}>
  <button
    class="btn"
    aria-haspopup="listbox"
    aria-expanded={accounts.menuOpen}
    disabled={accounts.list.length === 0}
    onclick={() => (accounts.menuOpen = !accounts.menuOpen)}
  >
    Account
    {#if accounts.current}<b>{accounts.label(accounts.current)}</b>
    {:else}<b class="dim">{accounts.list.length ? "Choose" : accounts.loaded ? "none found" : "not read"}</b>{/if}
  </button>
  {#if accounts.menuOpen}
    <div class="pop" role="listbox" aria-label="Account">
      {#each accounts.list as a (a.account)}
        <button
          class={["opt", a.account === accounts.selected && "on", !a.usable && "off"]}
          role="option"
          aria-selected={a.account === accounts.selected}
          disabled={!a.usable}
          onclick={() => accounts.choose(a.account)}
        >
          <span class="mark">{#if a.account === accounts.selected}<Icon name="check" size={14} />{/if}</span>
          <span class="t">{accounts.label(a)}</span>
          <span class="w">{activityLabel(a.last_modified)}</span>
          <span class="s">{a.usable ? (a.camera ?? "") : `Not usable: ${a.note}`}</span>
        </button>
      {/each}
      {#if accounts.current}
        <form class="name" onsubmit={(e) => (e.preventDefault(), accounts.rename(accounts.current!.account, draft))}>
          <label for="acct-name">Name for the chosen account</label>
          <input id="acct-name" bind:value={draft} maxlength="24" placeholder={accountName(accounts.list, accounts.current)} autocomplete="off" />
          <button class="save" type="submit">Save name</button>
        </form>
      {/if}
      <p class="foot">
        Pick the account you play on. The game files hold no account names, so the list shows when each was last used. Names you give stay on this PC.
      </p>
    </div>
  {/if}
</span>

<style>
  .acct {
    position: relative;
  }
  .btn {
    display: flex;
    align-items: center;
    gap: 8px;
    height: 28px;
    padding: 0 12px;
    font: 600 var(--fs-xs) / 1 var(--font-display);
    letter-spacing: 0.04em;
    text-transform: uppercase;
    color: var(--text-dim);
    background: transparent;
    border: 1px solid var(--line-strong);
    border-radius: var(--radius);
    cursor: pointer;
    transition: background 120ms ease-out;
  }
  .btn:hover:not(:disabled) {
    background: var(--panel-raised);
  }
  .btn:disabled {
    opacity: 0.5;
    cursor: default;
  }
  b {
    font-weight: 600;
    color: var(--text);
  }
  b.dim {
    color: var(--text-dim);
  }
  .pop {
    position: absolute;
    right: 0;
    top: 36px;
    z-index: 5;
    width: 440px;
    background: var(--panel);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius);
    box-shadow: var(--shadow-pop);
  }
  .opt {
    display: grid;
    grid-template-columns: 20px 1fr auto;
    column-gap: 8px;
    align-items: center;
    width: 100%;
    padding: 10px 12px;
    text-align: left;
    font: inherit;
    font-size: var(--fs-xs);
    color: var(--text);
    background: transparent;
    border: 0;
    border-bottom: 1px solid var(--line-soft);
    cursor: pointer;
  }
  .opt:hover:not(:disabled),
  .opt.on {
    background: var(--panel-raised);
  }
  .opt:disabled {
    cursor: default;
  }
  .mark {
    display: grid;
    place-items: center;
  }
  .t {
    font-size: var(--fs-sm);
    font-weight: 500;
  }
  .w {
    color: var(--text-dim);
    text-align: right;
  }
  .s {
    grid-column: 2 / 4;
    color: var(--text-dim);
  }
  .opt.off .t,
  .opt.off .w,
  .opt.off .s {
    color: var(--text-faint);
  }
  .name {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 10px 12px;
  }
  .name label {
    font-size: var(--fs-xs);
    color: var(--text-dim);
    white-space: nowrap;
  }
  .name input {
    flex: 1;
    min-width: 0;
    height: 28px;
    padding: 0 10px;
    font: inherit;
    font-size: var(--fs-sm);
    color: var(--text);
    background: var(--panel-raised);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius);
  }
  .name input:focus-visible,
  .save:focus-visible {
    outline: 1px solid var(--text-dim);
    outline-offset: 2px;
  }
  .save {
    height: 28px;
    padding: 0 12px;
    font: 600 var(--fs-xs) / 1 var(--font-display);
    letter-spacing: 0.04em;
    text-transform: uppercase;
    color: var(--text-dim);
    background: transparent;
    border: 1px solid var(--line-strong);
    border-radius: var(--radius);
    cursor: pointer;
  }
  .save:hover {
    background: var(--panel-raised);
  }
  .foot {
    margin: 0;
    padding: 10px 12px;
    font-size: var(--fs-xs);
    color: var(--text-dim);
  }
</style>
