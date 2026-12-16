// Checks that the Rust components write the same markup as the React library.
//
// Both documentation sites show the same examples under the same ids. This script renders every example of the
// React docs on a server (the React repository must be checked out and installed next to this one, or at
// LOGOS_UI_REACT), reads the same example from the built Rust docs (docs/dist), reduces both to a canonical form
// (attribute order, generated ids, style formatting) and reports where they differ.
//
//   node scripts/parity.mjs                 every page
//   node scripts/parity.mjs button tabs     some pages
//   node scripts/parity.mjs --show button/variants   print both canonical forms of one example
//   node scripts/parity.mjs --dump out.json write what React renders, with each example's source
//
// Differences that are intended are listed, with the reason, in scripts/parity-exceptions.json.
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const args = process.argv.slice(2);
const flagValue = (name) => {
  const i = args.indexOf(name);
  return i === -1 ? null : args.splice(i, 2)[1];
};
const show = flagValue("--show");
const dump = flagValue("--dump");
const reactDir = resolve(flagValue("--react") ?? process.env.LOGOS_UI_REACT ?? "../logos-ui-react");
const allowMissing = args.includes("--allow-missing") && args.splice(args.indexOf("--allow-missing"), 1);
const only = args.filter((a) => !a.startsWith("--"));
if (!existsSync(`${reactDir}/docs/src/ssr.tsx`)) {
  console.error(`The React library was not found at ${reactDir}. Check it out there, run npm ci in it, or pass --react <path>.`);
  process.exit(2);
}

const here = process.cwd();
const req = createRequire(`${reactDir}/package.json`);
const load = (name) => import(pathToFileURL(req.resolve(name)).href);
const React = (await load("react")).default;
const { renderToStaticMarkup } = await load("react-dom/server");
const { createServer } = await load("vite");
const { JSDOM } = await load("jsdom");

process.chdir(reactDir);
const vite = await createServer({ configFile: "docs/vite.config.ts", appType: "custom", logLevel: "error", server: { middlewareMode: true, hmr: false, watch: null } });
const { pages } = await vite.ssrLoadModule("/src/ssr.tsx");
const ui = await vite.ssrLoadModule("@logosid/ui");
process.chdir(here);

const exceptions = existsSync("scripts/parity-exceptions.json") ? JSON.parse(readFileSync("scripts/parity-exceptions.json", "utf8")) : {};
const skip = exceptions.skip ?? {};
const ignore = exceptions.ignore ?? [];
const rewrite = exceptions.rewrite ?? [];
const unwrap = exceptions.unwrap ?? [];
const remove = exceptions.remove ?? [];

/** What the React docs render for one example, the way a server would send it. */
function renderReact(Demo) {
  const said = [];
  const { error, warn } = console;
  console.error = console.warn = (...a) => said.push(a.map(String).join(" ").split("\n")[0]);
  try {
    const tree = React.createElement(ui.ThemeProvider, null, React.createElement(ui.LocaleProvider, { locale: "en-GB" }, React.createElement(Demo)));
    return renderToStaticMarkup(tree);
  } finally {
    console.error = error;
    console.warn = warn;
  }
}

const ID_REFS = ["for", "aria-labelledby", "aria-describedby", "aria-controls", "aria-owns", "aria-activedescendant", "aria-details", "aria-errormessage", "list", "headers", "form", "data-menu-id"];
const BOOLEAN = new Set(["disabled", "checked", "selected", "hidden", "readonly", "required", "multiple", "open", "inert", "autofocus", "novalidate", "controls", "loop", "muted", "playsinline", "allowfullscreen", "default", "defer", "async"]);

