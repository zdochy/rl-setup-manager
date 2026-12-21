import { test } from "node:test";
import assert from "node:assert/strict";
import { normalizeTable } from "./schema.mjs";

test("keeps valid camera values with their date and source", () => {
  const { section, problems } = normalizeTable("camera", {
    date: "2026-02-12", fov: "110", angle: "-3.0", stiffness: "0.35", ballcam: "toggle", camerashake: "No",
    ref: "https://example.com/r#settings",
  });
  assert.deepEqual(section, {
    values: { fov: 110, angle: -3, stiffness: 0.35, ballCamera: "Toggle", cameraShake: false },
    date: "2026-02-12",
    source: "https://example.com/r#settings",
  });
  assert.deepEqual(problems, []);
});

test("drops out-of-range, malformed and unknown values and reports them", () => {
  const { section, problems } = normalizeTable("camera", {
    fov: "170", stiffness: "1e3", distance: "270; drop table", mystery: "1", height: "",
  });
  assert.deepEqual(section.values, {});
  assert.equal(problems.length, 4);
});

test("rejects scripts and odd characters in bindings", () => {
  const { section, problems } = normalizeTable("controls", {
    controller: "PlayStation", jump: "cross", boost: "<script>x</script>", air_roll: "r1",
  });
  assert.deepEqual(section.values, { device: "playstation", jump: "cross", airRoll: "r1" });
  assert.equal(problems.length, 1);
});

test("reads keyboard keys, glyph arrows and paddles", () => {
  const { section, problems } = normalizeTable("controls", {
    controller: "kbm", powerslide: "⇧ Left Shift", throttle: "↑ Arrow", boost: "/", jump: "Left Paddle (DPAD Right)",
  });
  assert.deepEqual(section.values, {
    device: "kbm", powerslide: "left shift", throttle: "up arrow", boost: "/", jump: "left paddle (dpad right)",
  });
  assert.deepEqual(problems, []);
});

test("reads wiki links, inside sources, short dates and leading-dot numbers", () => {
  const cam = normalizeTable("camera", { date: "2026-2-8", stiffness: ".25", ref: "[https://example.com/a Some label]" });
  assert.deepEqual(cam.section, { values: { stiffness: 0.25 }, date: "2026-02-08", source: "https://example.com/a" });
  const dz = normalizeTable("deadzone", { shape: "Square", ref: "{{inside source|date=2019-07-02}}" });
  assert.deepEqual(dz.section, { values: { shape: "Square" }, source: "Liquipedia inside source" });
  const ctl = normalizeTable("controls", { jump: "cross", insidesource: "yes", ref2: "https://example.com/b" });
  assert.deepEqual(ctl.section, { values: { jump: "cross" }, source: "Liquipedia inside source" });
  assert.deepEqual([...cam.problems, ...dz.problems, ...ctl.problems], []);
});

test("rejects non-web sources and impossible dates", () => {
  const { section, problems } = normalizeTable("deadzone", { date: "2026-13-45", ref: "javascript:alert(1)", deadzone: "0.07" });
  assert.deepEqual(section, { values: { deadzone: 0.07 } });
  assert.equal(problems.length, 2);
});
