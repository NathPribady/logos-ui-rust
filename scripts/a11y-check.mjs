// Runs axe-core on every docs page in a real browser, in light and dark themes, at desktop and phone sizes.
// Usage: node scripts/a11y-check.mjs [slug ...] [--themes=light,dark] [--sizes=desktop,phone] [--review]
// --review also lists what axe could not decide by itself (mostly contrast over images), for a human to look at.
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { VIEWPORTS, launch, open, slugs, visit } from "./_browser.mjs";

const args = process.argv.slice(2);
const flag = (name, fallback) => args.find((a) => a.startsWith(`--${name}=`))?.split("=")[1] ?? fallback;
const themes = flag("themes", "light,dark").split(",");
const sizes = flag("sizes", "desktop,phone").split(",");
const only = args.filter((a) => !a.startsWith("--"));
const pages = only.length ? only.map((s) => (s === "home" ? "" : s)) : slugs();
const axe = readFileSync(createRequire(import.meta.url).resolve("axe-core/axe.min.js"), "utf8");

// WCAG 2.5.8 exempts targets whose position is essential, such as pins on a map. Pins that overlap
// when zoomed out are therefore counted here instead of failing the run.
const EXEMPT = [{ rule: "target-size", html: /lg-map__(marker|bubble)/ }];

const browser = await launch();
const seen = new Map();
let views = 0;
let exempted = 0;
const review = new Map();
for (const theme of themes)
  for (const size of sizes) {
    const { context, page } = await open(browser, { viewport: VIEWPORTS[size], theme, touch: size !== "desktop" });
    for (const slug of pages) {
      await visit(page, slug);
      await page.addScriptTag({ content: axe });
      const results = await page.evaluate(() => window.axe.run(document, { runOnly: { type: "tag", values: ["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22aa", "best-practice"] }, resultTypes: ["violations", "incomplete"] }));
      views++;
      if (args.includes("--review"))
        for (const v of results.incomplete)
          for (const node of v.nodes) {
            const key = `${v.id} | ${node.target.join(" ")}`.replace(/_r_\w+_/g, "");
            if (!review.has(key)) review.set(key, `${v.id}  ${slug || "home"} ${theme}/${size}  ${node.target.join(" ")}  ${(node.any[0]?.message ?? node.failureSummary ?? "").slice(0, 140)}`);
          }
      for (const v of results.violations)
        for (const node of v.nodes) {
          if (EXEMPT.some((e) => e.rule === v.id && e.html.test(node.html))) {
            exempted++;
            continue;
          }
          const key = `${v.id} | ${slug || "home"} | ${node.target.join(" ")}`;
          if (!seen.has(key)) seen.set(key, { rule: v.id, impact: v.impact, help: v.help, page: slug || "home", where: `${theme}/${size}`, target: node.target.join(" "), summary: (node.failureSummary ?? "").split("\n").slice(1, 3).join(" ").trim(), html: node.html.slice(0, 160) });
        }
    }
    await context.close();
  }
await browser.close();

const byRule = {};
for (const item of seen.values()) (byRule[item.rule] ??= []).push(item);
for (const [rule, items] of Object.entries(byRule)) {
  console.log(`\n${rule} (${items[0].impact}): ${items[0].help} [${items.length}]`);
  for (const item of items.slice(0, Number(flag("max", "8")))) console.log(`  ${item.page} ${item.where}: ${item.target}\n    ${item.summary}\n    ${item.html}`);
  if (items.length > Number(flag("max", "8"))) console.log(`  ... and ${items.length - Number(flag("max", "8"))} more`);
}
if (review.size) console.log(`\nFor review (${review.size}):\n  ${[...review.values()].join("\n  ")}`);
if (exempted) console.log(`\nnote: ${exempted} overlapping map pins and circles were skipped (essential-position exception of WCAG 2.5.8)`);
console.log(seen.size ? `\n${seen.size} violations across ${views} page views` : `ok: no axe violations in ${views} page views (${pages.length} pages; ${themes.join(", ")}; ${sizes.join(", ")})`);
process.exit(seen.size ? 1 : 0);
