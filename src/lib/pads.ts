// Our own controller and keyboard drawings (no brand marks, no official art), as SVG strings.
// Everything that comes from the save file goes through `esc` and `cut` before it is drawn.

export type PadLayout = "xbox" | "playstation" | "switch";
export type PadKey = "LT" | "RT" | "LB" | "RB" | "A" | "B" | "X" | "Y" | "LS" | "RS" | "DP" | "VIEW" | "MENU";

const esc = (s: string) =>
  s.replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[c]!);
/** "A / B / C" -> "A / B +1": the full list stays in the tooltip. */
const brief = (s: string) => {
  const parts = s.split(" / ");
  return parts.length > 2 ? `${parts.slice(0, 2).join(" / ")} +${parts.length - 2}` : s;
};
const cut = (s: string, n: number) => (s.length > n ? s.slice(0, n - 1) + "…" : s);

const BODY =
  "M210 44 C250 44 272 38 300 38 C342 38 368 58 382 102 C396 148 410 206 416 250 C422 292 400 316 374 312 " +
  "C352 308 340 292 328 272 C314 248 302 232 280 232 L140 232 C118 232 106 248 92 272 C80 292 68 308 46 312 " +
  "C20 316 -2 292 4 250 C10 206 24 148 38 102 C52 58 78 38 120 38 C148 38 170 44 210 44 Z";
const TRIGGER = "M82 34 C86 10 102 0 124 0 H150 V34 Z";
const BUMPER = "M54 80 C62 44 88 20 124 20 H158 V48 H124 C100 48 80 60 70 80 Z";

type C = (k: PadKey) => string;
const ring = (x: number, y: number, r: number, cls: string) =>
  `<circle class="part ${cls}" cx="${x}" cy="${y}" r="${r}"/><circle class="cap" cx="${x}" cy="${y}" r="${r - 9}"/>`;
const face = (x: number, y: number, glyph: (x: number, y: number) => string, cls: string) =>
  `<circle class="part ${cls}" cx="${x}" cy="${y}" r="12"/>${glyph(x, y)}`;
const letter = (t: string) => (x: number, y: number) => `<text class="glyph" x="${x}" y="${y}">${t}</text>`;
const shape = {
  tri: (x: number, y: number) => `<path class="sym" d="M${x} ${y - 5.5} L${x + 5.5} ${y + 4} H${x - 5.5} Z"/>`,
  circ: (x: number, y: number) => `<circle class="sym" cx="${x}" cy="${y}" r="5"/>`,
  cross: (x: number, y: number) =>
    `<path class="sym" d="M${x - 4.5} ${y - 4.5} L${x + 4.5} ${y + 4.5} M${x + 4.5} ${y - 4.5} L${x - 4.5} ${y + 4.5}"/>`,
  sq: (x: number, y: number) => `<rect class="sym" x="${x - 4.5}" y="${y - 4.5}" width="9" height="9"/>`,
};
const dpad = (x: number, y: number, cls: string) =>
  `<path class="part ${cls}" d="M${x - 7} ${y - 20} H${x + 7} V${y - 7} H${x + 20} V${y + 7} H${x + 7} V${y + 20} H${x - 7} V${y + 7} H${x - 20} V${y - 7} H${x - 7} Z"/>`;
const pill = (x: number, y: number, cls: string) =>
  `<rect class="part ${cls}" x="${x - 8}" y="${y - 5}" width="16" height="10" rx="5"/>`;

type Layout = {
  names: Record<PadKey, string>;
  draw: (c: C) => string;
  glyphs: Record<"LT" | "RT" | "LB" | "RB", string>;
};

