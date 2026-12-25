// What we keep from each Liquipedia settings table, with strict bounds.
// Wiki data is untrusted: a value outside its range or format is dropped and reported, never kept.

const num = (min, max, decimals) => (raw) => {
  if (!/^-?(\d+(\.\d+)?|\.\d+)$/.test(raw)) return { error: `not a number: "${raw}"` };
  const v = Number(raw);
  if (v < min || v > max) return { error: `${v} outside ${min}..${max}` };
  return { value: Number(v.toFixed(decimals)) };
};
const oneOf = (...choices) => (raw) => {
  const hit = choices.find((c) => c.toLowerCase() === raw.toLowerCase());
  return hit ? { value: hit } : { error: `"${raw}" not one of ${choices.join(", ")}` };
};
const yesNo = (raw) => {
  const v = raw.toLowerCase();
  return v === "yes" ? { value: true } : v === "no" ? { value: false } : { error: `"${raw}" not Yes/No` };
};
// A controller button or key name, e.g. "r1", "square", "left shift", "left paddle (dpad right)", "/".
// The wiki puts arrow glyphs before some keys ("⇧ Left Shift", "↓ Arrow"): they are read, not kept.
const ARROWS = { "↑": "up", "↓": "down", "⇧": "", "⇩": "down" };
const binding = (raw) => {
  let v = raw.trim();
  const glyph = ARROWS[v[0]];
  if (glyph !== undefined) {
    v = v.slice(1).trim();
    if (glyph && /^arrow$/i.test(v)) v = `${glyph} arrow`;
  }
  if (/^[a-z0-9][a-z0-9 ()_+-]{0,31}$/i.test(v) || /^[/*\-+.,;:'´`?![\]\\=]$/.test(v)) return { value: v.toLowerCase() };
  return { error: `bad binding "${raw}"` };
};
// Accepts 2026-2-8 as well as 2026-02-08; always stores the padded form.
const date = (raw) => {
  const m = raw.match(/^(\d{4})-(\d{1,2})-(\d{1,2})$/);
  const v = m && `${m[1]}-${m[2].padStart(2, "0")}-${m[3].padStart(2, "0")}`;
  const d = v && new Date(`${v}T00:00:00Z`);
  return d && !Number.isNaN(d.getTime()) && d.toISOString().startsWith(v) ? { value: v } : { error: `bad date "${raw}"` };
};
const INSIDE_SOURCE = "Liquipedia inside source";
const httpUrl = (raw) => {
  if (/^\{\{\s*inside[ _]source\b/i.test(raw)) return { value: INSIDE_SOURCE };
  const link = raw.match(/^\[(https?:\/\/\S+)(\s[^\]]*)?\]?$/); // wiki external link: [url label]
  try {
    const u = new URL(link ? link[1] : raw);
    return u.protocol === "https:" || u.protocol === "http:" ? { value: u.href } : { error: `bad url "${raw}"` };
  } catch {
    return { error: `bad url "${raw}"` };
  }
};

// The game menu's own ranges for the controller settings (what a player can really set).
export const MENU_RANGES = {
  deadzone: [0, 0.75],
  dodgeDeadzone: [0.1, 1],
  steeringSensitivity: [1, 10],
  aerialSensitivity: [1, 10],
};
const menu = (key) => num(...MENU_RANGES[key], 2);

// Template name on Liquipedia → our section name and fields (wiki key → [our key, check]).
export const TABLES = {
  camera: {
    template: "Camera settings table",
    fields: {
      fov: ["fov", num(60, 110, 0)],
      distance: ["distance", num(100, 400, 0)],
      height: ["height", num(40, 200, 0)],
      angle: ["angle", num(-15, 0, 1)],
      stiffness: ["stiffness", num(0, 1, 2)],
      swivelspeed: ["swivelSpeed", num(1, 10, 2)],
      transitionspeed: ["transitionSpeed", num(1, 2, 2)],
      ballcam: ["ballCamera", oneOf("Toggle", "Hold")],
      camerashake: ["cameraShake", yesNo],
    },
  },
  deadzone: {
    template: "Deadzone settings table",
    fields: {
      shape: ["shape", oneOf("Cross", "Circle", "Square")],
      deadzone: ["deadzone", menu("deadzone")],
      dodge_deadzone: ["dodgeDeadzone", menu("dodgeDeadzone")],
      steering_sens: ["steeringSensitivity", menu("steeringSensitivity")],
      aerial_sens: ["aerialSensitivity", menu("aerialSensitivity")],
    },
  },
  controls: {
    template: "Controls settings table",
    fields: {
      controller: ["device", binding],
      throttle: ["throttle", binding],
      brake: ["reverse", binding],
      jump: ["jump", binding],
      boost: ["boost", binding],
      powerslide: ["powerslide", binding],
      air_roll: ["airRoll", binding],
      air_roll_left: ["airRollLeft", binding],
      air_roll_right: ["airRollRight", binding],
      ballcam: ["ballCamera", binding],
    },
  },
};

/**
 * Turns one template's raw params into { date, ref, values } plus a list of problems.
 * Empty values are skipped silently (the wiki leaves unknown fields blank).
 */
export function normalizeTable(kind, params) {
  const { fields } = TABLES[kind];
  const values = {};
  const problems = [];
  for (const [key, raw] of Object.entries(params)) {
    if (raw === "" || key === "date" || key === "ref") continue;
    if (key === "insidesource") continue; // a flag; see below
    if (key === "ref2") continue; // second source: the first one is enough to trace the value
    const field = fields[key];
    if (!field) {
      problems.push(`${kind}.${key}: unknown field, ignored`);
      continue;
    }
    const [ours, check] = field;
    const res = check(raw);
    if ("error" in res) problems.push(`${kind}.${key}: ${res.error}, dropped`);
    else values[ours] = res.value;
  }
  const section = { values };
  for (const [key, check] of [["date", date], ["ref", httpUrl]]) {
    if (!params[key]) continue;
    const res = check(params[key]);
    if ("error" in res) problems.push(`${kind}.${key}: ${res.error}, dropped`);
    else section[key === "date" ? "date" : "source"] = res.value;
  }
  if (!section.source && params.insidesource && !/^(no|false|0)$/i.test(params.insidesource)) section.source = INSIDE_SOURCE;
  return { section, problems };
}
