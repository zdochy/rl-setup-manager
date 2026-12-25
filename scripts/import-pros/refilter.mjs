// Re-applies the current bounds to data/pros.json without any network request: values outside the
// game menu's ranges are removed, nothing else changes. Run: node scripts/import-pros/refilter.mjs
import fs from "node:fs";
import { MENU_RANGES } from "./schema.mjs";

/** Returns the data with out-of-range controller values removed, and the list of what was removed. */
export function refilter(data) {
  const removed = [];
  for (const p of data.players) {
    const values = p.deadzone?.values;
    if (!values) continue;
    for (const [key, [min, max]] of Object.entries(MENU_RANGES)) {
      const v = values[key];
      if (typeof v === "number" && (v < min || v > max)) {
        removed.push(`${p.id}: ${key} ${v} outside ${min}..${max}`);
        delete values[key];
      }
    }
    if (Object.keys(values).length === 0) delete p.deadzone;
  }
  return { data, removed };
}

if (process.argv[1] && import.meta.url.endsWith(process.argv[1].replaceAll("\\", "/").split("/").pop())) {
  const file = new URL("../../data/pros.json", import.meta.url);
  const { data, removed } = refilter(JSON.parse(fs.readFileSync(file, "utf8")));
  fs.writeFileSync(file, JSON.stringify(data, null, 2) + "\n");
  console.log(`removed ${removed.length} values`);
  for (const r of removed) console.log(r);
}
