// Minimal client for the Liquipedia MediaWiki API (api.php), following its terms of use:
// identified User-Agent, gzip, at most one request every 2 seconds, and a disk cache so the
// same request is never sent twice. See https://liquipedia.net/api-terms-of-use
import { createHash } from "node:crypto";
import { mkdir, readFile, rename, writeFile } from "node:fs/promises";
import { join } from "node:path";

export const API_URL = "https://liquipedia.net/rocketleague/api.php";
export const USER_AGENT =
  "RLSetupManager-ProImport/0.1 (https://github.com/zdochy/rl-setup-manager; contact: https://github.com/zdochy/rl-setup-manager/issues)";
export const MIN_INTERVAL_MS = 2000;
// Server errors are retried. A 429 is never retried: repeated 429s can turn into an IP ban.
const RETRY_DELAYS_MS = [30_000, 60_000, 120_000];

export function buildUrl(params) {
  const all = { ...params, format: "json", formatversion: "2" };
  const query = Object.keys(all)
    .sort()
    .map((k) => `${encodeURIComponent(k)}=${encodeURIComponent(all[k])}`)
    .join("&");
  return `${API_URL}?${query}`;
}

export class LiquipediaClient {
  #last = -Infinity;

  constructor({ cacheDir, fetchImpl = fetch, now = Date.now, sleep = (ms) => new Promise((r) => setTimeout(r, ms)), log = () => {} }) {
    this.cacheDir = cacheDir;
    this.fetch = fetchImpl;
    this.now = now;
    this.sleep = sleep;
    this.log = log;
    this.requests = 0;
  }

  #cachePath(url) {
    return join(this.cacheDir, createHash("sha256").update(url).digest("hex") + ".json");
  }

  async #throttle() {
    const wait = this.#last + MIN_INTERVAL_MS - this.now();
    if (wait > 0) await this.sleep(wait);
    this.#last = this.now();
  }

  /** Returns { url, fetchedAt, body, cached }. Cached responses are reused, never refetched. */
  async get(params) {
    const url = buildUrl(params);
    const path = this.#cachePath(url);
    try {
      const hit = JSON.parse(await readFile(path, "utf8"));
      if (hit.url === url) return { ...hit, cached: true };
    } catch {
      // not cached yet
    }

    for (let attempt = 0; ; attempt++) {
      await this.#throttle();
      this.requests++;
      this.log(`GET ${url}`);
      const res = await this.fetch(url, { headers: { "User-Agent": USER_AGENT, "Accept-Encoding": "gzip" } });
      if (res.ok) {
        const body = await res.json();
        if (body.error) throw new Error(`API error ${body.error.code}: ${body.error.info}`);
        const entry = { url, fetchedAt: new Date(this.now()).toISOString(), body };
        await mkdir(this.cacheDir, { recursive: true });
        await writeFile(path + ".tmp", JSON.stringify(entry));
        await rename(path + ".tmp", path);
        return { ...entry, cached: false };
      }
      if (res.status === 429) throw new Error(`HTTP 429 (rate limited) for ${url}. Stopped; wait before running again.`);
      const retryable = res.status >= 500;
      if (!retryable || attempt >= RETRY_DELAYS_MS.length) throw new Error(`HTTP ${res.status} for ${url}`);
      this.log(`HTTP ${res.status}, waiting ${RETRY_DELAYS_MS[attempt] / 1000} s before retrying`);
      await this.sleep(RETRY_DELAYS_MS[attempt]);
    }
  }
}
