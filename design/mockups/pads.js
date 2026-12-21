// Our own controller and keyboard drawings for the mockups. No brand marks, no official art.
// Controller body is drawn in a 420 x 320 box (width:height ~1.5:1) and always rendered at 1:1.

const BODY =
  "M210 44 C250 44 272 38 300 38 C342 38 368 58 382 102 C396 148 410 206 416 250 C422 292 400 316 374 312 " +
  "C352 308 340 292 328 272 C314 248 302 232 280 232 L140 232 C118 232 106 248 92 272 C80 292 68 308 46 312 " +
  "C20 316 -2 292 4 250 C10 206 24 148 38 102 C52 58 78 38 120 38 C148 38 170 44 210 44 Z";
const TRIGGER = "M82 34 C86 10 102 0 124 0 H150 V34 Z";
const BUMPER = "M54 80 C62 44 88 20 124 20 H158 V48 H124 C100 48 80 60 70 80 Z";

const ring = (x, y, r, cls) => `<circle class="part ${cls}" cx="${x}" cy="${y}" r="${r}"/><circle class="cap" cx="${x}" cy="${y}" r="${r - 9}"/>`;
const face = (x, y, glyph, cls) => `<circle class="part ${cls}" cx="${x}" cy="${y}" r="12"/>${glyph(x, y)}`;
const letter = (t) => (x, y) => `<text class="glyph" x="${x}" y="${y}">${t}</text>`;
// PlayStation-style face symbols, drawn as plain outlines.
const shape = {
  tri: (x, y) => `<path class="sym" d="M${x} ${y - 5.5} L${x + 5.5} ${y + 4} H${x - 5.5} Z"/>`,
  circ: (x, y) => `<circle class="sym" cx="${x}" cy="${y}" r="5"/>`,
  cross: (x, y) => `<path class="sym" d="M${x - 4.5} ${y - 4.5} L${x + 4.5} ${y + 4.5} M${x + 4.5} ${y - 4.5} L${x - 4.5} ${y + 4.5}"/>`,
  sq: (x, y) => `<rect class="sym" x="${x - 4.5}" y="${y - 4.5}" width="9" height="9"/>`,
};
const dpad = (x, y, cls) =>
  `<path class="part ${cls}" d="M${x - 7} ${y - 20} H${x + 7} V${y - 7} H${x + 20} V${y + 7} H${x + 7} V${y + 20} H${x - 7} V${y + 7} H${x - 20} V${y - 7} H${x - 7} Z"/>`;
const pill = (x, y, cls) => `<rect class="part ${cls}" x="${x - 8}" y="${y - 5}" width="16" height="10" rx="5"/>`;

