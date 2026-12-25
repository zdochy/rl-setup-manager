import { accountName, byRecent, resolveChoice, usedMoreRecently } from "./accounts";
import { api, message, type AccountInfo } from "./api";
import { game } from "./game.svelte";

const SAVED = "rlsm.account";

/** The accounts found in the game folder and the one the screens work on. */
class Accounts {
  list = $state<AccountInfo[]>([]);
  selected = $state<string | null>(null);
  error = $state<string | null>(null);
  loaded = $state(false);
  menuOpen = $state(false);

  get current(): AccountInfo | undefined {
    return this.list.find((a) => a.account === this.selected);
  }

  /** The player has to pick one: several accounts, none chosen yet. Nothing is shown or written before. */
  get needsChoice(): boolean {
    return this.loaded && !this.error && this.selected === null && this.list.some((a) => a.usable);
  }

  /** Other accounts whose files are newer than the chosen one. */
  get newer(): AccountInfo[] {
    return usedMoreRecently(this.list, this.selected);
  }

  get recent(): AccountInfo[] {
    return byRecent(this.list);
  }

  /** Reads the account list; the core refuses while the game is not closed. */
  async load() {
    if (game.state !== "closed") return;
    try {
      this.list = await api.accounts();
      this.error = null;
      this.selected = resolveChoice(this.list, this.selected ?? saved());
    } catch (e) {
      this.error = message(e);
    } finally {
      this.loaded = true;
    }
  }

  /** The player's choice, remembered on this PC only. */
  choose(account: string) {
    if (!this.list.some((a) => a.account === account && a.usable)) return;
    this.selected = account;
    this.menuOpen = false;
    try {
      localStorage.setItem(SAVED, account);
    } catch {
      // Storage refused: the choice lasts until the app closes.
    }
  }

  label(a: AccountInfo): string {
    return accountName(this.list, a);
  }

  /** "Epic account 4" for the ids a backup holds; an id we no longer see reads "Unknown account". */
  namesOf(ids: string[]): string {
    const names = ids.map((id) => {
      const a = this.list.find((x) => x.account === id);
      return a ? this.label(a) : "Unknown account";
    });
    return names.length ? names.join(", ") : "Unknown account";
  }
}

function saved(): string | null {
  try {
    return localStorage.getItem(SAVED);
  } catch {
    return null;
  }
}

export const accounts = new Accounts();
