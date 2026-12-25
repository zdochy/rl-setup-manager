// Checks the front's text helpers (src/lib/labels.ts): what the player reads in previews.
import assert from "node:assert/strict";
import { test } from "node:test";
import { backupDate, backupLabel, categoryIcon, labelOf, shown } from "../../src/lib/labels.ts";

test("values read like words", () => {
  assert.equal(shown("(default)"), "default");
  assert.equal(shown("true"), "On");
  assert.equal(shown("false"), "Off");
  assert.equal(shown("CameraSettingsPreset_Custom"), "Custom");
  assert.equal(shown("1920x1080"), "1920x1080");
  assert.equal(shown("108"), "108");
  assert.equal(shown("Q"), "Q");
});

test("setting ids give a name and a category, unknown ones never throw", () => {
  assert.deepEqual(labelOf("TAGame.ProfileCameraSave_TA/Camera/FOV"), { name: "Field of view", category: "Camera" });
  assert.equal(labelOf("TAGame.ProfileCameraSave_TA/CameraKBM/bFreeLookSmoothing").name, "Free-look smoothing (keyboard)");
  assert.equal(labelOf("TAGame.ProfileControlsSave_TA/ForceFeedbackMode").category, "Controller");
  assert.equal(labelOf("TAGame.GameplaySettingsSave_TA/PickupActivationBuffer").category, "Gameplay");
  assert.deepEqual(labelOf("Evil.Class/Whatever"), { name: "Whatever", category: "Other" });
  assert.equal(labelOf("").category, "Other");
});

test("category ids map to icons", () => {
  assert.equal(categoryIcon("keyboard-mouse"), "keyboard");
  assert.equal(categoryIcon("controller"), "controller");
  assert.equal(categoryIcon("gameplay"), "gameplay");
  assert.equal(categoryIcon("anything-else"), "gameplay");
});

test("backup ids are UTC date-times and bad ids stay readable", () => {
  assert.equal(backupDate("20261223-101530").toISOString(), "2026-12-23T10:15:30.000Z");
  assert.equal(backupDate("../x"), null);
  assert.equal(backupLabel("not-an-id"), "not-an-id");
  assert.match(backupLabel("20200101-000000"), /1 Jan/);
});

import { glyph, isOld, num, proDate, proInput, slug } from "../../src/lib/labels.ts";

test("pro dates and ages", () => {
  assert.equal(proDate("2021-11-16"), "Nov 2021");
  assert.equal(proDate("2021-11-16", true), "16 Nov 2021");
  assert.equal(proDate("nonsense"), "unknown");
  assert.equal(proDate("2021-13-01"), "unknown");
  assert.equal(proDate(null), "unknown");
  const now = new Date(2026, 11, 25);
  assert.equal(isOld("2024-11-30", now), true);
  assert.equal(isOld("2024-12-01", now), false);
  assert.equal(isOld("2024-10-01", now), true);
  assert.equal(isOld("2018-08-01", now), true);
  assert.equal(isOld("junk", now), false);
});

test("pro table cells", () => {
  assert.equal(num(110), "110");
  assert.equal(num(-3), "-3");
  assert.equal(num(0.4, 2), "0.40");
  assert.equal(num(null), "-");
  assert.equal(num(Number.NaN), "-");
  assert.equal(proInput("xbox"), "Xbox pad");
  assert.equal(proInput(null), "Not listed");
  assert.equal(proInput("evil"), "Not listed");
});

test("file name suggestions are safe", () => {
  assert.equal(slug(".limbo"), "limbo");
  assert.equal(slug("0ver Zer0"), "0ver-zer0");
  assert.equal(slug("../../x"), "x");
  assert.equal(slug("\u00c9clair"), "eclair");
  assert.equal(slug("nul"), "nul"); // the core refuses it; the box only suggests
  assert.equal(slug("\ufffd\ufffd"), "");
  assert.ok(slug("a".repeat(200)).length <= 40);
});

test("buttons and keys are shown as keycaps", () => {
  assert.equal(glyph("r2"), "R2");
  assert.equal(glyph("lmb"), "LMB");
  assert.equal(glyph("e"), "E");
  assert.equal(glyph("left shift"), "Left shift");
  assert.equal(glyph("triangle"), "Triangle");
  assert.equal(glyph(""), "");
});
