import { test } from "node:test";
import assert from "node:assert/strict";
import { refilter } from "./refilter.mjs";

test("values outside the menu ranges are removed, the rest is kept", () => {
  const data = { players: [
    { id: "a", deadzone: { date: "2026-01-01", values: { deadzone: 0.9, dodgeDeadzone: 0.5, steeringSensitivity: 0.5, aerialSensitivity: 1.5 } } },
    { id: "b", deadzone: { values: { dodgeDeadzone: 0.05 } } },
    { id: "c" },
  ] };
  const { data: out, removed } = refilter(data);
  assert.deepEqual(out.players[0].deadzone.values, { dodgeDeadzone: 0.5, aerialSensitivity: 1.5 });
  assert.equal(out.players[0].deadzone.date, "2026-01-01");
  assert.equal(out.players[1].deadzone, undefined, "a section left empty goes away");
  assert.equal(removed.length, 3);
});
