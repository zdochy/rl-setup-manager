// Our own controller and keyboard drawings (no brand marks, no official art), as SVG strings.
// Everything that comes from the save file goes through `esc` and `cut` before it is drawn.

export type PadLayout = "xbox" | "playstation" | "switch" | "tarantula" | "royale";
export type PadSkin = "carbon" | "red" | "camo" | "marble";
export type PadKey = "LT" | "RT" | "LB" | "RB" | "A" | "B" | "X" | "Y" | "LS" | "RS" | "DP" | "VIEW" | "MENU";

const esc = (s: string) =>
  s.replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[c]!);
/** "A / B / C" -> "A / B +1": the full list stays in the tooltip. */
const brief = (s: string) => {
  const parts = s.split(" / ");
  return parts.length > 2 ? `${parts.slice(0, 2).join(" / ")} +${parts.length - 2}` : s;
};
const cut = (s: string, n: number) => (s.length > n ? s.slice(0, n - 1) + "…" : s);

type PadInfo = {
  file: string;
  names: Record<PadKey, string>;
  /** Centre of each control on the 448 x 356 drawing. */
  at: Record<PadKey, readonly [number, number]>;
};
const SHOULDERS = { LT: [122, 32], RT: [326, 32], LB: [122, 48], RB: [326, 48] } as const;
const XBOX_NAMES: Record<PadKey, string> = { LT: "LT", RT: "RT", LB: "LB", RB: "RB", A: "A", B: "B", X: "X", Y: "Y", LS: "LEFT STICK", RS: "RIGHT STICK", DP: "D-PAD", VIEW: "VIEW", MENU: "MENU" };
const at = (o: Omit<Record<PadKey, readonly [number, number]>, "LT" | "RT" | "LB" | "RB">) => ({ ...SHOULDERS, ...o });

// Face buttons keep the game's names (A is the bottom button); each pad only changes the drawing.
const PADS: Record<PadLayout, PadInfo> = {
  xbox: {
    file: "xbox", names: XBOX_NAMES,
    at: at({ A: [344, 156], B: [372, 128], X: [316, 128], Y: [344, 100], LS: [164, 206], RS: [284, 206], DP: [104, 128], VIEW: [190, 112], MENU: [258, 112] }),
  },
  playstation: {
    file: "playstation",
    names: { ...XBOX_NAMES, LT: "L2", RT: "R2", LB: "L1", RB: "R1", A: "CROSS", B: "CIRCLE", X: "SQUARE", Y: "TRIANGLE", VIEW: "CREATE", MENU: "OPTIONS" },
    at: at({ A: [336, 162], B: [364, 134], X: [308, 134], Y: [336, 106], LS: [160, 205], RS: [288, 205], DP: [104, 134], VIEW: [148, 100], MENU: [300, 100] }),
  },
  switch: {
    file: "switch",
    names: { ...XBOX_NAMES, LT: "ZL", RT: "ZR", LB: "L", RB: "R", A: "B", B: "A", X: "Y", Y: "X", VIEW: "MINUS", MENU: "PLUS" },
    at: at({ A: [340, 154], B: [368, 126], X: [312, 126], Y: [340, 98], LS: [102, 122], RS: [284, 206], DP: [160, 206], VIEW: [194, 126], MENU: [254, 126] }),
  },
  tarantula: {
    file: "tarantula", names: XBOX_NAMES,
    at: at({ A: [348, 154], B: [376, 126], X: [320, 126], Y: [348, 98], LS: [150, 205], RS: [298, 205], DP: [96, 126], VIEW: [194, 124], MENU: [254, 124] }),
  },
  royale: {
    file: "royale", names: XBOX_NAMES,
    at: at({ A: [340, 154], B: [368, 126], X: [312, 126], Y: [340, 98], LS: [108, 126], RS: [284, 200], DP: [164, 200], VIEW: [194, 126], MENU: [254, 126] }),
  },
};
const SKINS: Record<PadSkin, { file: string; at?: Partial<Record<PadKey, readonly [number, number]>> }> = {
  carbon: { file: "xbox" },
  red: { file: "xbox-red", at: { A: [340, 154], B: [368, 126], X: [312, 126], Y: [340, 98], LS: [108, 126], RS: [284, 200], DP: [164, 200], VIEW: [194, 126], MENU: [254, 126] } },
  camo: { file: "xbox-camo", at: { VIEW: [184, 104], MENU: [264, 104] } },
  marble: { file: "xbox-marble", at: { A: [340, 154], B: [368, 126], X: [312, 126], Y: [340, 98], LS: [108, 126], RS: [284, 200], DP: [164, 200], VIEW: [188, 96], MENU: [260, 96] } },
};

