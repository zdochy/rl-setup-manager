// Shared frame for the static mockups: icon sprite, sidebar and top bar.
// Each page sets <body data-page="..." data-title="..." data-game="closed|running|unknown">.

const ICONS = {
  mark: '<path d="M3 3h11l3 3v11H3z"/><path d="M7 13l6-6M7 9.5L9.5 7M10.5 13L13 10.5"/>',
  home: '<path d="M3 9l7-6 7 6M5 7.5V17h10V7.5M8.5 17v-5h3v5"/>',
  presets: '<path d="M4 4h12v4H4zM4 11h12v5H4z"/><path d="M7 6h3M7 13.5h5"/>',
  pro: '<path d="M10 2.5l6 2.5v4.5c0 4-2.7 6.6-6 8-3.3-1.4-6-4-6-8V5z"/><path d="M7.5 9.5l2 2 3-3.5"/>',
  featured: '<path d="M10 2.5l1.8 5.7 5.7 1.8-5.7 1.8-1.8 5.7-1.8-5.7-5.7-1.8 5.7-1.8z"/>',
  share: '<path d="M10 3v9M6.5 6.5L10 3l3.5 3.5"/><path d="M4 10v7h12v-7"/>',
  backup: '<path d="M3.5 10a6.5 6.5 0 1 0 2-4.7"/><path d="M3.5 3v3.5H7"/><path d="M10 6.5V10l2.5 2"/>',
  camera: '<path d="M2.5 6h4l1.5-2h4l1.5 2h4v10h-15z"/><circle cx="10" cy="10.5" r="3"/>',
  keyboard: '<path d="M2.5 5h15v10h-15z"/><path d="M5.5 8h1M9.5 8h1M13.5 8h1M5.5 11h1M13.5 11h1M8 12h4"/>',
  controller: '<path d="M6 5h8c2.5 0 3.5 2 4 5l.5 3.5c.3 2-1.8 3-3 1.6L13.5 13h-7l-2 2.1c-1.2 1.4-3.3.4-3-1.6L2 10c.5-3 1.5-5 4-5z"/><path d="M6.5 8v3M5 9.5h3"/><path d="M13 8.5h.5M14.5 10h.5"/>',
  video: '<path d="M2.5 4h15v10h-15z"/><path d="M7 17h6M10 14v3"/>',
  search: '<circle cx="9" cy="9" r="5"/><path d="M13 13l4 4"/>',
  copy: '<path d="M7 7h10v10H7z"/><path d="M4 13V3h10"/>',
  check: '<path d="M4 10.5l4 4 8-9"/>',
  x: '<path d="M5 5l10 10M15 5L5 15"/>',
  plus: '<path d="M10 4v12M4 10h12"/>',
  chevron: '<path d="M8 5l5 5-5 5"/>',
  down: '<path d="M5 8l5 5 5-5"/>',
  alert: '<path d="M10 3l8 14H2z"/><path d="M10 8v4M10 14v1"/>',
  lock: '<path d="M4.5 9h11v8h-11z"/><path d="M7 9V6.5a3 3 0 0 1 6 0V9"/>',
  restore: '<path d="M4 10a6 6 0 1 0 1.8-4.3"/><path d="M4 3.5V7h3.5"/>',
  external: '<path d="M11 3h6v6M17 3l-8 8"/><path d="M14 12v5H3V6h5"/>',
  mix: '<path d="M4 6h8M15 6h1M4 14h1M8 14h8"/><path d="M12 3.5v5M5 11.5v5"/>',
  import: '<path d="M10 3v9M6.5 8.5L10 12l3.5-3.5"/><path d="M4 10v7h12v-7"/>',
  power: '<path d="M10 3v7"/><path d="M6 5.5a6 6 0 1 0 8 0"/>',
  trash: '<path d="M4 6h12M8 6V4h4v2M5.5 6l.8 11h7.4l.8-11"/>',
  dots: '<path d="M5 10h.5M10 10h.5M15 10h.5"/>',
};

window.icon = (name, cls = "") =>
  `<svg class="i ${cls}" viewBox="0 0 20 20" aria-hidden="true">${ICONS[name]}</svg>`;

const NAV = [
  ["Library", null],
  ["home", "Home", "home.html"],
  ["presets", "My presets", "my-presets.html", "12"],
  ["pro", "Pro presets", "pros.html", "318"],
  ["featured", "Featured", "pros.html", "6"],
  ["Tools", null],
  ["share", "Share & import", "share.html"],
  ["controller", "Bindings", "bindings-controller.html"],
  ["backup", "Backups", "backups.html", "9"],
];

const GAME = {
  closed: ['', "Game closed", "safe to apply"],
  running: ["danger", "Game running", "close it to apply"],
  unknown: ["warn", "Unknown game version", "writing disabled"],
};

function frame() {
  const b = document.body;
  const page = b.dataset.page;
  const [dotCls, state, hint] = GAME[b.dataset.game || "closed"];
  const nav = NAV.map(([a, label, href, count]) =>
    label === null
      ? `<div class="group">${a}</div>`
      : `<a href="${href}" class="${a === page ? "active" : ""}">${icon(a)}<span>${label}</span>${count ? `<span class="count">${count}</span>` : ""}</a>`
  ).join("");

  const content = b.innerHTML;
  b.innerHTML = `
  <div class="app">
    <div class="brand">${icon("mark", "mark")}<span>RL Setup Manager</span></div>
    <header class="topbar">
      <span class="crumb">${b.dataset.title || ""}</span>
      <span class="spacer"></span>
      <span class="status"><span class="dot ${dotCls}"></span><b>${state}</b><span>${hint}</span></span>
      <span class="vsep"></span>
      <span class="status">Game build <b>v2.51</b></span>
      <span class="vsep"></span>
      <span class="status">Save format <b class="${b.dataset.game === "unknown" ? "warn" : ""}">${b.dataset.game === "unknown" ? "not recognized" : "recognized"}</b></span>
    </header>
    <nav class="nav">${nav}
      <div class="foot">v0.1.0 · offline · no telemetry</div>
    </nav>
    <main class="main">${content}</main>
  </div>
  <div class="sample">Mockup · sample data</div>`;
}

frame();
document.querySelectorAll("[data-i]").forEach((el) => {
  el.insertAdjacentHTML("afterbegin", icon(el.dataset.i, el.dataset.cls || ""));
});
