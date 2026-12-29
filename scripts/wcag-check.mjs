// What axe cannot decide by itself, for WCAG 2.2 AA, on every docs page in a real browser:
//   2.4.7   every control shows a visible change when the keyboard reaches it, in forced colours too
//   2.4.11  a control that takes focus is not hidden behind a sticky header or a bottom bar
//   1.4.12  nothing is cut off when a reader widens the spacing of text
//   1.4.11  borders of controls, focus rings and chart colours stand out 3 to 1, and text colours 4.5 to 1
// Usage: node scripts/wcag-check.mjs [slug ...] [--only=focus,forced,spacing,colours]
import { VIEWPORTS, launch, open, slugs, visit } from "./_browser.mjs";

const args = process.argv.slice(2);
const parts = (args.find((a) => a.startsWith("--only="))?.slice(7) ?? "focus,forced,spacing,colours").split(",");
const only = args.filter((a) => !a.startsWith("--"));
const pages = only.length ? only.map((s) => (s === "home" ? "" : s)) : slugs();
const browser = await launch();
const problems = new Set();
const note = (rule, where, what) => problems.add(`${rule}  ${where}: ${what}`);
let stops = 0;

/** The element with focus: where it is, whether anything of it can be seen, and a name for its kind. */
const focused = () => {
  const el = document.activeElement;
  if (!el || el === document.body) return null;
  const box = el.getBoundingClientRect();
  const kind = `${el.tagName.toLowerCase()}.${String(el.className.baseVal ?? el.className).split(" ").filter((c) => /^(lg|ls)-/.test(c)).slice(0, 2).join(".")}${el.dataset.variant ? `[${el.dataset.variant}]` : ""}${el.type ? `:${el.type}` : ""}`;
  let seen = false;
  const probes = [];
  for (const x of [0.05, 0.5, 0.95]) for (const y of [0.1, 0.5, 0.9]) probes.push([box.left + box.width * x, box.top + box.height * y]);
  for (const [x, y] of probes) {
    if (x < 0 || y < 0 || x >= innerWidth || y >= innerHeight) continue;
    const top = document.elementFromPoint(x, y);
    if (top && (top === el || el.contains(top) || top.contains(el) || top.closest("label")?.contains(el) || top.parentElement?.contains(el))) seen = true;
  }
  return { kind, seen, x: box.left, y: box.top, w: box.width, h: box.height, name: (el.getAttribute("aria-label") ?? el.textContent ?? "").trim().slice(0, 30) };
};

async function walk(page, slug, key, limit, onStop) {
  let first = null;
  for (let i = 0; i < limit; i++) {
    await page.keyboard.press(key);
    const at = await page.evaluate(focused);
    if (!at) break;
    const id = `${at.kind}|${at.name}|${Math.round(at.x)}`;
    if (i > 0 && id === first) break;
    first ??= id;
    stops++;
    await onStop(at, slug || "home");
  }
}