// Button positions per layout. Keys are the names used for bindings.
const LAYOUTS = {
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

// Leader routes for the Xbox-style layout (button point, bends, label y). Lines never cross.
const ROUTES = {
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

function leader(key, action, names, changed) {
  const r = ROUTES[key];
  const right = r.side === "r";
  const [bend, knee, end] = right ? [400, 410, 440] : [20, 10, -20];
  const last = r.pts[r.pts.length - 1];
  const pts = [...r.pts, [bend, last[1]], [knee, r.y], [end, r.y]].map((p) => p.join(",")).join(" ");
  const tx = right ? 448 : -28;
  const key_ = `<tspan class="key">${names[key]}</tspan>`;
  const act = `<tspan class="act${changed ? " hot" : ""}${action ? "" : " none"}">${action || "Unbound"}</tspan>`;
  const label = right ? key_ + act.replace("<tspan ", '<tspan dx="10" ') : act + key_.replace("<tspan ", '<tspan dx="10" ');
  return (
    `<polyline class="lead${changed ? " hot" : ""}" points="${pts}"/>` +
    `<circle class="pin${changed ? " hot" : ""}" cx="${r.pts[0][0]}" cy="${r.pts[0][1]}" r="2.5"/>` +
    `<text class="lbl ${right ? "r" : "l"}" x="${tx}" y="${r.y}">${label}</text>`
  );
}

// bindings: { KEY: "Action" }, changed: ["KEY"]. Without bindings, draws the bare controller.
window.padSVG = (layoutName, bindings = null, changed = []) => {
  const L = LAYOUTS[layoutName];
  const c = (k) => (changed.includes(k) ? "hot" : bindings && bindings[k] ? "mapped" : "");
  const g = L.glyphs;
  const shoulders =
    `<path class="part ${c("LT")}" d="${TRIGGER}"/><path class="part ${c("RT")}" d="${TRIGGER}" transform="matrix(-1 0 0 1 420 0)"/>` +
    `<path class="part ${c("LB")}" d="${BUMPER}"/><path class="part ${c("RB")}" d="${BUMPER}" transform="matrix(-1 0 0 1 420 0)"/>`;
  const shoulderText =
    `<text class="glyph sm" x="124" y="14">${g.LT}</text><text class="glyph sm" x="296" y="14">${g.RT}</text>` +
    `<text class="glyph sm" x="110" y="31">${g.LB}</text><text class="glyph sm" x="310" y="31">${g.RB}</text>`;
  const leaders = bindings ? Object.keys(ROUTES).map((k) => leader(k, bindings[k], L.names, changed.includes(k))).join("") : "";
  const box = bindings ? "-220 -12 860 336" : "-12 -12 444 336";
  return `<svg class="pad" viewBox="${box}" style="max-width:${bindings ? 860 : 444}px" role="img" aria-label="Controller">
    ${shoulders}${shoulderText}<path class="body" d="${BODY}"/>${L.draw(c)}${leaders}</svg>`;
};

// ---------- Keyboard (60 % layout) and mouse ----------
const U = 44;
const ROWS = [
  [["Esc", 1], ["1", 1], ["2", 1], ["3", 1], ["4", 1], ["5", 1], ["6", 1], ["7", 1], ["8", 1], ["9", 1], ["0", 1], ["-", 1], ["=", 1], ["Back", 2]],
  [["Tab", 1.5], ["Q", 1], ["W", 1], ["E", 1], ["R", 1], ["T", 1], ["Y", 1], ["U", 1], ["I", 1], ["O", 1], ["P", 1], ["[", 1], ["]", 1], ["\\", 1.5]],
  [["Caps", 1.75], ["A", 1], ["S", 1], ["D", 1], ["F", 1], ["G", 1], ["H", 1], ["J", 1], ["K", 1], ["L", 1], [";", 1], ["'", 1], ["Enter", 2.25]],
  [["Shift", 2.25], ["Z", 1], ["X", 1], ["C", 1], ["V", 1], ["B", 1], ["N", 1], ["M", 1], [",", 1], [".", 1], ["/", 1], ["Shift ", 2.75]],
  [["Ctrl", 1.25], ["Win", 1.25], ["Alt", 1.25], ["Space", 6.25], ["Alt ", 1.25], ["Win ", 1.25], ["Menu", 1.25], ["Ctrl ", 1.25]],
];

window.keyboardSVG = (binds, changed = []) => {
  let out = "";
  ROWS.forEach((row, ri) => {
    let x = 0;
    for (const [k, w] of row) {
      const a = binds[k];
      const cls = changed.includes(k) ? "hot" : a ? "mapped" : "";
      const W = w * U - 4;
      const y = ri * U;
      out += `<rect class="keycap ${cls}" x="${x}" y="${y}" width="${W}" height="40" rx="3"/>`;
      out += `<text class="legend${a ? "" : " off"}" x="${x + 7}" y="${y + 14}">${k.trim()}</text>`;
      if (a) out += `<text class="bind${changed.includes(k) ? " hot" : ""}" x="${x + 7}" y="${y + 32}">${a}</text>`;
      x += w * U;
    }
  });
  return `<svg class="kb" viewBox="-2 -2 664 224" style="max-width:664px" role="img" aria-label="Keyboard">${out}</svg>`;
};

// Mouse: our own outline, buttons split at the top.
window.mouseSVG = (binds) => {
  const t = (x, y, k, cls = "") =>
    `<text class="legend${binds[k] ? "" : " off"}" x="${x}" y="${y}">${k}</text>` +
    (binds[k] ? `<text class="bind ${cls}" x="${x}" y="${y + 16}">${binds[k]}</text>` : "");
  return `<svg class="kb" viewBox="-2 -2 150 224" style="max-width:150px" role="img" aria-label="Mouse">
    <path class="keycap" d="M73 2 C116 2 144 30 144 86 V150 C144 196 114 218 73 218 C32 218 2 196 2 150 V86 C2 30 30 2 73 2 Z"/>
    <path class="keycap mapped" d="M71 2 C30 4 4 30 4 86 H71 Z"/>
    <path class="keycap mapped" d="M75 2 C116 4 142 30 142 86 H75 Z"/>
    <rect class="keycap" x="66" y="22" width="14" height="34" rx="7"/>
    <rect class="keycap ${binds.M4 ? "mapped" : ""}" x="-2" y="104" width="10" height="30" rx="3"/>
    ${t(14, 30, "M1")}${t(88, 30, "M2")}
    ${binds.M4 ? `<text class="legend" x="18" y="118">M4</text><text class="bind" x="18" y="134">${binds.M4}</text>` : ""}
  </svg>`;
};
