// Looks at a live site and says where it differs from what every Logos ID site shares. No page loads this file; it is
// for whoever has just changed a site. On any page of it, in the browser's console:
//
//   const at = document.querySelector('link[href*="/site/"]').getAttribute("href").split("/").slice(0, 3).join("/");
//   await (await import(at + "/logos-periksa.js")).default()
//
// `wrong` lists what breaks a rule. `same` holds measures that must read alike on all sites: put them side by side.
// `scale` lists typefaces, italics, text sizes, corners, white space and pictures that leave the shared scale: a site's own stylesheet to tidy, page by page.
// `own` is what a site may have for itself. A site that still runs an older kit answers 404 to the import, which says enough.

const SIZES = [12, 14, 16, 18, 20, 26];
const CORNERS = ["0px", "3px", "4px", "6px", "8px", "9999px", "50%"];
const EMPTY = 128;
const WIDTHS = [1280, 1024, 768, 390, 360, 320];
const HEADERS = ["content-security-policy", "strict-transport-security", "x-content-type-options", "referrer-policy", "permissions-policy", "cross-origin-opener-policy"];
const wait = (ms) => new Promise((done) => setTimeout(done, ms));
const bytes = (text) => new TextEncoder().encode(text);
const sum = async (b) => [...new Uint8Array(await crypto.subtle.digest("SHA-256", b))].map((x) => x.toString(16).padStart(2, "0")).join("").slice(0, 8);
const hex = (_, r, g, b) => "#" + [r, g, b].map((n) => (+n).toString(16).padStart(2, "0")).join("");

