// Readable names for the managed settings. Ids come from the core as `class` + `/path`.
const LEAF: Record<string, string> = {
  FOV: "Field of view",
  Height: "Height",
  Pitch: "Camera angle",
  Distance: "Distance",
  Stiffness: "Stiffness",
  SwivelSpeed: "Swivel speed",
  TransitionSpeed: "Transition speed",
  bFreeLookSmoothing: "Free-look smoothing",
  CameraAccelRate: "Free-look acceleration",
  CameraDecelRate: "Free-look deceleration",
  FreeLookSpeed: "Free-look speed",
  bUnconstrainRotation: "Unconstrained rotation",
  bInvertSwivelPitch: "Invert swivel pitch",
  PrespawnLerpSpeed: "Prespawn camera speed",
  DemoSelectLerpTime: "Demo select lerp time",
  DemoSelectChangeSpawnTime: "Demo select spawn time",
  bDisableFreeLookInBallCam: "No free look in ball cam",
  bEnableCameraShake: "Camera shake",
  bPrefersSecondaryCamera: "Prefer secondary camera",
  CameraSettingsPreset: "Camera preset",
  ControllerDeadzone: "Deadzone",
  ControllerFreeLookDeadzone: "Free-look deadzone",
  DodgeInputThreshold: "Dodge deadzone",
  SteeringSensitivity: "Steering sensitivity",
  AirControlSensitivity: "Aerial sensitivity",
  GamepadBindings: "Controller bindings",
  MouseSensitivity: "Mouse sensitivity",
  MouseFreeLookSafety: "Mouse free-look safety",
  KeyboardAxisBlendTime: "Keyboard axis blend time",
  bAirPitchSafetyEnabled: "Air pitch safety",
  PCBindings: "Keyboard and mouse bindings",
  ForceFeedbackMode: "Vibration mode",
  ForceFeedbackScale: "Vibration strength",
  PickupActivationBuffer: "Pickup activation buffer",
  MaxFPS: "Max FPS",
  Resolution: "Resolution",
  bShowLensFlares: "Lens flares",
  VideoOptions: "Video options",
};

const CLASS: Record<string, string> = {
  "TAGame.ProfileCameraSave_TA": "Camera",
  "TAGame.ProfileGamepadSave_TA": "Controller",
  "TAGame.ProfilePCSave_TA": "Keyboard & mouse",
  "TAGame.ProfileControlsSave_TA": "Controller",
  "TAGame.GameplaySettingsSave_TA": "Gameplay",
  "TAGame.VideoSettingsSavePC_TA": "Video",
};

const SCOPE: Record<string, string> = { CameraKBM: " (keyboard)", CameraController: " (controller)" };

export type Label = { name: string; category: string };

export function labelOf(id: string): Label {
  const slash = id.indexOf("/");
  const cls = slash < 0 ? id : id.slice(0, slash);
  const parts = slash < 0 ? [] : id.slice(slash + 1).split("/");
  const leaf = parts[parts.length - 1] ?? id;
  const scope = parts.length > 1 ? (SCOPE[parts[0]] ?? "") : "";
  return { name: (LEAF[leaf] ?? leaf) + scope, category: CLASS[cls] ?? "Other" };
}

/** Plain values for the front: "(default)" reads as "default", booleans as On / Off. */
export function shown(value: string): string {
  if (value === "(default)") return "default";
  if (value === "true") return "On";
  if (value === "false") return "Off";
  // Enum names like "CameraSettingsPreset_Custom": keep the part after the prefix.
  const e = /^[A-Za-z][A-Za-z0-9]*_([A-Za-z0-9_]+)$/.exec(value);
  return e ? e[1].replaceAll("_", " ") : value;
}

/** Backup ids are UTC date-times like `20261223-101530`. */
export function backupDate(id: string): Date | null {
  const m = /^(\d{4})(\d{2})(\d{2})-(\d{2})(\d{2})(\d{2})/.exec(id);
  if (!m) return null;
  const [y, mo, d, h, mi, s] = m.slice(1).map(Number);
  return new Date(Date.UTC(y, mo - 1, d, h, mi, s));
}

export function backupLabel(id: string): string {
  const d = backupDate(id);
  if (!d) return id;
  const now = new Date();
  const day = new Date(d.getFullYear(), d.getMonth(), d.getDate()).getTime();
  const today = new Date(now.getFullYear(), now.getMonth(), now.getDate()).getTime();
  const time = d.toLocaleTimeString("en-GB", { hour: "2-digit", minute: "2-digit" });
  const diff = Math.round((today - day) / 86_400_000);
  if (diff === 0) return `Today ${time}`;
  if (diff === 1) return `Yesterday ${time}`;
  return `${d.toLocaleDateString("en-GB", { day: "numeric", month: "short" })} ${time}`;
}

/** The icon of a category id from the core. */
export function categoryIcon(id: string): "camera" | "keyboard" | "controller" | "video" | "gameplay" {
  switch (id) {
    case "camera":
      return "camera";
    case "keyboard-mouse":
      return "keyboard";
    case "controller":
      return "controller";
    case "video":
      return "video";
    default:
      return "gameplay";
  }
}

const MONTHS = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

/** "2021-11-16" -> "Nov 2021" (with `day`: "16 Nov 2021"); anything else -> "unknown". */
export function proDate(iso: string | null | undefined, day = false): string {
  const m = /^(\d{4})-(\d{2})-(\d{2})$/.exec(iso ?? "");
  if (!m || +m[2] < 1 || +m[2] > 12) return "unknown";
  return `${day ? `${+m[3]} ` : ""}${MONTHS[+m[2] - 1]} ${m[1]}`;
}

/** A setting dated more than two years before `now` is flagged as old. */
export function isOld(iso: string | null | undefined, now = new Date()): boolean {
  const m = /^(\d{4})-(\d{2})/.exec(iso ?? "");
  if (!m) return false;
  return +m[1] * 12 + +m[2] < now.getFullYear() * 12 + now.getMonth() + 1 - 24;
}

export function proInput(input: string | null): string {
  return { playstation: "PlayStation pad", xbox: "Xbox pad", keyboard: "Keyboard & mouse" }[input ?? ""] ?? "Not listed";
}

/** A number for a table cell: whole numbers stay whole, `digits` decimals otherwise; null -> "-". */
export function num(v: number | null | undefined, digits = 0): string {
  if (v === null || v === undefined || !Number.isFinite(v)) return "-";
  return digits ? v.toFixed(digits) : String(Math.round(v * 100) / 100);
}

/** A file name suggestion from a player name: letters, digits and dashes. */
export function slug(name: string): string {
  return name
    .normalize("NFKD")
    .replace(/[^\x00-\x7F]/g, "")
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, "-")
    .replace(/^-+|-+$/g, "")
    .slice(0, 40);
}

/** A button or key as listed by Liquipedia: "r2" -> "R2", "lmb" -> "LMB", "left shift" -> "Left shift". */
export function glyph(key: string): string {
  const k = key.trim();
  return k.length <= 3 ? k.toUpperCase() : k.charAt(0).toUpperCase() + k.slice(1);
}
