// Shared by the browser checks: opens the built docs in headless Chrome without a web server.
import { chromium } from "playwright-core";
import { existsSync, readFileSync } from "node:fs";
import { extname, join, normalize } from "node:path";

export const ORIGIN = "http://docs.local";
const DIST = "docs/dist";
const TYPES = { ".html": "text/html", ".js": "text/javascript", ".css": "text/css", ".json": "application/json", ".png": "image/png", ".ico": "image/x-icon", ".svg": "image/svg+xml", ".woff2": "font/woff2" };

// `small` is the 320px width at which WCAG 1.4.10 asks content to reflow without scrolling in two directions.
export const VIEWPORTS = { small: { width: 320, height: 568 }, phone: { width: 375, height: 812 }, tablet: { width: 768, height: 1024 }, desktop: { width: 1366, height: 900 } };

/** Every page slug, read from the docs navigation. */
export function slugs() {
  return [...readFileSync("docs/src/nav.rs", "utf8").matchAll(/\bp\("([\w-]*)"/g)].map((m) => m[1]);
}

export async function launch() {
  if (!existsSync(`${DIST}/index.html`) && !existsSync(`${DIST}/button.html`)) throw new Error("Build the docs first: cargo run -p logosid-ui-docs");
  const executablePath = process.env.CHROME_PATH ?? ["/usr/bin/google-chrome", "/usr/bin/chromium", "/usr/bin/chromium-browser"].find(existsSync);
  return chromium.launch({ executablePath, args: ["--no-sandbox"] });
}

/** A page context that serves docs/dist at ORIGIN and answers map-tile requests with labelled placeholder tiles. */
export async function open(browser, { viewport = VIEWPORTS.desktop, theme = "light", touch = false, motion = false, font = "" } = {}) {
  const context = await browser.newContext({ viewport, deviceScaleFactor: 1, hasTouch: touch, isMobile: touch, colorScheme: theme, reducedMotion: motion ? "no-preference" : "reduce" });
  await context.addInitScript((t) => {
    try {
      localStorage.setItem("lg-theme", t);
    } catch {}
  }, theme);
  // Another typeface, to see what a machine without Inter sees: system fonts are wider.
  if (font)
    await context.addInitScript((family) => {
      const add = () => document.head.appendChild(Object.assign(document.createElement("style"), { textContent: `:root, .lg-root { --lg-font-sans: "${family}", sans-serif !important; }` }));
      if (document.head) add();
      else document.addEventListener("DOMContentLoaded", add);
    }, font);
  await context.route("**/*", async (route) => {
    const url = new URL(route.request().url());
    if (url.origin === ORIGIN) {
      const path = normalize(url.pathname === "/" ? "/index.html" : url.pathname);
      const file = join(DIST, path);
      if (!file.startsWith(DIST) || !existsSync(file)) return route.fulfill({ status: 404, body: "not found" });
      return route.fulfill({ status: 200, contentType: TYPES[extname(file)] ?? "application/octet-stream", body: readFileSync(file) });
    }
    const tile = url.hostname.includes("openstreetmap") && url.pathname.match(/\/(\d+)\/(\d+)\/(\d+)\.png$/);
    if (tile) {
      const [, z, x, y] = tile;
      const shade = (Number(x) + Number(y)) % 2 ? "#dfe7ea" : "#e9eff1";
      return route.fulfill({ status: 200, contentType: "image/svg+xml", body: `<svg xmlns="http://www.w3.org/2000/svg" width="256" height="256"><rect width="256" height="256" fill="${shade}"/><path d="M0 140 Q 90 90 256 150" fill="none" stroke="#c9d6da" stroke-width="10"/><text x="10" y="22" font-family="monospace" font-size="12" fill="#7b8a90">${z}/${x}/${y}</text></svg>` });
    }
    return route.abort();
  });
  const page = await context.newPage();
  const errors = [];
  page.on("pageerror", (e) => errors.push(`pageerror: ${e.message}`));
  page.on("console", (m) => m.type() === "error" && !/Failed to load resource|net::ERR/.test(m.text()) && errors.push(`console: ${m.text()}`));
  return { context, page, errors };
}

export async function visit(page, slug) {
  await page.goto(`${ORIGIN}/${slug ? `${slug}.html` : ""}`, { waitUntil: "load" });
  await page.waitForSelector(".docs-article, .home, .docs-full", { timeout: 15000 });
  // The script loads its parts on demand; give them and the fonts a moment to settle.
  await page.waitForFunction(() => window.LogosUI !== undefined, null, { timeout: 15000 });
  await page.waitForTimeout(350);
}