// Label order on each side, top to bottom. Lines run sideways from the button, and VIEW, MENU and X go
// up or down first so no two lines cross.
const LEFT: PadKey[] = ["LT", "LB", "VIEW", "LS", "DP"];
const LOWER_LEFT: PadKey[] = ["LS", "DP"];
const RIGHT: PadKey[] = ["RT", "RB", "MENU", "Y", "B", "A", "X", "RS"];
const ART = { x: -14, y: 0, w: 448, h: 356 };

function leaders(p: PadInfo, bindings: Partial<Record<PadKey, string>>): string {
  const out: string[] = [];
  // The stick and the d-pad swap places from pad to pad: keep their labels in the order of their buttons.
  const left = [...LEFT.slice(0, 3), ...LOWER_LEFT.toSorted((a, b) => p.at[a][1] - p.at[b][1])];
  for (const [side, keys] of [["l", left], ["r", RIGHT]] as const) {
    const right = side === "r";
    const [bend, knee, end, tx] = right ? [440, 450, 470, 478] : [-20, -30, -50, -58];
    let prev = -Infinity;
    for (const key of keys) {
      const [ax, ay] = [p.at[key][0] + ART.x, p.at[key][1] + ART.y];
      const want = key === "VIEW" || key === "MENU" ? 72 : key === "X" ? ay + 56 : ay;
      const y = Math.max(want, prev + 25);
      prev = y;
      const bent = key === "VIEW" || key === "MENU" || key === "X";
      const route = bent ? [[ax, ay], [ax, y], [end, y]] : [[ax, ay], [bend, ay], [knee, y], [end, y]];
      const action = bindings[key];
      const on = action ? " mapped" : "";
      const k = `<tspan class="key">${p.names[key]}</tspan>`;
      const a = `<tspan class="act${action ? "" : " none"}"${right ? ' dx="10"' : ""}>${esc(cut(brief(action ?? "Default"), 30))}</tspan>`;
      const label = right ? k + a : a + k.replace("<tspan ", '<tspan dx="10" ');
      out.push(
        `<g>${action ? `<title>${esc(action)}</title>` : ""}<polyline class="lead${on}" points="${route.map((q) => q.join(",")).join(" ")}"/>` +
          `<circle class="pin${on}" cx="${ax}" cy="${ay}" r="2.5"/>${action ? `<circle class="ring" cx="${ax}" cy="${ay}" r="17"/>` : ""}` +
          `<text class="lbl ${right ? "r" : "l"}" x="${tx}" y="${y}">${label}</text></g>`,
      );
    }
  }
  return out.join("");
}

/** `bindings`: what each pad button does, by drawing key. Buttons missing from it use the game's default. */
export function padSVG(layout: PadLayout, bindings: Partial<Record<PadKey, string>>, skin: PadSkin = "carbon"): string {
  const base = PADS[layout];
  const s = layout === "xbox" ? SKINS[skin] : null;
  const p: PadInfo = s ? { ...base, file: s.file, at: { ...base.at, ...s.at } } : base;
  return (
    `<svg class="pad" viewBox="-270 -12 960 372" role="img" aria-label="Controller bindings">` +
    `<image href="/pads/${p.file}.svg" x="${ART.x}" y="${ART.y}" width="${ART.w}" height="${ART.h}"/>${leaders(p, bindings)}</svg>`
  );
}

