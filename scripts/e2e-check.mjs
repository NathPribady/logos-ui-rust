// Operates the examples of the documentation in a real browser, by mouse and by keyboard, and checks what they do:
// state, focus, announcements, form values. Each file in scripts/e2e covers a group of components.
// Usage: node scripts/e2e-check.mjs [name ...] [--sizes=desktop,phone] [--motion] [--verbose] [--shots=dir] [--retries=1] [--font="DejaVu Sans"]
// --motion runs with animations on (the default asks for reduced motion, which is also how most checks run fastest).
// --font swaps the typeface, to run as a machine without Inter does (the CI runner falls back to a wider font).
// A file that fails is run again, --retries times, before it counts: a busy machine can miss a wait. A file that
// only passes on a second run is named, so a real fault that comes and goes does not stay hidden.
import { mkdirSync, readdirSync } from "node:fs";
import { VIEWPORTS, launch, open, visit } from "./_browser.mjs";

const args = process.argv.slice(2);
const flag = (name, fallback) => args.find((a) => a.startsWith(`--${name}=`))?.split("=")[1] ?? fallback;
const sizes = flag("sizes", "desktop,phone").split(",");
const shots = flag("shots", "");
const verbose = args.includes("--verbose");
const retries = Number(flag("retries", "1"));
const only = args.filter((a) => !a.startsWith("--"));
const files = readdirSync(new URL("./e2e/", import.meta.url))
  .filter((f) => f.endsWith(".mjs"))
  .map((f) => f.slice(0, -4))
  .filter((name) => !only.length || only.includes(name))
  .sort();
if (shots) mkdirSync(shots, { recursive: true });

const browser = await launch();
let [checks, failed, retried] = [0, 0, 0];

/** Runs one file at one size in a fresh page and returns what went wrong. */
async function run(name, test, size) {
  const { context, page, errors } = await open(browser, { viewport: VIEWPORTS[size], theme: "light", touch: size !== "desktop", motion: args.includes("--motion"), font: flag("font", "") });
  const problems = [];
  let count = 0;
  const note = (ok, what, detail = "") => {
    count++;
    if (!ok) problems.push(`${what} ${detail}`.trim());
    if (verbose) console.log(ok ? "  ok  " : "  FAIL", what, ok ? "" : detail);
  };
  const t = {
    size,
    visit: (slug) => visit(page, slug),
    ok: (condition, what) => note(!!condition, what),
    eq: (got, want, what) => note(JSON.stringify(got) === JSON.stringify(want), what, `(got ${JSON.stringify(got)}, expected ${JSON.stringify(want)})`),
    /** The preview of one example, by the id of its heading. */
    demo: (id) => page.locator(`.docs-section:has(> h2#${id}) .docs-example__preview`),
    shot: (label) => (shots ? page.screenshot({ path: `${shots}/${label}-${size}.png` }) : undefined),
  };
  if (verbose) console.log(`${name} (${size})`);
  try {
    await test.default(page, t);
  } catch (e) {
    problems.push(`stopped: ${String(e).split("\n").slice(0, 3).join(" | ")}`);
  }
  problems.push(...errors);
  await context.close();
  return { problems, count };
}

for (const size of sizes)
  for (const name of files) {
    const test = await import(`./e2e/${name}.mjs`);
    // A file can say which sizes it is written for: `export const sizes = ["desktop"]`.
    if (test.sizes && !test.sizes.includes(size)) continue;
    let result = await run(name, test, size);
    for (let again = 0; again < retries && result.problems.length; again++) {
      const first = result.problems;
      result = await run(name, test, size);
      if (!result.problems.length) {
        retried++;
        console.log(`note: ${name} (${size}) passed on a second run; the first said:\n  ${first.join("\n  ")}`);
      }
    }
    checks += result.count;
    if (result.problems.length) {
      failed++;
      console.log(`FAIL ${name} (${size})\n  ${result.problems.join("\n  ")}`);
    }
  }
await browser.close();
console.log(failed ? `${failed} files with problems` : `ok: ${files.length} files, ${checks} checks (${sizes.join(", ")}${args.includes("--motion") ? ", with motion" : ""})${retried ? `; ${retried} needed a second run` : ""}`);
process.exit(failed ? 1 : 0);
