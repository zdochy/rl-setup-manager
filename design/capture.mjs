// Renders every mockup to design/screens/<name>.png (1280x800, 2x).
// Usage: node design/capture.mjs [name ...]   (serves the repo root on a local port)
// Needs Playwright with Chromium installed (globally is fine: set NODE_PATH to `npm root -g`).
import { createRequire } from "node:module";
import { createServer } from "node:http";
import { readFile, mkdir, readdir } from "node:fs/promises";
import { extname, join, resolve, sep } from "node:path";

const { chromium } = createRequire(import.meta.url)("playwright");
const root = resolve(import.meta.dirname, "..");
const types = { ".html": "text/html", ".css": "text/css", ".js": "text/javascript", ".woff2": "font/woff2", ".svg": "image/svg+xml" };

const server = createServer(async (req, res) => {
  const path = resolve(root, "." + decodeURIComponent(new URL(req.url, "http://x").pathname));
  if (!path.startsWith(root + sep)) return res.writeHead(403).end();
  try {
    res.writeHead(200, { "content-type": types[extname(path)] ?? "application/octet-stream" }).end(await readFile(path));
  } catch {
    res.writeHead(404).end();
  }
}).listen(0, "127.0.0.1");
await new Promise((r) => server.once("listening", r));
const base = `http://127.0.0.1:${server.address().port}/design/mockups/`;

const all = (await readdir(join(root, "design/mockups"))).filter((f) => f.endsWith(".html")).map((f) => f.slice(0, -5));
const names = process.argv.slice(2).length ? process.argv.slice(2) : all;
await mkdir(join(root, "design/screens"), { recursive: true });

const browser = await chromium.launch();
const page = await browser.newPage({ viewport: { width: 1280, height: 800 }, deviceScaleFactor: 2 });
for (const name of names) {
  await page.goto(base + name + ".html");
  await page.evaluate(() => document.fonts.ready);
  await page.screenshot({ path: join(root, "design/screens", name + ".png") });
  console.log("captured", name);
}
await browser.close();
server.close();