/** Which drawing key a game pad key belongs to (`XboxTypeS_LeftShoulder` -> LB), or null. */
export function padKeyOf(key: string): PadKey | null {
  const k = key.replace(/^XboxTypeS_/i, "").replace(/_/g, "").toLowerCase();
  const map: Record<string, PadKey> = {
    a: "A", b: "B", x: "X", y: "Y",
    lefttrigger: "LT", righttrigger: "RT", leftshoulder: "LB", rightshoulder: "RB",
    leftthumbstick: "LS", rightthumbstick: "RS", leftx: "LS", lefty: "LS", rightx: "RS", righty: "RS",
    dpadup: "DP", dpaddown: "DP", dpadleft: "DP", dpadright: "DP",
    back: "VIEW", start: "MENU",
  };
  return map[k] ?? null;
}

// ---------- Keyboard (60 %) and mouse ----------
const U = 44;
/** Row height: room for the legend and two short lines. */
const V = 56;
type Cap = [qwerty: string, azerty: string, width: number];
const c1 = (s: string): Cap => [s, s, 1];
const ROWS: Cap[][] = [
  [["Esc", "Esc", 1], ..."1234567890-=".split("").map(c1), ["Back", "Back", 2]],
  [["Tab", "Tab", 1.5], ..."QWERTYUIOP[]".split("").map((q, i): Cap => [q, "AZERTYUIOP[]"[i], 1]), ["\\", "\\", 1.5]],
  [["Caps", "Caps", 1.75], ..."ASDFGHJKL;'".split("").map((q, i): Cap => [q, "QSDFGHJKLM'"[i], 1]), ["Enter", "Enter", 2.25]],
  [["Shift", "Shift", 2.25], ..."ZXCVBNM,./".split("").map((q, i): Cap => [q, "WXCVBN,;:!"[i], 1]), ["RShift", "RShift", 2.75]],
  [["Ctrl", "Ctrl", 1.25], ["Win", "Win", 1.25], ["Alt", "Alt", 1.25], ["Space", "Space", 6.25], ["RAlt", "RAlt", 1.25], ["RWin", "RWin", 1.25], ["Menu", "Menu", 1.25], ["RCtrl", "RCtrl", 1.25]],
];
// Short names that stay readable on a 40 px key. The full names are in the tooltip and in the list under the drawing.
const SHORT: Record<string, [string, string?]> = {
  "Throttle forward": ["Drive", "fwd"], "Throttle reverse": ["Drive", "back"],
  "Air roll left": ["Roll", "left"], "Air roll right": ["Roll", "right"], "Air roll": ["Air", "roll"],
  Powerslide: ["Power", "slide"], Scoreboard: ["Score", "board"], "Jump alternative": ["Jump", "alt"],
  "Reset training": ["Reset", "train."], "Fast freeplay": ["Free", "play"],
};
/** An action on one or two lines of at most `room` characters. */
function lines(action: string, room: number): string[] {
  if (action.length <= room) return [action];
  const [first, ...rest] = action.split(" ");
  const two = SHORT[action] ?? [first, rest.join(" ")];
  return two.filter((t): t is string => !!t).map((t) => cut(t, room));
}
const SHOWN: Record<string, string> = { RShift: "Shift", RAlt: "Alt", RWin: "Win", RCtrl: "Ctrl" };

const NAMES: Record<string, string> = {
  escape: "Esc", one: "1", two: "2", three: "3", four: "4", five: "5", six: "6", seven: "7", eight: "8", nine: "9", zero: "0",
  hyphen: "-", underscore: "-", equals: "=", backspace: "Back", tab: "Tab", leftbracket: "[", rightbracket: "]", backslash: "\\",
  capslock: "Caps", semicolon: ";", apostrophe: "'", enter: "Enter", leftshift: "Shift", comma: ",", period: ".", slash: "/",
  rightshift: "RShift", leftcontrol: "Ctrl", leftalt: "Alt", spacebar: "Space", rightalt: "RAlt", rightcontrol: "RCtrl",
  leftmousebutton: "M1", rightmousebutton: "M2", middlemousebutton: "M3", thumbmousebutton: "M4", thumbmousebutton2: "M5",
};

