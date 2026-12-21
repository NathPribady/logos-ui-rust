// Reading statistics for the Logos ID sites, sent to POST /e on the same site only. Nothing is sent for
// readers who ask not to be tracked. `window.lsTrack(event, props)` is what the reader and a site's own
// scripts call; the names a page may send are listed in `logosid_site::analytics`.
//
// The page can describe itself: <meta name="ls-page" content="document" data-doc="GA-00012" data-kind="majalah">.
// With data-view="page", the page view itself is sent from here (for pages kept at the edge).

const quiet = navigator.doNotTrack === "1" || navigator.globalPrivacyControl === true;
const about = document.querySelector('meta[name="ls-page"]');
const page = about ? { page_type: about.content || undefined, doc_id: about.dataset.doc || undefined, doc_kind: about.dataset.kind || undefined } : {};

export function track(event, props = {}) {
  if (quiet) return;
  const body = JSON.stringify({ event, props: { ...page, ...props } });
  try {
    if (navigator.sendBeacon && navigator.sendBeacon("/e", new Blob([body], { type: "application/json" }))) return;
  } catch (_) {}
  fetch("/e", { method: "POST", body, keepalive: true, credentials: "same-origin", headers: { "content-type": "application/json" } }).catch(() => {});
}
window.lsTrack = track;

const outside = () => {
  try {
    return document.referrer && new URL(document.referrer).host !== location.host ? new URL(document.referrer).host : undefined;
  } catch (_) {}
};

// The first page of a visit in this tab.
try {
  if (!sessionStorage.getItem("ls-visit")) {
    sessionStorage.setItem("ls-visit", "1");
    track("Session Start", { path: location.pathname, referrer: outside() });
  }
} catch (_) {}

if (about?.dataset.view === "page") {
  track("Page View", { path: location.pathname, referrer: outside(), utm_source: new URLSearchParams(location.search).get("utm_source") || undefined });
  if (about.dataset.doc) track("Document Opened", { path: location.pathname, title: document.title.split(" · ")[0].slice(0, 150) });
  const q = new URLSearchParams(location.search).get("q");
  if (q) track("Search", { query: q.slice(0, 120), results: about.dataset.results ? Number(about.dataset.results) : undefined });
}

const seen = new Set();
addEventListener(
  "scroll",
  () => {
    const max = document.documentElement.scrollHeight - innerHeight;
    const pct = max <= 0 ? 100 : Math.round((scrollY / max) * 100);
    for (const n of [25, 50, 75, 100]) if (pct >= n && !seen.has(n)) (seen.add(n), track("Scroll Depth", { percent: n }));
  },
  { passive: true },
);

let shownAt = document.visibilityState === "visible" ? performance.now() : 0;
document.addEventListener("visibilitychange", () => {
  if (document.visibilityState === "visible") {
    shownAt = performance.now();
    return;
  }
  const ms = shownAt ? performance.now() - shownAt : 0;
  shownAt = 0;
  if (ms > 1000) track("Engaged Time", { seconds: Math.round(ms / 1000) });
});

document.addEventListener(
  "click",
  (e) => {
    const a = e.target.closest?.("a, button, [data-track]");
    if (!a) return;
    const label = (a.getAttribute("data-track") || a.getAttribute("aria-label") || a.textContent || "").trim().replace(/\s+/g, " ").slice(0, 80);
    if (a instanceof HTMLAnchorElement && a.href) {
      const u = new URL(a.href, location.href);
      if (/^dukung\b/i.test(label)) track("Support Click", { label, url: u.host + u.pathname });
      else if (/\.(csv|ris|bib)$/i.test(u.pathname)) track("Download", { url: u.pathname, label });
      else if (u.host !== location.host && /^https?:/.test(u.protocol)) track("Outbound Click", { url: (u.origin + u.pathname).slice(0, 200), domain: u.host, label });
      else if (a.hasAttribute("data-track")) track("Click", { label, url: u.pathname });
      else if (new URLSearchParams(location.search).get("q") && a.closest("main .ls-list, main .ls-results")) track("Search Result Clicked", { url: u.pathname });
    } else if (a.hasAttribute("data-track")) track("Click", { label });
    else if (a.closest(".lg-citation") && /salin/i.test(label)) track("Citation Copied", { label });
  },
  { capture: true },
);
