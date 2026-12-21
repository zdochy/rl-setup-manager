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

test("rejects non-web sources and impossible dates", () => {
  const { section, problems } = normalizeTable("deadzone", { date: "2026-13-45", ref: "javascript:alert(1)", deadzone: "0.07" });
  assert.deepEqual(section, { values: { deadzone: 0.07 } });
  assert.equal(problems.length, 2);
});
