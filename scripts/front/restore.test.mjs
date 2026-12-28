// Checks what the Backups screen decides before a restore (src/lib/restore.ts).
import assert from "node:assert/strict";
import { test } from "node:test";
import { backupNote, canRestore, chooseBackup, restoreNotice } from "../../src/lib/restore.ts";

const backup = (id, ...accounts) => ({ id, files: 2, accounts });
const preview = (over = {}) => ({ rows: [], files: 2, live: "readable", identical: false, ...over });
const ready = { closed: true, busy: false, ack: true, preview: preview() };

test("the newest backup of the chosen account comes first, not the newest of all", () => {
  const list = [backup("3", "other"), backup("2", "mine"), backup("1", "mine")];
  assert.equal(chooseBackup(list, null, "mine"), "2");
  assert.equal(chooseBackup(list, "1", "mine"), "1", "the player's own pick stays");
  assert.equal(chooseBackup(list, "gone", "mine"), "2");
  assert.equal(chooseBackup(list, null, "nobody"), "3");
  assert.equal(chooseBackup(list, null, null), "3");
  assert.equal(chooseBackup([], null, "mine"), null);
});

test("a restore always needs the box, even when no setting changes", () => {
  assert.equal(canRestore(ready), true);
  assert.equal(canRestore({ ...ready, ack: false }), false);
});

test("a restore needs the game closed, a preview, and something to put back", () => {
  assert.equal(canRestore({ ...ready, closed: false }), false);
  assert.equal(canRestore({ ...ready, busy: true }), false);
  assert.equal(canRestore({ ...ready, preview: null }), false);
  assert.equal(canRestore({ ...ready, preview: preview({ identical: true }) }), false);
});

test("the notice never says nothing changes when the files differ", () => {
  assert.match(restoreNotice(preview({ identical: true })), /nothing to restore/i);
  assert.match(restoreNotice(preview()), /whole save file/i);
  assert.match(restoreNotice(preview({ live: "damaged" })), /damaged/i);
  assert.match(restoreNotice(preview({ live: "missing" })), /no save files/i);
  assert.equal(restoreNotice(preview({ rows: [{ id: "x", current: "1", new: "2" }] })), "");
});

test("a backup is only promised when there is a file to back up", () => {
  for (const done of [false, true]) {
    assert.match(backupNote(preview(), done), /backed up first/);
    assert.match(backupNote(preview({ live: "damaged" }), done), /backed up first/);
    assert.match(backupNote(preview({ live: "missing" }), done), /no .*file to back up/);
  }
});
