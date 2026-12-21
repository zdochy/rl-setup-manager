import { invoke, isTauri } from "@tauri-apps/api/core";

// Mirrors `game::GameStatus` in the Rust core. Anything but "closed" blocks writes.
export type GameState = "closed" | "running" | "unknown";

const POLL_MS = 3000;

class GameWatcher {
  state = $state<GameState>("unknown");
  #timer: ReturnType<typeof setInterval> | undefined;

  async refresh() {
    if (!isTauri()) {
      this.state = "unknown";
      return;
    }
    try {
      this.state = await invoke<GameState>("game_status");
    } catch {
      this.state = "unknown";
    }
  }

  start() {
    this.refresh();
    this.#timer ??= setInterval(() => this.refresh(), POLL_MS);
  }

  stop() {
    clearInterval(this.#timer);
    this.#timer = undefined;
  }
}

export const game = new GameWatcher();
