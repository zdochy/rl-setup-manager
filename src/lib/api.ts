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
  /** Newest file time, seconds since 1970 (it also moves when we write). */
  last_modified: number | null;
  /** "FOV 110, distance 300", to recognise the account. */
  camera: string | null;
};
export type FieldView = { id: string; value: string; stored: boolean; default: string | null };
export type CategoryInfo = { id: string; label: string };
export type CategoryCount = { category: string; fields: number };
export type PresetInfo = {
  file: string;
  name: string;
  fields: number;
  categories: CategoryCount[];
  problem: string | null;
  account: string | null;
};
export type MixChoice = { category: string; preset: string | null };
export type MixGroup = {
  category: string;
  preset: string;
  name: string;
  rows: DiffRow[];
  saved: number | null;
  older_than_game: boolean;
};
export type DiffRow = { id: string; label: string | null; current: string; new: string };
export type SavedPreset = { file: string; path: string };
export type BindRow = { action: string; key: string; action_label: string; key_label: string };
export type BindingsView = { keyboard: BindRow[]; controller: BindRow[] };
export type ShareCode = { code: string; chars: number; categories: CategoryCount[] };
export type ImportReview = {
  categories: CategoryCount[];
  fields: number;
  clamped: { id: string; from: string; to: string }[];
  chars: number;
};
export type ApplyReport = { changed: number; backup: string };
export type BackupInfo = { id: string; files: number; accounts: string[] };

export type ProCamera = {
  fov: number | null;
  distance: number | null;
  height: number | null;
  angle: number | null;
  stiffness: number | null;
  swivel_speed: number | null;
  transition_speed: number | null;
};
export type ProInput = "playstation" | "xbox" | "keyboard" | null;
export type ProRow = {
  id: string;
  key: string;
  team: string | null;
  input: ProInput;
  camera: ProCamera;
  camera_date: string | null;
};
export type ProPage = { all: number; total: number; rows: ProRow[] };
export type ProPlayer = {
  id: string;
  team: string | null;
  input: ProInput;
  page_title: string;
  page_revision: number | null;
  page_edited: string | null;
  read_at: string | null;
  camera: ProCamera;
  ball_camera: string | null;
  camera_shake: boolean | null;
  camera_date: string | null;
  camera_has_source: boolean;
  deadzone: {
    shape: string | null;
    deadzone: number | null;
    dodge_deadzone: number | null;
    steering_sensitivity: number | null;
    aerial_sensitivity: number | null;
  } | null;
  deadzone_date: string | null;
  deadzone_has_source: boolean;
  buttons: { action: string; key: string }[];
  buttons_has_source: boolean;
};
export type CameraRow = { label: string; game: string | null; pro: string; differs: boolean };
export type LinkInfo = { domain: string; direct: boolean };
export type ProLink = "page" | "camera" | "deadzone" | "controls";

/** `rows` lists our settings only; `identical` tells if the files themselves already match. */
export type RestorePreview = {
  rows: DiffRow[];
  files: number;
  live: "readable" | "damaged" | "missing";
  identical: boolean;
};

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
  categories: () => call<CategoryInfo[]>("categories"),
  saveCurrent: (account: string, name: string, categories: string[] | null = null) =>
    call<SavedPreset>("save_current_as_preset", { account, name, categories }),
  previewMix: (account: string, choices: MixChoice[]) =>
    call<MixGroup[]>("preview_mix", { account, choices }),
  applyMix: (account: string, choices: MixChoice[]) =>
    call<ApplyReport>("apply_mix", { account, choices }),
  preview: (account: string, file: string) => call<DiffRow[]>("preview_preset", { account, file }),
  apply: (account: string, file: string) => call<ApplyReport>("apply_preset", { account, file }),
  backups: () => call<BackupInfo[]>("backups"),
  previewRestore: (id: string) => call<RestorePreview>("preview_restore", { id }),
  restore: (id: string) => call<number>("restore_backup", { id }),
  bindings: (account: string) => call<BindingsView>("bindings", { account }),
  shareCode: (file: string, categories: string[] | null) =>
    call<ShareCode>("share_code", { file, categories }),
  importCheck: (code: string) => call<ImportReview>("import_check", { code }),
  importSave: (code: string, name: string) => call<SavedPreset>("import_save", { code, name }),
  prosList: (query: string, input: string | null, onlyDeadzone: boolean, offset: number, limit: number) =>
    call<ProPage>("pros_list", { query, input, onlyDeadzone, offset, limit }),
  proPlayer: (id: string) => call<ProPlayer>("pro_player", { id }),
  proCameraCompare: (account: string, id: string) =>
    call<CameraRow[]>("pro_camera_compare", { account, id }),
  proToPreset: (account: string, id: string, name: string) =>
    call<SavedPreset>("pro_to_preset", { account, id, name }),
  proLinkInfo: (id: string, which: ProLink) => call<LinkInfo>("pro_link_info", { id, which }),
  openProLink: (id: string, which: ProLink, confirmed = false) =>
    call<void>("open_pro_link", { id, which, confirmed }),
};