// Face buttons keep the game's names (A is the bottom button); each layout only changes the drawing.
const LAYOUTS: Record<PadLayout, Layout> = {
  xbox: {
    names: { LT: "LT", RT: "RT", LB: "LB", RB: "RB", A: "A", B: "B", X: "X", Y: "Y", LS: "LEFT STICK", RS: "RIGHT STICK", DP: "D-PAD", VIEW: "VIEW", MENU: "MENU" },
    draw: (c) =>
      ring(120, 108, 26, c("LS")) + dpad(158, 176, c("DP")) + ring(262, 176, 24, c("RS")) +
      pill(180, 100, c("VIEW")) + pill(240, 100, c("MENU")) + `<circle class="part" cx="210" cy="72" r="10"/>` +
      face(304, 80, letter("Y"), c("Y")) + face(278, 106, letter("X"), c("X")) +
      face(330, 106, letter("B"), c("B")) + face(304, 132, letter("A"), c("A")),
    glyphs: { LT: "LT", RT: "RT", LB: "LB", RB: "RB" },
  },
  playstation: {
    names: { LT: "L2", RT: "R2", LB: "L1", RB: "R1", A: "CROSS", B: "CIRCLE", X: "SQUARE", Y: "TRIANGLE", LS: "LEFT STICK", RS: "RIGHT STICK", DP: "D-PAD", VIEW: "CREATE", MENU: "OPTIONS" },
    draw: (c) =>
      `<rect class="part" x="166" y="56" width="88" height="50" rx="4"/>` +
      dpad(116, 104, c("DP")) + ring(158, 172, 24, c("LS")) + ring(262, 172, 24, c("RS")) +
      pill(150, 66, c("VIEW")) + pill(270, 66, c("MENU")) + `<circle class="part" cx="210" cy="140" r="8"/>` +
      face(304, 80, shape.tri, c("Y")) + face(278, 106, shape.sq, c("X")) +
      face(330, 106, shape.circ, c("B")) + face(304, 132, shape.cross, c("A")),
    glyphs: { LT: "L2", RT: "R2", LB: "L1", RB: "R1" },
  },
  switch: {
    names: { LT: "ZL", RT: "ZR", LB: "L", RB: "R", A: "B", B: "A", X: "Y", Y: "X", LS: "LEFT STICK", RS: "RIGHT STICK", DP: "D-PAD", VIEW: "MINUS", MENU: "PLUS" },
    draw: (c) =>
      ring(120, 108, 26, c("LS")) + dpad(158, 176, c("DP")) + ring(262, 176, 24, c("RS")) +
      `<path class="part ${c("VIEW")}" d="M173 100 H187"/><path class="part ${c("MENU")}" d="M233 100 H247 M240 93 V107"/>` +
      `<rect class="part" x="184" y="124" width="12" height="12" rx="2"/><circle class="part" cx="232" cy="130" r="7"/>` +
      face(304, 80, letter("X"), c("Y")) + face(278, 106, letter("Y"), c("X")) +
      face(330, 106, letter("A"), c("B")) + face(304, 132, letter("B"), c("A")),
    glyphs: { LT: "ZL", RT: "ZR", LB: "L", RB: "R" },
  },
};

// Leader routes (button point, bends, label y). Left labels sit left, right labels right; lines never cross.
const ROUTES: Record<PadKey, { side: "l" | "r"; pts: number[][]; y: number }> = {
  RT: { side: "r", pts: [[338, 17]], y: 10 },
  RB: { side: "r", pts: [[346, 40]], y: 36 },
  MENU: { side: "r", pts: [[240, 95], [240, 60]], y: 62 },
  Y: { side: "r", pts: [[316, 80]], y: 86 },
  B: { side: "r", pts: [[342, 106]], y: 110 },
  A: { side: "r", pts: [[316, 132]], y: 134 },
  X: { side: "r", pts: [[278, 118], [278, 150]], y: 158 },
  RS: { side: "r", pts: [[286, 176]], y: 182 },
  LT: { side: "l", pts: [[82, 17]], y: 10 },
  LB: { side: "l", pts: [[74, 40]], y: 36 },
  VIEW: { side: "l", pts: [[180, 95], [180, 60]], y: 62 },
  LS: { side: "l", pts: [[94, 108]], y: 108 },
  DP: { side: "l", pts: [[138, 176]], y: 176 },
};

function leader(key: PadKey, action: string | undefined, names: Record<PadKey, string>): string {
  const r = ROUTES[key];
  const right = r.side === "r";
  const [bend, knee, end] = right ? [400, 410, 440] : [20, 10, -20];
  const last = r.pts[r.pts.length - 1];
  const pts = [...r.pts, [bend, last[1]], [knee, r.y], [end, r.y]].map((p) => p.join(",")).join(" ");
  const tx = right ? 448 : -28;
  const k = `<tspan class="key">${names[key]}</tspan>`;
  const a = `<tspan class="act${action ? "" : " none"}"${right ? ' dx="10"' : ""}>${esc(cut(brief(action ?? "Default"), 30))}</tspan>`;
  const label = right ? k + a : a + k.replace("<tspan ", '<tspan dx="10" ');
  const title = action ? `<title>${esc(action)}</title>` : "";
  return (
    `<g>${title}<polyline class="lead" points="${pts}"/>` +
    `<circle class="pin" cx="${r.pts[0][0]}" cy="${r.pts[0][1]}" r="2.5"/>` +
    `<text class="lbl ${right ? "r" : "l"}" x="${tx}" y="${r.y}">${label}</text></g>`
  );
}

