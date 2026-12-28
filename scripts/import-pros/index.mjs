#!/usr/bin/env node
// Imports pro player settings from Liquipedia into data/pros.json (CC BY-SA 3.0).
//
//   npm run import:pros -- --players "Zen,Vatira"   only these pages
//   npm run import:pros -- --all                    every page using a settings table (slow: thousands of pages, run it rarely)
//
// Options: --out <file> (default data/pros.json), --cache <dir> (default scripts/import-pros/.cache).
// Re-runnable: responses are cached on disk, so a second run sends no request for pages already fetched.
import { mkdir, rename, writeFile } from "node:fs/promises";
import { dirname, resolve } from "node:path";
import { parseArgs } from "node:util";
import { LiquipediaClient } from "./client.mjs";
import { TABLES, normalizeTable } from "./schema.mjs";
import { findTemplates } from "./wikitext.mjs";

const WIKI = "https://liquipedia.net/rocketleague/";
const BATCH = 50; // MediaWiki maximum titles per query for anonymous clients
const here = dirname(new URL(import.meta.url).pathname);

const { values: opts } = parseArgs({
  options: {
    players: { type: "string" },
    all: { type: "boolean", default: false },
    out: { type: "string", default: resolve(here, "../../data/pros.json") },
    cache: { type: "string", default: resolve(here, ".cache") },
  },
});
if (!opts.players === !opts.all) {
  console.error('Give either --players "Name,Name" or --all.');
  process.exit(2);
}

const client = new LiquipediaClient({ cacheDir: opts.cache, log: (m) => console.error(m) });

async function pagesUsingSettingsTables() {
  const titles = new Set();
  for (const { template } of Object.values(TABLES)) {
    let cont = {};
    do {
      const { body } = await client.get({
        action: "query", list: "embeddedin", eititle: `Template:${template}`, einamespace: "0", eilimit: "500", ...cont,
      });
      for (const p of body.query.embeddedin) titles.add(p.title);
      cont = body.continue ? { eicontinue: body.continue.eicontinue } : {};
    } while (cont.eicontinue);
  }
  return [...titles].sort();
}

async function fetchPages(titles) {
  const pages = [];
  for (let i = 0; i < titles.length; i += BATCH) {
    // A large batch can come back in parts: pages without content then arrive after "rvcontinue".
    const byTitle = new Map();
    let cont = {};
    do {
      const { body, fetchedAt } = await client.get({
        action: "query", prop: "revisions", rvprop: "content|timestamp|ids", rvslots: "main", redirects: "1",
        titles: titles.slice(i, i + BATCH).join("|"), ...cont,
      });
      for (const p of body.query.pages) {
        if (p.revisions || !byTitle.has(p.title)) byTitle.set(p.title, { ...p, fetchedAt });
      }
      cont = body.continue?.rvcontinue ? { rvcontinue: body.continue.rvcontinue } : {};
    } while (cont.rvcontinue);
    pages.push(...byTitle.values());
  }
  return pages;
}

// "[[Team Vitality|Vitality]]" → "Team Vitality". Anything not plain text is dropped.
function plainName(raw) {
  if (!raw) return undefined;
  const v = raw.replace(/\[\[([^|\]]+)(\|[^\]]*)?\]\]/g, "$1").trim();
  return /^[\p{L}\p{N} .&'_-]{1,60}$/u.test(v) ? v : undefined;
}

function toPlayer(page, problems) {
  const rev = page.revisions?.[0];
  if (page.missing || !rev) {
    problems.push(`${page.title}: page not found`);
    return null;
  }
  const text = rev.slots.main.content;
  const [info] = findTemplates(text, "Infobox player");
  if (!info) {
    problems.push(`${page.title}: not a player page, skipped`);
    return null;
  }
  const player = {
    id: plainName(info.id) ?? page.title,
    team: plainName(info.team),
    page: {
      title: page.title,
      url: WIKI + encodeURIComponent(page.title.replace(/ /g, "_")),
      revisionId: rev.revid,
      revisionTimestamp: rev.timestamp,
      retrievedAt: page.fetchedAt,
    },
  };
  for (const [kind, { template }] of Object.entries(TABLES)) {
    const [params] = findTemplates(text, template);
    if (!params) continue;
    const { section, problems: p } = normalizeTable(kind, params);
    problems.push(...p.map((msg) => `${page.title}: ${msg}`));
    if (Object.keys(section.values).length) player[kind] = section;
  }
  if (!TABLES_KEYS.some((k) => player[k])) {
    problems.push(`${page.title}: no usable settings, skipped`);
    return null;
  }
  return player;
}
const TABLES_KEYS = Object.keys(TABLES);

const titles = opts.all ? await pagesUsingSettingsTables() : opts.players.split(",").map((t) => t.trim()).filter(Boolean);
const problems = [];
const players = (await fetchPages(titles)).map((p) => toPlayer(p, problems)).filter(Boolean);
players.sort((a, b) => a.id.localeCompare(b.id));

const data = {
  source: "Liquipedia Rocket League Wiki, " + WIKI,
  license: "CC BY-SA 3.0",
  licenseUrl: "https://creativecommons.org/licenses/by-sa/3.0/",
  attribution:
    "Player settings from Liquipedia (" + WIKI + "), licensed CC BY-SA 3.0. " +
    "Checked and normalized by RL Setup Manager: values outside the game's ranges were removed. " +
    "Each section keeps the date and source given on Liquipedia; each player keeps the page revision it was read from.",
  generatedAt: new Date().toISOString(),
  players,
};
await mkdir(dirname(opts.out), { recursive: true });
await writeFile(opts.out + ".tmp", JSON.stringify(data, null, 2) + "\n");
await rename(opts.out + ".tmp", opts.out);

console.error(`\n${players.length} players written to ${opts.out}`);
console.error(`${client.requests} request(s) sent to Liquipedia, the rest from cache.`);
if (problems.length) console.error(`${problems.length} problem(s):\n  ` + problems.join("\n  "));
