// Takes the README screenshots: the built app (npm run build) in a browser, with sample data in place of a player's files.
// Usage: npm run build && node scripts/capture-app.mjs
// Needs Playwright with Chromium installed (globally is fine: set NODE_PATH to `npm root -g`).
// The pro players are the real ones from data/pros.json; accounts, presets and bindings are made up.
import { createRequire } from "node:module";
import { createServer } from "node:http";
import { mkdir, readFile } from "node:fs/promises";
import { extname, join, resolve, sep } from "node:path";

const { chromium } = createRequire(import.meta.url)("playwright");
const root = resolve(import.meta.dirname, "..");
const site = join(root, "build");
const out = join(root, "docs/screens");
const types = { ".html": "text/html", ".css": "text/css", ".js": "text/javascript", ".woff2": "font/woff2", ".svg": "image/svg+xml", ".json": "application/json" };

const server = createServer(async (req, res) => {
  const path = resolve(site, "." + decodeURIComponent(new URL(req.url, "http://x").pathname));
  if (path !== site && !path.startsWith(site + sep)) return res.writeHead(403).end();
  const send = async (file) => {
    const body = await readFile(file);
    res.writeHead(200, { "content-type": types[extname(file)] ?? "application/octet-stream" }).end(body);
  };
  try {
    await send(extname(path) ? path : join(site, "index.html"));
  } catch {
    res.writeHead(404).end();
  }
}).listen(0, "127.0.0.1");
await new Promise((r) => server.once("listening", r));
const base = `http://127.0.0.1:${server.address().port}`;

// ---- sample data, shaped like the answers of src-tauri/src/api.rs
const CAM = "TAGame.ProfileCameraSave_TA";
const PAD = "TAGame.ProfileGamepadSave_TA";
const PC = "TAGame.ProfilePCSave_TA";
const field = (id, value, dflt = null) => ({ id, value: value ?? dflt, stored: value !== null, default: dflt });
const pad = (action, key, action_label, key_label) => ({ action, key: `XboxTypeS_${key}`, action_label, key_label });
const kbd = (action, key, action_label, key_label = key) => ({ action, key, action_label, key_label });
const cats = (o) => Object.entries(o).map(([category, fields]) => ({ category, fields }));
const preset = (name, categories) => ({
  file: `${name}.preset.json`, name, fields: Object.values(categories).reduce((a, b) => a + b, 0),
  categories: cats(categories), problem: null, account: "sample-1",
});
const ago = (hours) => Math.floor(Date.now() / 1000 - hours * 3600);
const stamp = (hours) => new Date(Date.now() - hours * 3600e3).toISOString().replace(/[-:]/g, "").replace("T", "-").slice(0, 15);

const players = JSON.parse(await readFile(join(root, "data/pros.json"), "utf8")).players;
const camera = (c) => ({
  fov: c.fov ?? null, distance: c.distance ?? null, height: c.height ?? null, angle: c.angle ?? null,
  stiffness: c.stiffness ?? null, swivel_speed: c.swivelSpeed ?? null, transition_speed: c.transitionSpeed ?? null,
});
const inputOf = (p) => ({ playstation: "playstation", ds4: "playstation", xbox: "xbox", kbm: "keyboard" })[p.controls?.values?.device] ?? null;
const rows = players
  .map((p) => ({ id: p.id, key: p.page.title, team: p.team ?? null, input: inputOf(p), camera: camera(p.camera.values), camera_date: p.camera.date ?? null }))
  .sort((a, b) => (a.id.toLowerCase() < b.id.toLowerCase() ? -1 : 1));

