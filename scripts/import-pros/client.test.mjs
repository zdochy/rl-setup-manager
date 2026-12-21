import { test } from "node:test";
import assert from "node:assert/strict";
import { mkdtemp, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { LiquipediaClient, MIN_INTERVAL_MS, USER_AGENT, buildUrl } from "./client.mjs";

function setup(responses) {
  let clock = 0;
  const calls = [];
  const fetchImpl = async (url, init) => {
    calls.push({ url, init, at: clock });
    const r = responses.shift();
    return { ok: r.status === 200, status: r.status, json: async () => r.body };
  };
  return {
    calls,
    make: (cacheDir) =>
      new LiquipediaClient({ cacheDir, fetchImpl, now: () => clock, sleep: async (ms) => void (clock += ms) }),
  };
}

async function withDir(fn) {
  const dir = await mkdtemp(join(tmpdir(), "lp-"));
  try {
    await fn(dir);
  } finally {
    await rm(dir, { recursive: true, force: true });
  }
}

test("sends the identified User-Agent and asks for gzip", () =>
  withDir(async (dir) => {
    const { calls, make } = setup([{ status: 200, body: { query: {} } }]);
    await make(dir).get({ action: "query", titles: "A" });
    assert.equal(calls[0].init.headers["User-Agent"], USER_AGENT);
    assert.equal(calls[0].init.headers["Accept-Encoding"], "gzip");
  }));

test("never sends the same request twice, even from a new client", () =>
  withDir(async (dir) => {
    const { calls, make } = setup([{ status: 200, body: { query: { n: 1 } } }]);
    const first = await make(dir).get({ action: "query", titles: "A" });
    const second = await make(dir).get({ titles: "A", action: "query" });
    assert.equal(calls.length, 1);
    assert.equal(first.cached, false);
    assert.equal(second.cached, true);
    assert.deepEqual(second.body, first.body);
  }));

test("waits at least 2 seconds between requests", () =>
  withDir(async (dir) => {
    const { calls, make } = setup([1, 2, 3].map(() => ({ status: 200, body: {} })));
    const client = make(dir);
    for (const t of ["A", "B", "C"]) await client.get({ titles: t });
    assert.ok(calls[1].at - calls[0].at >= MIN_INTERVAL_MS);
    assert.ok(calls[2].at - calls[1].at >= MIN_INTERVAL_MS);
  }));

test("stops at once on 429 and does not cache it", () =>
  withDir(async (dir) => {
    const { calls, make } = setup([{ status: 429 }, { status: 200, body: { ok: 1 } }]);
    const client = make(dir);
    await assert.rejects(client.get({ titles: "A" }), /HTTP 429/);
    assert.equal(calls.length, 1);
    assert.deepEqual((await client.get({ titles: "A" })).body, { ok: 1 });
  }));

test("retries server errors after a long pause", () =>
  withDir(async (dir) => {
    const { calls, make } = setup([{ status: 503 }, { status: 200, body: { ok: 1 } }]);
    const res = await make(dir).get({ titles: "A" });
    assert.equal(calls.length, 2);
    assert.ok(calls[1].at - calls[0].at >= 30_000);
    assert.deepEqual(res.body, { ok: 1 });
  }));

test("fails on client errors and API errors", () =>
  withDir(async (dir) => {
    const { make } = setup([{ status: 404 }, { status: 200, body: { error: { code: "x", info: "bad" } } }]);
    const client = make(dir);
    await assert.rejects(client.get({ titles: "A" }), /HTTP 404/);
    await assert.rejects(client.get({ titles: "B" }), /API error x/);
  }));

test("builds stable URLs with JSON format v2", () => {
  assert.equal(buildUrl({ b: "2", a: "x y" }), buildUrl({ a: "x y", b: "2" }));
  assert.match(buildUrl({ a: "1" }), /format=json&formatversion=2/);
});
