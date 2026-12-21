import { test } from "node:test";
import assert from "node:assert/strict";
import { findTemplates } from "./wikitext.mjs";

const page = `{{Infobox player
|id=Sample
|team=[[Sample Team|ST]]
|links={{Flag|fr}}
}}
==Settings==
{{Camera settings table
|date=2026-01-02
|fov=110 <!-- hidden note -->
|Stiffness = 0.45
|ref=https://example.com/replay#settings
}}
{{camera_settings_table|fov=105}}
{{Camera settings table extra|fov=1}}`;

test("reads named parameters, trims them and lowercases keys", () => {
  const [cam] = findTemplates(page, "Camera settings table");
  assert.deepEqual(cam, { date: "2026-01-02", fov: "110", stiffness: "0.45", ref: "https://example.com/replay#settings" });
});

test("matches underscores and case, but not longer template names", () => {
  const all = findTemplates(page, "Camera settings table");
  assert.equal(all.length, 2);
  assert.equal(all[1].fov, "105");
});

test("keeps nested templates and links inside a value", () => {
  const [info] = findTemplates(page, "Infobox player");
  assert.equal(info.team, "[[Sample Team|ST]]");
  assert.equal(info.links, "{{Flag|fr}}");
});

test("ignores unclosed templates", () => {
  assert.deepEqual(findTemplates("{{Camera settings table|fov=1", "Camera settings table"), []);
});
