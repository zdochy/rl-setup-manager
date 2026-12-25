// Checks the account helpers (src/lib/accounts.ts): the app never picks an account behind the player's back.
import assert from "node:assert/strict";
import { test } from "node:test";
import { accountName, activityLabel, byRecent, cleanName, parseNames, resolveChoice, usedMoreRecently } from "../../src/lib/accounts.ts";

const acc = (account, last_modified, usable = true, platform = "epic") => ({
  account, platform, usable, note: "", files: [], last_modified, camera: null,
});
const four = [acc("a", 300), acc("b", 100), acc("c", 50, false), acc("d", 400)];

test("a saved choice is kept only while it is usable", () => {
  assert.equal(resolveChoice(four, "d"), "d");
  assert.equal(resolveChoice(four, "c"), null, "a refused account is never chosen");
  assert.equal(resolveChoice(four, "gone"), null);
});

test("several accounts: nothing is chosen for the player", () => {
  assert.equal(resolveChoice(four, null), null);
  assert.equal(resolveChoice([acc("a", 1), acc("b", 2)], null), null);
});

test("a single account needs no question; a single usable one next to a refused one still does", () => {
  assert.equal(resolveChoice([acc("a", 1)], null), "a");
  assert.equal(resolveChoice([acc("a", 1), acc("c", 2, false)], null), null);
  assert.equal(resolveChoice([acc("c", 2, false)], null), null);
});

test("accounts are listed most recent first, refused ones left out", () => {
  assert.deepEqual(byRecent(four).map((a) => a.account), ["d", "a", "b"]);
});

test("a hint names the accounts used more recently than the chosen one", () => {
  assert.deepEqual(usedMoreRecently(four, "a").map((a) => a.account), ["d"]);
  assert.deepEqual(usedMoreRecently(four, "d"), []);
  assert.deepEqual(usedMoreRecently(four, null), []);
  assert.deepEqual(usedMoreRecently([acc("a", null), acc("b", 5)], "a"), [], "no time, no claim");
});

test("accounts are numbered per platform; one alone has no number", () => {
  assert.equal(accountName(four, four[3]), "Epic account 4");
  assert.equal(accountName([acc("a", 1)], acc("a", 1)), "Epic account");
  const mixed = [acc("a", 1), acc("s", 2, true, "steam")];
  assert.equal(accountName(mixed, mixed[1]), "Steam account");
});

test("activity reads like words and never throws", () => {
  const now = new Date(2026, 11, 25, 12, 0, 0);
  const at = (y, mo, d, h, mi) => new Date(y, mo, d, h, mi).getTime() / 1000;
  assert.equal(activityLabel(at(2026, 11, 25, 11, 24), now), "Today 11:24");
  assert.equal(activityLabel(at(2026, 11, 24, 22, 15), now), "Yesterday 22:15");
  assert.equal(activityLabel(at(2026, 11, 20, 20, 33), now), "20 Dec");
  assert.equal(activityLabel(null, now), "unknown");
});

test("a name is one short clean line; damaged saved names are dropped", () => {
  assert.equal(cleanName("  Main \n account  "), "Main account");
  assert.equal(cleanName("x".repeat(40)).length, 24);
  assert.equal(cleanName("   "), "");
  assert.deepEqual(parseNames(JSON.stringify({ a: " Main ", b: "", c: 5 })), { a: "Main" });
  assert.deepEqual(parseNames("not json"), {});
  assert.deepEqual(parseNames("[1,2]"), {});
  assert.deepEqual(parseNames(null), {});
});
