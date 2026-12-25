// Fails if a color is hard-coded anywhere in the front outside tokens.css (DESIGN.md rule).
import { readdir, readFile } from "node:fs/promises";
import { join, relative } from "node:path";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("../src", import.meta.url));
const allowed = new Set(["lib/theme/tokens.css"]);
const color = /#[0-9a-f]{3,8}\b|\b(?:rgba?|hsla?|oklch|color-mix)\(/gi;

async function* files(dir) {
  for (const entry of await readdir(dir, { withFileTypes: true })) {
    const path = join(dir, entry.name);
    if (entry.isDirectory()) yield* files(path);
    else if (/\.(svelte|css|ts|js)$/.test(entry.name)) yield path;
  }
}

let failures = 0;
for await (const path of files(root)) {
  const rel = relative(root, path).replaceAll("\\", "/");
  if (allowed.has(rel)) continue;
  (await readFile(path, "utf8")).split("\n").forEach((line, i) => {
    if (line.match(color)) {
      console.error(`src/${rel}:${i + 1}: hard-coded color, use a token: ${line.trim()}`);
      failures++;
    }
  });
}
if (failures) process.exit(1);
console.log("No hard-coded colors.");