const answers = {
  game_status: "closed",
  accounts: [{
    account: "sample-1", platform: "epic", usable: true, note: "", files: [{ slot: 1, tick: 1, picked: true }],
    last_modified: ago(3), camera: "FOV 110, distance 270",
  }],
  categories: [["camera", "Camera"], ["keyboard-mouse", "Keyboard & mouse"], ["controller", "Controller"], ["video", "Video"], ["gameplay", "Gameplay"]].map(([id, label]) => ({ id, label })),
  current_settings: [
    field(`${CAM}/Camera/FOV`, "110"), field(`${CAM}/Camera/Distance`, null, "270"), field(`${CAM}/Camera/Height`, "100"),
    field(`${CAM}/Camera/Pitch`, "-4"), field(`${CAM}/Camera/Stiffness`, "0.45"), field(`${CAM}/Camera/SwivelSpeed`, "4.7"),
    field(`${CAM}/Camera/TransitionSpeed`, "1.2"), field(`${CAM}/bEnableCameraShake`, "false"),
    field(`${PAD}/ControllerDeadzone`, "0.1"), field(`${PAD}/DodgeInputThreshold`, "0.7"),
    field(`${PAD}/SteeringSensitivity`, "1.4"), field(`${PAD}/AirControlSensitivity`, "1.4"),
    field(`${PC}/bAirPitchSafetyEnabled`, null, "true"),
    field("TAGame.ProfileControlsSave_TA/ForceFeedbackMode", "ForceFeedbackMode_Disabled"),
    field("TAGame.VideoSettingsSavePC_TA/Resolution", "1920x1080"), field("TAGame.VideoSettingsSavePC_TA/MaxFPS", "240"),
  ],
  bindings: {
    controller: [
      pad("ThrottleForward", "RightTrigger", "Throttle forward", "Right trigger"), pad("ThrottleReverse", "LeftTrigger", "Throttle reverse", "Left trigger"),
      pad("Boost", "RightShoulder", "Boost", "Right shoulder"), pad("Jump", "A", "Jump", "A"), pad("Handbrake", "X", "Powerslide", "X"),
      pad("SecondaryCamera", "Y", "Ball cam", "Y"), pad("RollLeft", "LeftShoulder", "Air roll left", "Left shoulder"), pad("RollRight", "B", "Air roll right", "B"),
      pad("RearCamera", "RightThumbStick", "Rear view", "Right thumb stick"),
    ],
    keyboard: [
      kbd("ThrottleForward", "W", "Throttle forward"), kbd("ThrottleReverse", "S", "Throttle reverse"), kbd("SteerLeft", "A", "Steer left"), kbd("SteerRight", "D", "Steer right"),
      kbd("Jump", "RightMouseButton", "Jump", "Right mouse button"), kbd("Boost", "LeftMouseButton", "Boost", "Left mouse button"),
      kbd("Handbrake", "LeftShift", "Powerslide", "Left shift"), kbd("SecondaryCamera", "SpaceBar", "Ball cam", "Space bar"),
      kbd("RollLeft", "Q", "Air roll left"), kbd("RollRight", "E", "Air roll right"),
    ],
  },
  presets: [
    preset("Ranked 2v2", { camera: 20, "keyboard-mouse": 5, controller: 9, video: 4, gameplay: 1 }),
    preset("Freeplay", { camera: 20, controller: 9 }),
    preset("zen-camera", { camera: 7 }),
    preset("Low graphics", { video: 4 }),
  ],
  backups: [3, 27, 52, 124].map((h) => ({ id: stamp(h), files: 2, accounts: ["sample-1"] })),
  preview_restore: { files: 2, live: "readable", identical: false, rows: [
    { id: `${CAM}/Camera/FOV`, label: null, current: "110", new: "108" },
    { id: `${CAM}/Camera/Stiffness`, label: null, current: "0.45", new: "0.4" },
  ] },
  preview_preset: [
    { id: `${CAM}/Camera/Height`, label: null, current: "100", new: "110" },
    { id: `${CAM}/Camera/Pitch`, label: null, current: "-4", new: "-3" },
    { id: `${PAD}/ControllerDeadzone`, label: null, current: "0.1", new: "0.07" },
    { id: `${PAD}/GamepadBindings`, label: "Air roll left", current: "Left shoulder", new: "X" },
    { id: `${PAD}/GamepadBindings`, label: "Powerslide", current: "X", new: "Left shoulder" },
  ],
  share_code: { code: "SAMPLE", chars: 412, categories: cats({ camera: 20, "keyboard-mouse": 5, controller: 9, video: 4, gameplay: 1 }) },
};
answers.pros_list = { all: rows.length, total: rows.length, rows };

const browser = await chromium.launch(process.env.CHROME ? { executablePath: process.env.CHROME } : {});
const page = await browser.newPage({ viewport: { width: 1280, height: 800 }, deviceScaleFactor: 2 });
const problems = [];
page.on("pageerror", (e) => problems.push(e.message));
page.on("console", (m) => m.type() === "error" && problems.push(m.text()));
await page.addInitScript((data) => {
  globalThis.isTauri = true;
  globalThis.__TAURI_INTERNALS__ = {
    invoke: async (cmd, args) => {
      if (cmd === "pros_list") {
        const q = args.query.trim().toLowerCase();
        const all = data.pros_list.rows;
        const hits = all.filter((r) => (!q || r.id.toLowerCase().includes(q) || (r.team ?? "").toLowerCase().includes(q)) && (args.input !== "keyboard" || r.input === "keyboard"));
        return { all: all.length, total: hits.length, rows: hits.slice(args.offset, args.offset + args.limit) };
      }
      if (!(cmd in data)) throw `no sample data for ${cmd}`;
      return structuredClone(data[cmd]);
    },
  };
}, answers);

await mkdir(out, { recursive: true });
const shot = async (name, path, act) => {
  await page.goto(base + path);
  await page.evaluate(() => document.fonts.ready);
  await page.waitForTimeout(500);
  await act?.();
  await page.waitForTimeout(400);
  await page.screenshot({ path: join(out, `${name}.png`) });
  console.log("captured", name);
};
await shot("home", "/");
await shot("presets", "/presets");
await shot("apply", "/presets", () => page.getByRole("button", { name: "Preview and apply" }).first().click());
await shot("pros", "/pros", () => page.getByPlaceholder("Player or team").fill("Vitality"));
await shot("bindings-controller", "/bindings");
await shot("bindings-keyboard", "/bindings", () => page.getByRole("tab", { name: /keyboard/i }).click());
await shot("share", "/share");
await shot("backups", "/backups");
await browser.close();
server.close();
if (problems.length) {
  console.error(problems.join("\n"));
  process.exitCode = 1;
}