export default async function check(limit = 12) {
  const wrong = [], same = {}, own = {}, scale = [];
  const bad = (what) => wrong.includes(what) || wrong.push(what);
  const get = async (url) => {
    const answer = await fetch(url, { cache: "no-store" });
    const body = await answer.arrayBuffer();
    return { status: answer.status, header: (name) => answer.headers.get(name) || "", body, text: () => new TextDecoder().decode(body) };
  };

  // What the server sends: the page, its headers, its icons, robots.txt, and the answer to an address that does not exist.
  const home = await get("/");
  const html = home.text();
  const dir = (html.match(/\/site\/[0-9a-f]+/) || [""])[0];
  const page = new DOMParser().parseFromString(html, "text/html");
  same.kit = dir.slice(6) + " " + (html.match(/\/assets\/([^/"]+)/) || [])[1];
  own.kept = home.header("cache-control");
  if (!/max-age=0|no-cache|no-store/.test(own.kept)) bad(`browsers show a kept page without asking for a new one: ${own.kept}`);
  for (const name of HEADERS) if (!home.header(name)) bad(`header missing: ${name}`);
  const icons = [...page.querySelectorAll('link[rel*="icon"]')].map((l) => l.getAttribute("href"));
  same.icons = icons.map((h) => h.replace(dir, "~")).join(" ");
  const files = [];
  for (const href of icons) {
    const icon = await get(href);
    if (icon.status !== 200) bad(`${href} answers ${icon.status}`);
    files.push(await sum(icon.body));
  }
  const plain = await get("/favicon.ico");
  same.files = files.join(" ") + " " + (await sum(plain.body)) + " " + plain.header("cache-control");
  const meta = (key, name) => (page.querySelector(`meta[${key}="${name}"]`) ? "yes" : "no");
  same.head = [page.documentElement.lang, page.querySelector('meta[name="theme-color"]')?.content, meta("property", "og:image"), meta("property", "og:site_name"), meta("name", "twitter:card"), page.querySelector('link[rel="canonical"]') ? "yes" : "no", page.querySelector('script[type="application/ld+json"]') ? "yes" : "no"].join(" ");
  const robots = await get("/robots.txt");
  if (robots.status !== 200 || !/^Sitemap:/m.test(robots.text())) bad("robots.txt names no sitemap");
  same.robots = await sum(bytes(robots.text().replace(/https:\/\/[a-z0-9.]+/g, "").replace(/^Disallow: .*\n?/gm, "").trim()));
  const nothing = await get("/tidak-ada-di-sini");
  if (nothing.status !== 404) bad(`an address that does not exist answers ${nothing.status}`);
  if (!/name="robots" content="noindex/.test(nothing.text())) bad("the page of an address that does not exist is not noindex");

  // The pages of the menu and the footer, one page deeper, and the page of an address that does not exist.
  const mine = (u) => u.origin === location.origin && !u.search && !u.hash && !/^\/(masuk|keluar|akun|dukung|rak|file|hal|izin|admin|unduh)\b/.test(u.pathname);
  const paths = ["/"];
  for (const a of page.querySelectorAll("header a[href], footer a[href]")) {
    const u = new URL(a.getAttribute("href"), location.origin);
    if (mine(u) && !paths.includes(u.pathname)) paths.push(u.pathname);
  }
  let deeper = "";
  const frame = document.createElement("iframe");
  frame.style.cssText = "position:fixed;left:0;top:0;border:0;background:#fff;z-index:99999";
  document.body.append(frame);

  const visit = async (path) => {
    frame.style.width = "1280px";
    frame.style.height = "900px";
    await new Promise((done) => { frame.onload = done; frame.src = path; });
    const doc = frame.contentDocument, win = frame.contentWindow;
    if (!doc?.body) return bad(`${path} cannot be opened`);
    await Promise.race([doc.fonts.ready, wait(3000)]);
    const one = (s, from = doc) => from.querySelector(s), all = (s, from = doc) => [...from.querySelectorAll(s)];
    const style = (e, ...names) => {
      if (!e) return "none";
      const c = win.getComputedStyle(e);
      return names.map((n) => (/^-?[\d.]+px$/.test(c[n]) ? Math.round(parseFloat(c[n]) * 10) / 10 : c[n])).join(" ").replace(/rgb\((\d+), (\d+), (\d+)\)/g, hex).replace(/"?(Newsreader|Inter)"?,.*serif\b/g, "$1");
    };
    const middle = (e) => { const b = e.getBoundingClientRect(); return b.top + b.height / 2; };

    if (!one('link[href*="/logos-site.css"]')) bad(`${path} is not made with the shared design`);
    const slanted = all("h1, h2, h3").find((e) => [e, ...all("em, i, span", e)].some((x) => win.getComputedStyle(x).fontStyle === "italic"));
    if (slanted) bad(`${path} has a heading in italics: ${slanted.textContent.trim().slice(0, 40)}`);
    const titles = all("h1");
    if (titles.length !== 1) bad(`${path} has ${titles.length} main headings`);
    if (all('main a[href$=".pdf"]').some((a) => a.origin === location.origin)) bad(`${path} links to a PDF`);

    if (path === "/") {
      const menu = all(".ls-network a").map((a) => a.textContent.trim());
      const foot = all('footer a[href^="https://"]').map((a) => a.textContent.trim()).filter((t) => menu.includes(t));
      if (menu.join() !== foot.join()) bad("the footer does not list the same sites as the menu");
      same.sites = menu.length;
      same.body = style(doc.body, "fontFamily", "fontSize", "lineHeight", "color", "backgroundColor");
      same.name = style(one(".ls-mast b"), "fontFamily", "fontSize", "fontWeight", "color");
      same.menu = style(one(".lg-navbar__link"), "fontSize", "fontWeight", "color");
      own.end = all(".lg-navbar__end .ls-desk").map((e) => e.textContent.trim()).join(", ");
      same.support = style(all(".lg-navbar__end .ls-desk").pop(), "height", "fontSize", "backgroundColor", "borderRadius");
      same.footer = (one("footer .ls-foot-name img")?.getAttribute("src") || "none").replace(dir, "~") + " " + style(one("footer"), "backgroundColor", "fontSize");
      own.mail = one('footer a[href^="mailto:"]')?.textContent;
      const parts = all("main h2").filter((e) => !e.closest(".ls-hero, li, a, aside, .lg-card, .ls-band") && e.getClientRects().length);
      same.parts = parts.length ? style(parts[0], "fontFamily", "fontWeight", "fontSize") : "none";
      const hero = one(".ls-hero");
      if (!hero) bad("the home page has no shared top");
      else {
        same.top = style(hero, "borderBottomColor") + " " + (await sum(bytes(win.getComputedStyle(hero).backgroundImage)));
        same.lead = style(one(".ls-lead", hero), "fontFamily", "fontSize", "lineHeight", "color");
        const field = one("form input", hero), small = one(".ls-eyebrow", hero), links = one(".ls-hero__links a", hero);
        if (small) same.eyebrow = style(small, "fontSize", "fontWeight", "color", "textTransform");
        if (field) same.search = style(field.closest(".lg-search, .lg-control") || field, "height", "borderRadius", "borderTopColor") + " " + style(one("form button:not([type=button])", hero), "height", "borderRadius", "backgroundColor");
        if (links) same.links = style(links, "fontSize", "color", "textDecorationColor");
      }
    } else {
      const head = one(".ls-pagehead h1, .lg-page-header h1, .lg-pagehead h1");
      (own.heads ||= []).push(`${path} ${style(titles[0], "fontFamily", "fontSize")}${head ? "" : " without the shared page head"}`);
      if (!deeper) deeper = all("main a[href]").map((a) => new URL(a.getAttribute("href"), location.origin)).find((u) => mine(u) && !paths.includes(u.pathname) && u.pathname.split("/").length > 2)?.pathname || "";
    }

    // Text sizes, corners and pictures, measured against the shared scale. Headings follow the window and are left out.
    const sizes = new Set(), corners = new Set(), heavy = [], fonts = new Set(), filled = [];
    for (const e of all("main *")) {
      if (!e.getClientRects().length || e.closest("svg")) continue;
      const now = win.getComputedStyle(e), says = [...e.childNodes].some((n) => n.nodeType === 3 && n.nodeValue.trim());
      if (says) {
        const face = now.fontFamily.split(",")[0].replace(/"/g, "");
        if (!["Inter", "Newsreader"].includes(face)) fonts.add(face);
        if (now.fontStyle !== "normal") fonts.add("italic");
      }
      if (says || /^(IMG|INPUT|BUTTON|VIDEO|CANVAS|TABLE)$/.test(e.tagName)) {
        const box = e.getBoundingClientRect();
        if (box.height > 1) filled.push([box.top, box.bottom]);
      }
      if (e.closest("h1, h2, h3, .ls-lead, sup, sub")) continue;
      const size = +parseFloat(now.fontSize).toFixed(1);
      if (says && !SIZES.includes(size)) sizes.add(size);
      if (!CORNERS.includes(now.borderTopLeftRadius)) corners.add(now.borderTopLeftRadius);
      if (e.tagName === "IMG" && e.naturalWidth > 3 * e.clientWidth && e.naturalWidth - e.clientWidth > 200) heavy.push(`${e.naturalWidth} for ${e.clientWidth}`);
    }
    // The largest stretch of the page with nothing in it, from edge to edge.
    let empty = 0, below = Infinity;
    for (const [top, bottom] of filled.sort((a, b) => a[0] - b[0])) {
      if (top - below > empty) empty = top - below;
      below = below === Infinity ? bottom : Math.max(below, bottom);
    }
    const said = [fonts.size && "typefaces " + [...fonts].join(" "), empty > EMPTY && `${Math.round(empty)} px of nothing`, sizes.size && "sizes " + [...sizes].sort((a, b) => a - b).join(" "), corners.size && "corners " + [...corners].join(" "), heavy.length && `${heavy.length} pictures too large (${heavy[0]})`].filter(Boolean);
    if (said.length) scale.push(`${path} ${said.join(", ")}`);

    // The same page at every width.
    const bars = [], names = [];
    for (const width of WIDTHS) {
      frame.style.width = width + "px";
      await wait(path === "/" ? 250 : 120);
      if (doc.documentElement.scrollWidth > width) bad(`${path} scrolls sideways at ${width}`);
      if (path !== "/") continue;
      const logo = one(".ls-mast img").getBoundingClientRect(), title = one(".ls-hero h1");
      bars.push(`${width}: ${Math.round(logo.width)}x${Math.round(logo.height)} in ${Math.round(one("header").getBoundingClientRect().height)}`);
      if (title) names.push(`${width}: ${Math.round(parseFloat(win.getComputedStyle(title).fontSize))}px in ${Math.round(title.getBoundingClientRect().height / parseFloat(win.getComputedStyle(title).lineHeight))}`);
      const field = one(".ls-hero form input"), button = one(".ls-hero form button:not([type=button])");
      if (field && button && Math.abs(middle(field) - middle(button)) > 8) bad(`the search button leaves its field at ${width}`);
      if (one(".ls-mast").getBoundingClientRect().right > width) bad(`the name leaves the header at ${width}`);
    }
    if (path === "/") {
      same.bar = bars.join(", ");
      own.title = names.join(", ");
    }
    const broken = [...doc.images].filter((i) => i.complete && !i.naturalWidth && i.loading !== "lazy").length;
    if (broken) bad(`${path} has ${broken} pictures that do not load`);
  };

  for (const path of paths.slice(0, limit)) await visit(path);
  if (deeper) await visit(deeper);
  await visit("/tidak-ada-di-sini");
  frame.remove();
  return { site: location.host, wrong, scale, same, own };
}
