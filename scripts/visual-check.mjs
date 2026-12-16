// Screenshots the docs at four sizes, from a 320px phone to a desktop, and fails on horizontal overflow or runtime errors.
// Usage: node scripts/visual-check.mjs [slug ...] [--theme=dark] [--sizes=small,phone,tablet,desktop] [--out=dir] [--viewport-only] [--font="DejaVu Sans"]
// --font swaps the typeface, to see how the layouts hold when Inter is missing and a wider system font takes over.
import { mkdirSync } from "node:fs";
import { VIEWPORTS, launch, open, slugs, visit } from "./_browser.mjs";

const args = process.argv.slice(2);
const flag = (name, fallback) => args.find((a) => a.startsWith(`--${name}=`))?.split("=")[1] ?? fallback;
const theme = flag("theme", "light");
const out = flag("out", "/tmp/shots");
const sizes = flag("sizes", "small,phone,tablet,desktop").split(",");
const font = flag("font", "");
const only = args.filter((a) => !a.startsWith("--"));
const pages = only.length ? only.map((s) => (s === "home" ? "" : s)) : slugs();
mkdirSync(out, { recursive: true });

const browser = await launch();
let failed = 0;
for (const size of sizes) {
  const { context, page, errors } = await open(browser, { viewport: VIEWPORTS[size], theme, touch: size !== "desktop" });
  for (const slug of pages) {
    errors.length = 0;
    try {
      await visit(page, slug);
    } catch (e) {
      console.log(`FAIL ${size} ${slug || "home"}: ${e.message.split("\n")[0]}`);
      failed++;
      continue;
    }
    if (font) {
      await page.addStyleTag({ content: `:root, .lg-root { --lg-font-sans: "${font}", sans-serif !important; }` });
      await page.evaluate(() => document.fonts.ready.then(() => new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)))));
    }
    const overflow = await page.evaluate(() => {
      const width = document.documentElement.clientWidth;
      if (document.documentElement.scrollWidth <= width + 1) return [];
      const wide = [];
      for (const el of document.querySelectorAll("body *")) {
        const r = el.getBoundingClientRect();
        if (r.width && r.right > width + 1 && !el.closest("[data-overflow-ok]")) {
          let clipped = false;
          for (let p = el.parentElement; p && p !== document.body; p = p.parentElement) {
            const o = getComputedStyle(p);
            if (/(auto|scroll|hidden|clip)/.test(o.overflowX)) clipped = true;
          }
          if (!clipped) wide.push(`${el.tagName.toLowerCase()}.${String(el.className).split(" ")[0]} (right ${Math.round(r.right)})`);
        }
      }
      return wide.slice(0, 5);
    });
    // A demo must also stay inside its own frame, which is narrower than the screen.
    const escaped = await page.evaluate(() => {
      const out = [];
      for (const frame of document.querySelectorAll(".docs-example__preview")) {
        const edge = frame.getBoundingClientRect();
        if (!edge.width) continue;
        for (const el of frame.querySelectorAll("*")) {
          const r = el.getBoundingClientRect();
          if (!r.width || !r.height || (r.right <= edge.right + 1 && r.left >= edge.left - 1)) continue;
          if (getComputedStyle(el).position === "fixed" || el.closest("[data-overflow-ok]")) continue;
          let clipped = false;
          for (let p = el.parentElement; p && p !== frame.parentElement; p = p.parentElement) {
            if (/(auto|scroll|hidden|clip)/.test(getComputedStyle(p).overflowX)) clipped = true;
          }
          if (!clipped) {
            out.push(`${el.tagName.toLowerCase()}.${String(el.className).split(" ")[0]} (${Math.round(r.left - edge.left)} to ${Math.round(r.right - edge.left)} of ${Math.round(edge.width)})`);
            break;
          }
        }
      }
      return out.slice(0, 5);
    });
    const problems = [...errors, ...(overflow.length ? [`horizontal overflow: ${overflow.join(", ")}`] : []), ...(escaped.length ? [`outside its demo frame: ${escaped.join(", ")}`] : [])];
    if (problems.length) {
      failed++;
      console.log(`FAIL ${size} ${slug || "home"}\n  ${problems.join("\n  ")}`);
    }
    await page.screenshot({ path: `${out}/${slug || "home"}-${size}-${theme}.png`, fullPage: !args.includes("--viewport-only") });
  }
  await context.close();
}
await browser.close();
console.log(failed ? `${failed} page views with problems` : `ok: ${pages.length} pages x ${sizes.length} sizes (${theme}${font ? `, ${font}` : ""})`);
process.exit(failed ? 1 : 0);
