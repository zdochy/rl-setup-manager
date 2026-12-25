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
