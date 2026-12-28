import type { BackupInfo, RestorePreview } from "./api";

/** The backup to show: the player's pick, else the newest of the chosen account, else the newest. */
export function chooseBackup(list: BackupInfo[], picked: string | null, account: string | null): string | null {
  if (list.some((b) => b.id === picked)) return picked;
  const mine = list.find((b) => account !== null && b.accounts.includes(account));
  return (mine ?? list[0])?.id ?? null;
}

/** A restore puts whole files back, so the box is needed even when no setting of ours changes. */
export function canRestore(s: { closed: boolean; busy: boolean; ack: boolean; preview: RestorePreview | null }): boolean {
  return s.closed && !s.busy && s.ack && s.preview !== null && !s.preview.identical;
}

/** What the list of changes alone does not say; "" when it says it all. */
export function restoreNotice(p: RestorePreview): string {
  if (p.identical) return "Your game files already are this backup. There is nothing to restore.";
  if (p.live === "missing") return "This account has no save files in the game folder. A restore puts them back.";
  if (p.live === "damaged")
    return "A save file of this account is damaged, so some changes may not be listed. You can still restore. The damaged file is kept in the backups folder, but the app can't put it back.";
  if (!p.rows.length)
    return "Your settings already match this backup, but a restore puts the whole save file back. Anything the game saved since is rolled back too.";
  return "";
}

/** Whether the current files are backed up first: with no file left there is nothing to keep. */
export function backupNote(p: RestorePreview | null, done = false): string {
  if (p?.live === "missing") return done ? "There was no file to back up first." : "There is no current file to back up.";
  return done ? "Your files from before the restore were backed up first." : "Your current files are backed up first.";
}