for (const mode of ["focus", "forced"].filter((m) => parts.includes(m))) {
  const looked = new Set();
  for (const theme of mode === "focus" ? ["light", "dark"] : ["light"]) {
    const { context, page } = await open(browser, { viewport: { width: 1100, height: 700 }, theme });
    if (mode === "forced") await page.emulateMedia({ forcedColors: "active" });
    for (const slug of pages) {
      await visit(page, slug);
      const look = async (at, where) => {
        if (!at.seen) note("2.4.11 focus hidden", `${where} ${mode}`, `${at.kind} "${at.name}" at y ${Math.round(at.y)}`);
        const key = `${theme}|${at.kind}`;
        if (looked.has(key) || !at.w || !at.h) return;
        looked.add(key);
        const ref = await page.evaluateHandle(() => document.activeElement);
        const show = (on) => (on ? ref.evaluate((e) => e.focus({ preventScroll: true })) : page.evaluate(() => { const e = document.activeElement; if (!e.matches(".lg-otp__input")) e.addEventListener("focusout", (v) => v.stopImmediatePropagation(), { capture: true, once: true }); e.blur(); }));
        // Close to the control first; a component may also show focus on the box around it, so then the whole screen.
        const near = { x: Math.max(0, at.x - 8), y: Math.max(0, at.y - 8) };
        near.width = Math.min(1100 - near.x, at.w + 16);
        near.height = Math.min(700 - near.y, at.h + 16);
        let changed = 0;
        for (const clip of [near, { x: 0, y: 0, width: 1100, height: 700 }]) {
          if (clip.width < 1 || clip.height < 1) continue;
          const on = await page.screenshot({ clip, caret: "hide" });
          await show(false);
          const off = await page.screenshot({ clip, caret: "hide" });
          await show(true);
          changed = await page.evaluate(async ([a, b]) => {
            const read = async (s) => { const i = await createImageBitmap(await (await fetch(`data:image/png;base64,${s}`)).blob()); const c = new OffscreenCanvas(i.width, i.height).getContext("2d"); c.drawImage(i, 0, 0); return c.getImageData(0, 0, i.width, i.height).data; };
            const [p, q] = [await read(a), await read(b)];
            const lum = (d, i) => { const f = (v) => ((v /= 255) <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4); return 0.2126 * f(d[i]) + 0.7152 * f(d[i + 1]) + 0.0722 * f(d[i + 2]); };
            let strong = 0;
            for (let i = 0; i < p.length; i += 4) { const x = lum(p, i), y = lum(q, i); if ((Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05) >= 3) strong++; }
            return strong;
          }, [on.toString("base64"), off.toString("base64")]);
          if (changed >= 24) break;
        }
        if (changed < 24) note("2.4.7 focus not visible", `${where} ${mode} ${theme}`, `${at.kind} "${at.name}" (${changed} px change at 3 to 1)`);
      };
      // The navigation around the page is walked once, on the home page; elsewhere the walk starts at the content.
      const from = (end) => page.evaluate((end) => { const main = document.querySelector(".docs-article, .docs-full") ?? document.body; document.activeElement?.blur(); getSelection().selectAllChildren(main); if (end) getSelection().collapseToEnd(); else getSelection().collapseToStart(); if (end) scrollTo(0, document.documentElement.scrollHeight); }, end);
      if (slug) await from(false);
      await walk(page, slug, "Tab", 160, look);
      // Backwards from the end of the page: this is where a sticky header covers what takes focus.
      if (mode === "forced" || theme === "dark") continue;
      await from(true);
      await walk(page, slug, "Shift+Tab", 160, look);
    }
    await context.close();
  }
}

if (parts.includes("spacing")) {
  for (const size of ["phone", "desktop"]) {
    const { context, page } = await open(browser, { viewport: VIEWPORTS[size] });
    const cut = () => {
      const out = [];
      for (const el of document.querySelectorAll("body *")) {
        if (!el.getClientRects().length || el.closest(".lg-sr-only, svg, [aria-hidden=true], .lg-skip")) continue;
        const says = [...el.childNodes].some((n) => n.nodeType === 3 && n.nodeValue.trim());
        if (!says) continue;
        const range = document.createRange();
        range.selectNodeContents(el);
        const text = range.getBoundingClientRect();
        for (let p = el; p && p !== document.body; p = p.parentElement) {
          const c = getComputedStyle(p);
          if (/(auto|scroll)/.test(c.overflowX + c.overflowY)) break;
          if (/(hidden|clip)/.test(c.overflowX + c.overflowY) && c.textOverflow !== "ellipsis" && !(c.webkitLineClamp > 0)) {
            const b = p.getBoundingClientRect();
            if (text.right > b.right + 2 || text.bottom > b.bottom + 3 || text.left < b.left - 2) out.push(`${p.className || p.tagName} cuts "${el.textContent.trim().slice(0, 30)}"`);
          }
        }
        // A box of a fixed height whose text runs out of it.
        const own = getComputedStyle(el), box = el.getBoundingClientRect();
        if (own.display !== "inline" && own.position !== "absolute" && text.height > box.height + 4 && box.height > 0) out.push(`${el.className || el.tagName} is lower than its text "${el.textContent.trim().slice(0, 30)}"`);
      }
      return [...new Set(out)];
    };
    for (const slug of pages) {
      await visit(page, slug);
      const before = new Set(await page.evaluate(cut));
      await page.addStyleTag({ content: "* { line-height: 1.5 !important; letter-spacing: 0.12em !important; word-spacing: 0.16em !important; } p { margin-bottom: 2em !important; }" });
      await page.waitForTimeout(120);
      for (const what of await page.evaluate(cut)) if (!before.has(what)) note("1.4.12 text spacing", `${slug || "home"} ${size}`, what);
      const wide = await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
      if (wide > 1) note("1.4.12 text spacing", `${slug || "home"} ${size}`, `the page scrolls sideways by ${wide} px`);
    }
    await context.close();
  }
}

