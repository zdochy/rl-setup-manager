import { invoke, isTauri } from "@tauri-apps/api/core";

// Mirrors `src-tauri/src/api.rs`. The front names accounts, preset files and backups by the
// opaque strings the core gave it, never by a path.
export type FileInfo = { slot: number; tick: number | null; picked: boolean };
export type AccountInfo = {
  account: string;
  platform: string;
  usable: boolean;
  note: string;
  files: FileInfo[];
};
export type FieldView = { id: string; value: string; stored: boolean };
export type PresetInfo = { file: string; name: string; fields: number; problem: string | null };
export type DiffRow = { id: string; current: string; new: string };
export type SavedPreset = { file: string; path: string };
export type ApplyReport = { changed: number; backup: string };
export type BackupInfo = { id: string; files: number };

/** Errors from the core are plain sentences; anything else is shown as text too. */
export function message(e: unknown): string {
  return typeof e === "string" ? e : e instanceof Error ? e.message : "Something went wrong.";
}

function call<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  if (!isTauri()) return Promise.reject("Open the app window to use this (not a browser).");
  return invoke<T>(cmd, args);
}

export const api = {
  accounts: () => call<AccountInfo[]>("accounts"),
  current: (account: string) => call<FieldView[]>("current_settings", { account }),
  presets: () => call<PresetInfo[]>("presets"),
  saveCurrent: (account: string, name: string) =>
    call<SavedPreset>("save_current_as_preset", { account, name }),
  preview: (account: string, file: string) => call<DiffRow[]>("preview_preset", { account, file }),
  apply: (account: string, file: string) => call<ApplyReport>("apply_preset", { account, file }),
  backups: () => call<BackupInfo[]>("backups"),
  previewRestore: (id: string) => call<DiffRow[]>("preview_restore", { id }),
  restore: (id: string) => call<number>("restore_backup", { id }),
};