/** The label the game's key name has on a QWERTY drawing ("SpaceBar" -> "Space", "Q" -> "Q"). */
export function capOf(key: string): string {
  const k = key.toLowerCase();
  if (NAMES[k]) return NAMES[k];
  return /^[a-z]$/i.test(key) ? key.toUpperCase() : key;
}

export type KeyLayout = "qwerty" | "azerty";

/** True when the key has a cap on the 60 % drawing (or is a mouse button the mouse drawing shows). */
export function onDrawing(label: string): boolean {
  return ROWS.some((r) => r.some(([q, a]) => q === label || a === label)) || /^M[1-5]$/.test(label);
}

/** `binds`: key label (as `capOf` gives it) -> action text. A bound key keeps the position of its label. */
export function keyboardSVG(binds: Partial<Record<string, string>>, layout: KeyLayout): string {
  let out = "";
  ROWS.forEach((row, ri) => {
    let x = 0;
    for (const [q, a, w] of row) {
      const label = layout === "azerty" ? a : q;
      // A bound key sits on the cap whose label it is; the shown legend is the label of the chosen layout.
      const act = binds[label];
      const W = w * U - 4;
      const y = ri * V;
      const [first, ...more] = act ? act.split(" / ") : [];
      out += `<g>${act ? `<title>${esc(act)}</title>` : ""}<rect class="keycap${act ? " mapped" : ""}" x="${x}" y="${y}" width="${W}" height="${V - 4}" rx="3"/>`;
      out += `<text class="legend${act ? "" : " off"}" x="${x + 6}" y="${y + 14}">${esc(SHOWN[label] ?? label)}</text>`;
      if (more.length) out += `<text class="more" x="${x + W - 5}" y="${y + 14}">+${more.length}</text>`;
      if (first) lines(first, Math.max(6, Math.floor((W - 8) / 5.6))).forEach((t, i) => (out += `<text class="bind" x="${x + 6}" y="${y + 30 + i * 12}">${esc(t)}</text>`));
      out += "</g>";
      x += w * U;
    }
  });
  return `<svg class="kb" viewBox="-2 -2 664 284" role="img" aria-label="Keyboard bindings">${out}</svg>`;
}

export function mouseSVG(binds: Partial<Record<string, string>>): string {
  const t = (x: number, y: number, k: string) =>
    `<text class="legend${binds[k] ? "" : " off"}" x="${x}" y="${y}">${k}</text>` +
    lines(brief(binds[k] ?? ""), 10).map((t, i) => (t ? `<text class="bind" x="${x}" y="${y + 16 + i * 12}">${esc(t)}</text>` : "")).join("");
  const side = (k: string, y: number) =>
    binds[k] ? `<text class="legend" x="18" y="${y}">${k}</text><text class="bind" x="18" y="${y + 14}">${esc(cut(brief(binds[k] ?? ""), 20))}</text>` : "";
  return `<svg class="kb" viewBox="-2 -2 150 224" role="img" aria-label="Mouse bindings">
    <path class="keycap" d="M73 2 C116 2 144 30 144 86 V150 C144 196 114 218 73 218 C32 218 2 196 2 150 V86 C2 30 30 2 73 2 Z"/>
    <path class="keycap ${binds.M1 ? "mapped" : ""}" d="M71 2 C30 4 4 30 4 86 H71 Z"/>
    <path class="keycap ${binds.M2 ? "mapped" : ""}" d="M75 2 C116 4 142 30 142 86 H75 Z"/>
    <rect class="keycap ${binds.M3 ? "mapped" : ""}" x="66" y="22" width="14" height="34" rx="7"/>
    <rect class="keycap ${binds.M4 ? "mapped" : ""}" x="-2" y="104" width="10" height="30" rx="3"/>
    ${t(22, 30, "M1")}${t(88, 30, "M2")}${side("M4", 118)}${side("M3", 160)}${side("M5", 190)}
  </svg>`;
}