/** `bindings`: what each pad button does, by drawing key. Buttons missing from it use the game's default. */
export function padSVG(layout: PadLayout, bindings: Partial<Record<PadKey, string>>): string {
  const L = LAYOUTS[layout];
  const c: C = (k) => (bindings[k] ? "mapped" : "");
  const g = L.glyphs;
  const shoulders =
    `<path class="part ${c("LT")}" d="${TRIGGER}"/><path class="part ${c("RT")}" d="${TRIGGER}" transform="matrix(-1 0 0 1 420 0)"/>` +
    `<path class="part ${c("LB")}" d="${BUMPER}"/><path class="part ${c("RB")}" d="${BUMPER}" transform="matrix(-1 0 0 1 420 0)"/>`;
  const shoulderText =
    `<text class="glyph sm" x="124" y="14">${g.LT}</text><text class="glyph sm" x="296" y="14">${g.RT}</text>` +
    `<text class="glyph sm" x="110" y="31">${g.LB}</text><text class="glyph sm" x="310" y="31">${g.RB}</text>`;
  const leaders = (Object.keys(ROUTES) as PadKey[]).map((k) => leader(k, bindings[k], L.names)).join("");
  return `<svg class="pad" viewBox="-250 -12 920 336" role="img" aria-label="Controller bindings">${shoulders}${shoulderText}<path class="body" d="${BODY}"/>${L.draw(c)}${leaders}</svg>`;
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
type Cap = [qwerty: string, azerty: string, width: number];
const c1 = (s: string): Cap => [s, s, 1];
const ROWS: Cap[][] = [
  [["Esc", "Esc", 1], ..."1234567890-=".split("").map(c1), ["Back", "Back", 2]],
  [["Tab", "Tab", 1.5], ..."QWERTYUIOP[]".split("").map((q, i): Cap => [q, "AZERTYUIOP[]"[i], 1]), ["\\", "\\", 1.5]],
  [["Caps", "Caps", 1.75], ..."ASDFGHJKL;'".split("").map((q, i): Cap => [q, "QSDFGHJKLM'"[i], 1]), ["Enter", "Enter", 2.25]],
  [["Shift", "Shift", 2.25], ..."ZXCVBNM,./".split("").map((q, i): Cap => [q, "WXCVBN,;:!"[i], 1]), ["RShift", "RShift", 2.75]],
  [["Ctrl", "Ctrl", 1.25], ["Win", "Win", 1.25], ["Alt", "Alt", 1.25], ["Space", "Space", 6.25], ["RAlt", "RAlt", 1.25], ["RWin", "RWin", 1.25], ["Menu", "Menu", 1.25], ["RCtrl", "RCtrl", 1.25]],
];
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
      const y = ri * U;
      const text = act ? cut(act, Math.max(4, Math.floor((W - 10) / 5.6))) : "";
      out += `<g>${act ? `<title>${esc(act)}</title>` : ""}<rect class="keycap${act ? " mapped" : ""}" x="${x}" y="${y}" width="${W}" height="40" rx="3"/>`;
      out += `<text class="legend${act ? "" : " off"}" x="${x + 7}" y="${y + 14}">${esc(SHOWN[label] ?? label)}</text>`;
      if (act) out += `<text class="bind" x="${x + 7}" y="${y + 32}">${esc(text)}</text>`;
      out += "</g>";
      x += w * U;
    }
  });
  return `<svg class="kb" viewBox="-2 -2 664 224" role="img" aria-label="Keyboard bindings">${out}</svg>`;
}

export function mouseSVG(binds: Partial<Record<string, string>>): string {
  const t = (x: number, y: number, k: string) =>
    `<text class="legend${binds[k] ? "" : " off"}" x="${x}" y="${y}">${k}</text>` +
    (binds[k] ? `<text class="bind" x="${x}" y="${y + 16}">${esc(cut(binds[k] ?? "", 11))}</text>` : "");
  const side = (k: string, y: number) =>
    binds[k] ? `<text class="legend" x="18" y="${y}">${k}</text><text class="bind" x="18" y="${y + 16}">${esc(cut(binds[k] ?? "", 11))}</text>` : "";
  return `<svg class="kb" viewBox="-2 -2 150 224" role="img" aria-label="Mouse bindings">
    <path class="keycap" d="M73 2 C116 2 144 30 144 86 V150 C144 196 114 218 73 218 C32 218 2 196 2 150 V86 C2 30 30 2 73 2 Z"/>
    <path class="keycap ${binds.M1 ? "mapped" : ""}" d="M71 2 C30 4 4 30 4 86 H71 Z"/>
    <path class="keycap ${binds.M2 ? "mapped" : ""}" d="M75 2 C116 4 142 30 142 86 H75 Z"/>
    <rect class="keycap ${binds.M3 ? "mapped" : ""}" x="66" y="22" width="14" height="34" rx="7"/>
    <rect class="keycap ${binds.M4 ? "mapped" : ""}" x="-2" y="104" width="10" height="30" rx="3"/>
    ${t(14, 30, "M1")}${t(88, 30, "M2")}${side("M4", 118)}${side("M3", 160)}${side("M5", 190)}
  </svg>`;
}
