<script lang="ts">
  import { api, message, type BackupInfo, type RestorePreview } from "#lib/api.ts";
  import { accounts } from "#lib/app.svelte.ts";
  import { game } from "#lib/game.svelte.ts";
  import { backupLabel } from "#lib/labels.ts";
  import { backupNote, canRestore, chooseBackup, restoreNotice } from "#lib/restore.ts";
  import Button from "#lib/components/Button.svelte";
  import Dialog from "#lib/components/Dialog.svelte";
  import DiffTable from "#lib/components/DiffTable.svelte";
  import KeyGuard from "#lib/components/KeyGuard.svelte";
  import EmptyState from "#lib/components/EmptyState.svelte";
  import PageHeader from "#lib/components/PageHeader.svelte";
  import Panel from "#lib/components/Panel.svelte";

  let list = $state<BackupInfo[] | null>(null);
  let listError = $state<string | null>(null);
  /** The backup the player clicked; until then the screen follows the chosen account. */
  let picked = $state<string | null>(null);
  let preview = $state<RestorePreview | null>(null);
  let rowsError = $state<string | null>(null);
  let confirming = $state(false);
  let busy = $state(false);
  let done = $state<number | null>(null);
  let ack = $state(false);

  const closed = $derived(game.state === "closed");
  const selected = $derived(chooseBackup(list ?? [], picked, accounts.selected));
  const chosen = $derived(list?.find((b) => b.id === selected));
  const rows = $derived(preview?.rows ?? []);
  const owner = $derived(chosen ? accounts.namesOf(chosen.accounts) : "");
  /** The backup of another account than the one at the top: legitimate, but never silent. */
  const foreign = $derived(
    chosen && accounts.current && !chosen.accounts.includes(accounts.current.account)
      ? `This backup belongs to ${owner}, not to ${accounts.label(accounts.current)}, the account chosen at the top.`
      : "",
  );

  async function load() {
    try {
      list = await api.backups();
      listError = null;
    } catch (e) {
      listError = message(e);
    }
  }

  let asked = 0;
  async function loadPreview(id: string) {
    // Only the last question counts: a late answer must not replace what the player checks.
    const turn = ++asked;
    // What was checked was the previous preview.
    preview = null;
    ack = false;
    rowsError = null;
    try {
      const r = await api.previewRestore(id);
      if (turn === asked) preview = r;
    } catch (e) {
      if (turn === asked) rowsError = message(e);
    }
  }

  $effect(() => {
    load();
  });
  $effect(() => {
    // Re-read the comparison when the choice changes or the game closes.
    void closed;
    if (selected && closed) loadPreview(selected);
  });

  /** Opens the confirmation on the backup shown now, whatever the account does meanwhile. */
  function confirm() {
    picked = selected;
    done = null;
    ack = false;
    confirming = true;
  }

  async function restore() {
    if (!selected || !canRestore({ closed, busy, ack, preview })) return;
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
    if (selected && closed) loadPreview(selected);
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
                <button class="pick" onclick={() => (picked = b.id)} aria-current={b.id === selected}>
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

    <Panel title={chosen ? `${owner}, ${backupLabel(chosen.id)}` : ""}>
      {#if foreign}<p class="lead">{foreign}</p>{/if}
      {#if !closed}
        <p class="faint">Close Rocket League to compare this backup with your game.</p>
      {:else if rowsError}
        <p class="error">{rowsError}</p>
      {:else if preview === null}
        <p class="faint">Reading your files</p>
      {:else}
        {#if restoreNotice(preview)}<p class="dim">{restoreNotice(preview)}</p>{/if}
        {#if rows.length}
          <p class="lead">Restoring this backup makes {rows.length} changes:</p>
          <DiffTable {rows} />
        {/if}
      {/if}
      <div class="restore">
        <span class="note">{blocked || backupNote(preview)}</span>
        <Button variant="primary" disabled={!closed || !chosen || preview === null || preview.identical} onclick={confirm}>
          Preview restore
        </Button>
      </div>
    </Panel>
  </div>
{/if}

{#if confirming && chosen}
  <Dialog
    title={`Restore ${owner} to ${backupLabel(chosen.id)}`}
    lead={done !== null ? `${done} files restored.` : `${preview?.files ?? chosen.files} files go back to how they were. ${rows.length} changes.`}
    onclose={close}
    {busy}
  >
    {#if done !== null}
      <p class="dim">{backupNote(preview, true)}</p>
    {:else if preview}
      {#if foreign}<p>{foreign}</p>{/if}
      {#if preview.live !== "readable"}<p>{restoreNotice(preview)}</p>{/if}
      <KeyGuard {rows} whole bind:ack />
      {#if rows.length}<DiffTable {rows} />{/if}
    {/if}
    {#if rowsError}<p class="error">{rowsError}</p>{/if}
    {#snippet footer()}
      {#if done !== null}
        <span class="grow"></span>
        <Button variant="primary" onclick={close}>Close</Button>
      {:else}
        <span class="note grow">{blocked || backupNote(preview)}</span>
        <Button disabled={busy} onclick={close}>Cancel</Button>
        <Button variant="primary" disabled={!canRestore({ closed, busy, ack, preview })} onclick={restore}>Restore this backup</Button>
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
