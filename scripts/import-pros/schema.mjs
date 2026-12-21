// What we keep from each Liquipedia settings table, with strict bounds.
// Wiki data is untrusted: a value outside its range or format is dropped and reported, never kept.

const num = (min, max, decimals) => (raw) => {
  if (!/^-?\d+(\.\d+)?$/.test(raw)) return { error: `not a number: "${raw}"` };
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
// A controller button or key name, e.g. "r1", "square", "left mouse". Short, plain characters only.
const binding = (raw) =>
  /^[a-z0-9][a-z0-9 _+-]{0,23}$/i.test(raw) ? { value: raw.toLowerCase() } : { error: `bad binding "${raw}"` };
const date = (raw) =>
  /^\d{4}-\d{2}-\d{2}$/.test(raw) && !Number.isNaN(Date.parse(raw)) ? { value: raw } : { error: `bad date "${raw}"` };
const httpUrl = (raw) => {
  try {
    const u = new URL(raw);
    return u.protocol === "https:" || u.protocol === "http:" ? { value: u.href } : { error: `bad url "${raw}"` };
  } catch {
    return { error: `bad url "${raw}"` };
  }
};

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
      shape: ["shape", oneOf("Cross", "Circle")],
      deadzone: ["deadzone", num(0, 1, 2)],
      dodge_deadzone: ["dodgeDeadzone", num(0, 1, 2)],
      steering_sens: ["steeringSensitivity", num(0.1, 10, 2)],
      aerial_sens: ["aerialSensitivity", num(0.1, 10, 2)],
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
  return { section, problems };
}
