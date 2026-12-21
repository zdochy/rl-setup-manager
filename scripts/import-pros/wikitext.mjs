// Reads template calls like {{Camera settings table|fov=110|...}} out of wikitext.
// Plain text parsing only: nothing from the page is evaluated or executed.

/** Returns the parameters of every call to `name` (case-insensitive), as plain objects. */
export function findTemplates(wikitext, name) {
  const text = wikitext.replace(/<!--[\s\S]*?-->/g, "");
  const out = [];
  const open = new RegExp(`\\{\\{\\s*${name.replace(/[.*+?^${}()|[\]\\]/g, "\\$&").replace(/ /g, "[ _]")}\\s*(?=[|}])`, "gi");
  for (const m of text.matchAll(open)) {
    const body = innerUntilClose(text, m.index + m[0].length);
    if (body !== null) out.push(parseParams(body));
  }
  return out;
}

// Text from `start` to the "}}" that closes the template opened just before it.
function innerUntilClose(text, start) {
  let depth = 1;
  for (let i = start; i < text.length - 1; i++) {
    const two = text.slice(i, i + 2);
    if (two === "{{" || two === "[[") depth++, i++;
    else if (two === "}}" || two === "]]") {
      depth--;
      if (depth === 0) return text.slice(start, i);
      i++;
    }
  }
  return null;
}

// Splits on "|" at nesting depth 0, then "key=value". Positional parameters are ignored.
function parseParams(body) {
  const parts = [];
  let depth = 0;
  let cur = "";
  for (let i = 0; i < body.length; i++) {
    const two = body.slice(i, i + 2);
    if (two === "{{" || two === "[[") (depth++, (cur += two), i++);
    else if (two === "}}" || two === "]]") (depth--, (cur += two), i++);
    else if (body[i] === "|" && depth === 0) (parts.push(cur), (cur = ""));
    else cur += body[i];
  }
  parts.push(cur);
  const params = {};
  for (const part of parts.slice(1)) {
    const eq = part.indexOf("=");
    if (eq < 0) continue;
    const key = part.slice(0, eq).trim().toLowerCase();
    if (key) params[key] = part.slice(eq + 1).trim();
  }
  return params;
}
