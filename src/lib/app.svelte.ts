import { api, message, type AccountInfo } from "./api";
import { game } from "./game.svelte";

/** The accounts found in the game folder and the one the screens work on. */
class Accounts {
  list = $state<AccountInfo[]>([]);
  selected = $state<string | null>(null);
  error = $state<string | null>(null);
  loaded = $state(false);

  get current(): AccountInfo | undefined {
    return this.list.find((a) => a.account === this.selected);
  }

  /** Reads the account list; the core refuses while the game is not closed. */
  async load() {
    if (game.state !== "closed") return;
    try {
      this.list = await api.accounts();
      this.error = null;
      const ok = this.list.filter((a) => a.usable);
      if (!ok.some((a) => a.account === this.selected)) this.selected = ok[0]?.account ?? null;
    } catch (e) {
      this.error = message(e);
    } finally {
      this.loaded = true;
    }
  }

  label(a: AccountInfo): string {
    const same = this.list.filter((x) => x.platform === a.platform);
    const n = same.indexOf(a) + 1;
    const p = a.platform.charAt(0).toUpperCase() + a.platform.slice(1);
    return same.length > 1 ? `${p} account ${n}` : `${p} account`;
  }
}

export const accounts = new Accounts();
