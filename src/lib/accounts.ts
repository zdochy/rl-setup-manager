import type { AccountInfo } from "./api";

/** The account to work on: the saved choice if it is still usable, or the only one there is. Never a guess. */
export function resolveChoice(list: AccountInfo[], saved: string | null): string | null {
  const usable = list.filter((a) => a.usable);
  if (saved && usable.some((a) => a.account === saved)) return saved;
  return list.length === 1 && usable.length === 1 ? usable[0].account : null;
}

/** Usable accounts, the most recently used first. */
export function byRecent(list: AccountInfo[]): AccountInfo[] {
  return list.filter((a) => a.usable).sort((a, b) => (b.last_modified ?? 0) - (a.last_modified ?? 0));
}

/** Usable accounts whose files are newer than the chosen one: the player may be on one of those. */
export function usedMoreRecently(list: AccountInfo[], selected: string | null): AccountInfo[] {
  const chosen = list.find((a) => a.account === selected);
  if (!chosen || chosen.last_modified == null) return [];
  const mine = chosen.last_modified;
  return byRecent(list).filter((a) => a.account !== selected && (a.last_modified ?? 0) > mine);
}

/** A name the player gives an account: trimmed, one line, at most 24 characters. Empty means no name. */
export function cleanName(raw: string): string {
  // eslint-disable-next-line no-control-regex
  return raw.replace(/[\u0000-\u001f\u007f]/g, " ").replace(/\s+/g, " ").trim().slice(0, 24).trim();
}

/** The saved names, read defensively: anything that is not an object of short strings is dropped. */
export function parseNames(json: string | null): Record<string, string> {
  const out: Record<string, string> = {};
  try {
    const v: unknown = json ? JSON.parse(json) : null;
    if (v && typeof v === "object" && !Array.isArray(v)) {
      for (const [k, n] of Object.entries(v)) if (typeof n === "string" && cleanName(n)) out[k] = cleanName(n);
    }
  } catch {
    // A damaged value: start without names.
  }
  return out;
}

/** "Account" names: the files hold no name, so a number per platform, in the order of the list. */
export function accountName(list: AccountInfo[], a: AccountInfo): string {
  const same = list.filter((x) => x.platform === a.platform);
  const p = a.platform.charAt(0).toUpperCase() + a.platform.slice(1);
  return same.length > 1 ? `${p} account ${same.indexOf(a) + 1}` : `${p} account`;
}

/** "Today 11:24", "Yesterday 22:15", "20 Dec", or "unknown". `secs` counts from 1970. */
export function activityLabel(secs: number | null, now = new Date()): string {
  if (secs == null) return "unknown";
  const d = new Date(secs * 1000);
  const day = (x: Date) => new Date(x.getFullYear(), x.getMonth(), x.getDate()).getTime();
  const time = d.toLocaleTimeString("en-GB", { hour: "2-digit", minute: "2-digit" });
  const diff = Math.round((day(now) - day(d)) / 86_400_000);
  if (diff === 0) return `Today ${time}`;
  if (diff === 1) return `Yesterday ${time}`;
  return d.toLocaleDateString("en-GB", { day: "numeric", month: "short" });
}