/** Reduces HTML to a form in which only real differences remain. */
function canonical(html, { rust = false, key = "" } = {}) {
  const dom = new JSDOM(`<!doctype html><body>${html}</body>`);
  const { document, Node } = dom.window;
  // What only the server-rendered markup has: hidden form values, the page numbers for narrow screens, and the layers
  // and panels that React leaves out of the page until they are opened.
  if (rust) for (const el of document.body.querySelectorAll('[data-lg-form], [data-lg-only="narrow"], template, script, [data-lg-layer][hidden], [data-lg-kept][hidden]')) el.remove();
  // Elements that only these docs have, listed with their reason.
  if (rust) for (const rule of remove.filter((r) => key.startsWith(r.in))) for (const el of document.body.querySelectorAll(rule.selector)) el.remove();
  // Wrappers that only these docs need, listed with their reason: compared as if their content stood in their place.
  if (rust) for (const rule of unwrap.filter((r) => key.startsWith(r.in))) for (const el of document.body.querySelectorAll(rule.selector)) el.replaceWith(...el.childNodes);
  // React's renderer asks the browser to preload images it meets; that is not part of any component.
  if (!rust) for (const el of document.body.querySelectorAll('link[rel="preload"]')) el.remove();
  const ids = new Map();
  for (const el of document.body.querySelectorAll("[id]")) if (!ids.has(el.id)) ids.set(el.id, `id${ids.size + 1}`);
  const generated = /^(:r[0-9a-z]+:|_R_\w+_|\u00abr\w+\u00bb|lg-\d+)$/;
  // Generated ids are compared by order of appearance, also when they point at something not in the page yet.
  const prefixed = /^(:r[0-9a-z]+:|_R_[0-9A-Za-z]+_|\u00abr\w+\u00bb|lg-\d+)(-.+)$/;
  const named = (v) => ids.get(v) ?? (ids.set(v, `id${ids.size + 1}`), ids.get(v));
  const mapId = (v) => {
    if (ids.has(v) || generated.test(v)) return named(v);
    // An id built from a generated one ("<id>-panel-about") that points at something not in the page yet.
    const m = prefixed.exec(v);
    return m ? named(m[1]) + m[2] : v;
  };
  const rules = ignore.filter((r) => !r.in || key.startsWith(r.in));
  const lines = [];
  const walk = (node, depth) => {
    const pad = "  ".repeat(depth);
    if (node.nodeType === Node.TEXT_NODE) {
      let text = node.nodeValue;
      while (node.nextSibling && node.nextSibling.nodeType === Node.TEXT_NODE) {
        node = node.nextSibling;
        text += node.nodeValue;
      }
      if (text) lines.push(`${pad}"${text}"`);
      return node;
    }
    if (node.nodeType !== Node.ELEMENT_NODE) return node;
    const tag = node.tagName.toLowerCase();
    const attrs = [];
    for (const { name, value } of Array.from(node.attributes)) {
      if (rust && (name.startsWith("data-lg-") || name.startsWith("data-docs-"))) continue;
      if (rules.some((r) => (!r.selector || node.matches(r.selector)) && r.attributes?.includes(name))) continue;
      let v = value;
      if (name === "id") v = mapId(v);
      else if (ID_REFS.includes(name)) v = v.split(/\s+/).filter(Boolean).map(mapId).join(" ");
      else if (name === "class") v = v.split(/\s+/).filter(Boolean).sort().join(" ");
      else if (name === "style") v = v.split(";").map((d) => d.trim()).filter(Boolean).map((d) => d.replace(/\s*:\s*/, ":")).sort().join(";");
      else if ((name === "href" || name === "xlink:href") && v.startsWith("#")) v = `#${mapId(v.slice(1))}`;
      // The two sites address their pages differently: ?p=button there, ./button.html here.
      else if (name === "href" && !rust && /^\?p=[\w-]*$/.test(v)) v = v === "?p=" ? "./" : `./${v.slice(3)}.html`;
      else if (name === "name" && generated.test(v)) v = ids.get(v) ?? (ids.set(v, `id${ids.size + 1}`), ids.get(v));
      else if (BOOLEAN.has(name)) v = "";
      v = v.replace(/url\(#([^)]+)\)/g, (_, id) => `url(#${mapId(id)})`);
      if (name === "class" && !v) continue;
      attrs.push(v === "" && BOOLEAN.has(name) ? name : `${name}=${JSON.stringify(v)}`);
    }
    attrs.sort();
    lines.push(`${pad}<${[tag, ...attrs].join(" ")}>`);
    const children = tag === "template" ? node.content.childNodes : node.childNodes;
    for (let child = children[0]; child; child = child.nextSibling) child = walk(child, depth + 1);
    return node;
  };
  for (let child = document.body.firstChild; child; child = child.nextSibling) child = walk(child, 0);
  return lines;
}

/** The example previews of one built Rust docs page, by example id. */
function rustDemos(slug) {
  const file = `docs/dist/${slug === "home" ? "index" : slug}.html`;
  if (!existsSync(file)) return null;
  const { document } = new JSDOM(readFileSync(file, "utf8")).window;
  const out = new Map();
  for (const preview of document.querySelectorAll(".docs-example__preview")) {
    const id = preview.closest(".docs-section")?.querySelector("h2[id]")?.id;
    if (id) out.set(id, preview.innerHTML);
  }
  return out;
}

const names = Object.keys(pages).filter((n) => !only.length || only.includes(n));
const dumped = {};
let same = 0;
let skipped = 0;
const missing = [];
const failures = [];
for (const name of names.sort()) {
  const page = pages[name];
  const rust = dump ? null : rustDemos(name);
  for (const demo of page.demos ?? []) {
    const id = demo.id.toLowerCase();
    const key = `${name}/${id}`;
    const html = renderReact(demo.render);
    if (dump) {
      (dumped[name] ??= { title: page.title, demos: {} }).demos[id] = { title: demo.title, frame: demo.frame ?? "padded", html };
      continue;
    }
    if (skip[key]) {
      skipped++;
      continue;
    }
    if (!rust || !rust.has(id)) {
      missing.push(key);
      continue;
    }
    const react = rewrite.filter((r) => key.startsWith(r.in)).reduce((text, r) => text.split(r.from).join(r.to), html);
    const a = canonical(react, { key });
    const b = canonical(rust.get(id), { rust: true, key });
    if (show === key) console.log(`--- React\n${a.join("\n")}\n--- Rust\n${b.join("\n")}\n`);
    let i = 0;
    while (i < a.length && i < b.length && a[i] === b[i]) i++;
    if (i === a.length && i === b.length) same++;
    else failures.push(`${key}: line ${i + 1}\n    React: ${(a[i] ?? "(nothing more)").trim()}\n    Rust:  ${(b[i] ?? "(nothing more)").trim()}\n    after: ${(a[i - 1] ?? "(start)").trim()}`);
  }
}
await vite.close();

if (dump) {
  writeFileSync(dump, JSON.stringify(dumped, null, 1));
  console.log(`wrote ${dump}`);
  process.exit(0);
}
for (const f of failures) console.log(`DIFFERS ${f}`);
if (missing.length) console.log(`${allowMissing ? "not yet in the Rust docs" : "MISSING from the Rust docs"}: ${missing.join(", ")}`);
console.log(`${same} examples match the React markup, ${failures.length} differ, ${missing.length} missing, ${skipped} skipped with a stated reason.`);
process.exit(failures.length || (missing.length && !allowMissing) ? 1 : 0);
