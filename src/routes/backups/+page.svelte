<script lang="ts">
  import { api, message, type BackupInfo, type DiffRow } from "$lib/api";
  import { accounts } from "$lib/app.svelte";
  import { game } from "$lib/game.svelte";
  import { backupLabel } from "$lib/labels";
  import Button from "$lib/components/Button.svelte";
  import Dialog from "$lib/components/Dialog.svelte";
  import DiffTable from "$lib/components/DiffTable.svelte";
  import KeyGuard from "$lib/components/KeyGuard.svelte";
  import EmptyState from "$lib/components/EmptyState.svelte";
  import PageHeader from "$lib/components/PageHeader.svelte";
  import Panel from "$lib/components/Panel.svelte";

  let list = $state<BackupInfo[] | null>(null);
  let listError = $state<string | null>(null);
  let selected = $state<string | null>(null);
  let rows = $state<DiffRow[] | null>(null);
  let rowsError = $state<string | null>(null);
  let confirming = $state(false);
  let busy = $state(false);
  let done = $state<number | null>(null);
  let ack = $state(false);

  const closed = $derived(game.state === "closed");
  const chosen = $derived(list?.find((b) => b.id === selected));

  async function load() {
    try {
      list = await api.backups();
      listError = null;
      if (!list.some((b) => b.id === selected)) selected = list[0]?.id ?? null;
    } catch (e) {
      listError = message(e);
    }
  }

  async function loadRows(id: string) {
    rows = null;
    rowsError = null;
    try {
      const r = await api.previewRestore(id);
      if (id === selected) rows = r;
    } catch (e) {
      if (id === selected) rowsError = message(e);
    }
  }

  $effect(() => {
    load();
  });
  $effect(() => {
    // Re-read the comparison when the choice changes or the game closes.
    void closed;
    if (selected && closed) loadRows(selected);
  });

  async function restore() {
    if (!selected || busy) return;
    busy = true;
    rowsError = null;
    try {
      done = await api.restore(selected);
      await load();
    } catch (e) {
      rowsError = message(e);
      confirming = false;
    }
    busy = false;
  }

  function close() {
    confirming = false;
    done = null;
    ack = false;
    if (selected) loadRows(selected);
  }

  const blocked = $derived(
    game.state === "running"
      ? "Rocket League is running. Close it, then restore."
      : game.state === "unknown"
        ? "Can't tell if the game is running. Restart the app, then try again."
        : "",
  );
</script>

<PageHeader title="Backups" lead="Taken before every apply and every restore. Kept in Documents\RL Setup Manager\backups." />

{#if listError}
  <Panel><p class="error">{listError}</p></Panel>
{:else if list === null}
  <p class="faint">Loading</p>
{:else if list.length === 0}
  <Panel><EmptyState icon="backup" title="No backups yet">A backup of your settings files is taken before the first change.</EmptyState></Panel>
{:else}
  <div class="split">
    <Panel>
      <table>
        <thead><tr><th>Taken</th><th>Account</th><th class="num">Files</th><th class="num">Folder</th></tr></thead>
        <tbody>
          {#each list as b (b.id)}
            <tr class={{ sel: b.id === selected }}>
              <td>
                <button class="pick" onclick={() => (selected = b.id)} aria-current={b.id === selected}>
                  {backupLabel(b.id)}
                </button>
              </td>
              <td class="dim">{accounts.namesOf(b.accounts)}</td>
              <td class="num dim">{b.files}</td>
              <td class="num id">{b.id}</td>
            </tr>
          {/each}
        </tbody>
      </table>
    </Panel>

    <Panel title={chosen ? backupLabel(chosen.id) : ""}>
      {#if !closed}
        <p class="faint">Close Rocket League to compare this backup with your game.</p>
      {:else if rowsError}
        <p class="error">{rowsError}</p>
      {:else if rows === null}
        <p class="faint">Reading your files</p>
      {:else if rows.length === 0}
        <p class="dim">Your game already matches this backup. Nothing would change.</p>
      {:else}
        <p class="lead">Restoring this backup makes {rows.length} changes:</p>
        <DiffTable {rows} />
      {/if}
      <div class="restore">
        <span class="note">{blocked || "Your current files are backed up first, so a restore can be undone."}</span>
        <Button variant="primary" disabled={!closed || !chosen || rows === null} onclick={() => (confirming = true)}>
          Preview restore
        </Button>
      </div>
    </Panel>
  </div>
{/if}

{#if confirming && chosen}
  <Dialog
    title={`Restore ${backupLabel(chosen.id)}`}
    lead={done !== null ? `${done} files restored.` : `${chosen.files} files go back to how they were. ${rows?.length ?? 0} changes.`}
    onclose={close}
    {busy}
  >
    {#if done !== null}
      <p class="dim">Your files from before the restore were backed up first.</p>
    {:else if rows?.length}
      <KeyGuard {rows} whole bind:ack />
      <DiffTable {rows} />
    {/if}
    {#if rowsError}<p class="error">{rowsError}</p>{/if}
    {#snippet footer()}
      {#if done !== null}
        <span class="grow"></span>
        <Button variant="primary" onclick={close}>Close</Button>
      {:else}
        <span class="note grow">{blocked || "A backup of the current files is taken first."}</span>
        <Button onclick={close}>Cancel</Button>
        <Button variant="primary" disabled={!closed || busy || !!rows?.length && !ack} onclick={restore}>Restore this backup</Button>
      {/if}
    {/snippet}
  </Dialog>
{/if}

<style>
  .split {
    display: grid;
    grid-template-columns: 1fr 380px;
    gap: 20px;
    align-items: start;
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
    height: 44px;
    padding: 0 16px;
    border-bottom: 1px solid var(--line-soft);
  }
  tr:last-child td {
    border-bottom: 0;
  }
  tr:hover td,
  tr.sel td {
    background: var(--panel-raised);
  }
  .num {
    text-align: right;
  }
  .dim {
    color: var(--text-dim);
  }
  .faint {
    color: var(--text-faint);
  }
  .id {
    font-size: var(--fs-xs);
    color: var(--text-faint);
  }
  .pick {
    padding: 0;
    font: inherit;
    font-weight: 500;
    color: var(--text);
    background: none;
    border: 0;
    cursor: pointer;
  }
  .pick:focus-visible {
    outline: 1px solid var(--text-dim);
    outline-offset: 4px;
  }
  .lead {
    margin: 0 0 8px;
    font-size: var(--fs-xs);
    color: var(--text-dim);
  }
  .restore {
    display: flex;
    flex-direction: column;
    gap: 12px;
    margin-top: 16px;
    padding-top: 16px;
    border-top: 1px solid var(--line);
  }
  .note {
    font-size: var(--fs-xs);
    color: var(--text-dim);
  }
  .grow {
    flex: 1;
  }
  .error {
    margin: 0;
    font-size: var(--fs-xs);
    color: var(--danger);
  }
</style>