if (parts.includes("colours")) {
  for (const theme of ["light", "dark"]) {
    const { context, page } = await open(browser, { theme });
    await visit(page, "");
    const pairs = [];
    const text = ["fg", "fg-2", "fg-muted", "fg-subtle", "primary", "success-fg", "warning-fg", "danger-fg", "info-fg"];
    for (const t of text) for (const b of ["bg", "bg-alt", "bg-elevated", "bg-hover"]) pairs.push([t, b, 4.5]);
    for (const s of ["success", "warning", "danger", "info"]) pairs.push([`${s}-fg`, `${s}-soft`, 4.5], [`on-${s}`, s, 4.5]);
    pairs.push(["on-primary", "primary", 4.5], ["on-primary", "primary-hover", 4.5], ["on-primary", "primary-active", 4.5], ["on-danger", "danger-hover", 4.5], ["primary", "primary-soft", 4.5], ["primary", "primary-soft-hover", 4.5], ["on-inverse", "bg-inverse", 4.5], ["fg", "highlight", 4.5], ["fg", "primary-border", 4.5]);
    for (const c of ["comment", "keyword", "string", "number", "fn", "attr"]) pairs.push([`code-${c}`, "bg-alt", 4.5]);
    for (const b of ["bg", "bg-alt", "bg-elevated"]) for (const m of ["border-control", "ring", "chart-1", "chart-2", "chart-3", "chart-4", "chart-5", "chart-6"]) pairs.push([m, b, 3]);
    const low = await page.evaluate((list) => {
      const c = new OffscreenCanvas(1, 1).getContext("2d");
      const css = getComputedStyle(document.documentElement);
      const probe = document.createElement("i");
      document.querySelector(".lg-app").append(probe);
      const lum = (name) => { probe.style.color = `var(--lg-${name})`; c.fillStyle = getComputedStyle(probe).color; c.fillRect(0, 0, 1, 1); const f = (v) => ((v /= 255) <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4); const d = c.getImageData(0, 0, 1, 1).data; return 0.2126 * f(d[0]) + 0.7152 * f(d[1]) + 0.0722 * f(d[2]); };
      return list.map(([a, b, min]) => { const x = lum(a), y = lum(b); return [a, b, min, (Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05)]; }).filter(([, , min, r]) => r < min).map(([a, b, min, r]) => `--lg-${a} on --lg-${b} is ${r.toFixed(2)}, needs ${min}`);
    }, pairs);
    for (const l of low) note("1.4.3 / 1.4.11 contrast", theme, l);
    await context.close();
  }
}

await browser.close();
const max = Number(args.find((a) => a.startsWith("--max="))?.slice(6) ?? 40);
for (const p of [...problems].slice(0, max)) console.log(p);
console.log(problems.size ? `\n${problems.size} problems (${stops} keyboard stops)` : `ok: ${pages.length} pages, ${stops} keyboard stops; ${parts.join(", ")}`);
process.exit(problems.size ? 1 : 0);
