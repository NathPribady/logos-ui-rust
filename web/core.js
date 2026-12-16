// Shared helpers of the Logos UI script: events, labels, icons, focus, layers and positioning.
export const D = document;
export const W = window;

export const $ = (sel, root = D) => root.querySelector(sel);
export const $$ = (sel, root = D) => Array.from(root.querySelectorAll(sel));
export const clamp = (n, min, max) => Math.min(max, Math.max(min, n));
export const attr = (el, name, value) => (value == null || value === false ? el.removeAttribute(name) : el.setAttribute(name, value === true ? "" : String(value)));
export const flag = (el, name, on) => attr(el, name, on ? "true" : null);
export const data = (el, name, fallback) => {
  const v = el.getAttribute(`data-lg-${name}`);
  return v == null ? fallback : v;
};
export const has = (el, name) => el.hasAttribute(`data-lg-${name}`);
export const num = (el, name, fallback) => {
  const v = parseFloat(el.getAttribute(`data-lg-${name}`));
  return Number.isNaN(v) ? fallback : v;
};

/** Runs `fn(event, element)` for events whose target is inside an element matching `sel`. */
export const on = (type, sel, fn, opts) =>
  D.addEventListener(
    type,
    (e) => {
      const el = e.target instanceof Element ? e.target.closest(sel) : null;
      if (el) fn(e, el);
    },
    opts,
  );

/** Sends a bubbling `lg:<name>` event. Returns false when a listener called preventDefault. */
export const emit = (el, name, detail, cancelable) => el.dispatchEvent(new CustomEvent(`lg:${name}`, { bubbles: true, cancelable: !!cancelable, detail }));

let uid = 0;
export const newId = () => `lgx-${++uid}`;
export const idOf = (el) => el.id || (el.id = newId());

/* ---------- Labels ---------- */

const EN = {
  tag: "en",
  close: "Close",
  dismiss: "Dismiss",
  notifications: "Notifications",
  loading: "Loading",
  clear: "Clear",
  noResults: "No results",
  remove: "Remove {label}",
  create: 'Add "{label}"',
  selectedCount: "{n} selected",
  showPassword: "Show password",
  hidePassword: "Hide password",
  removeFile: "Remove {name}",
  fileTooLarge: "{name} is larger than {limit}",
  fileTypeNotAllowed: "{name} is not an accepted file type",
  copy: "Copy",
  copied: "Copied",
  linkCopied: "Link copied",
  showMore: "Show more",
  showLess: "Show less",
  slideOf: "{n} of {total}",
  previousSlide: "Previous slide",
  nextSlide: "Next slide",
  goToSlide: "Go to slide {n}",
  previous: "Previous",
  imageOf: "Image {n} of {total}",
  play: "Play",
  pause: "Pause",
  mute: "Mute",
  unmute: "Unmute",
  mapWheelHint: "Hold {key} and scroll to zoom the map",
  mapTouchHint: "Use two fingers to move the map",
  viewAsTable: "View as table",
  viewAsChart: "View as chart",
  noData: "No data",
  rowsSelected: "{n} of {total} selected",
  rangeOf: "{from}–{to} of {total}",
  page: "Page {n}",
  pagination: "Pagination",
  previousPage: "Previous page",
  nextPage: "Next page",
  invalidDate: "Enter a valid date",
  chooseDate: "Choose date",
  chooseDateRange: "Choose date range",
  previousMonth: "Previous month",
  nextMonth: "Next month",
  month: "Month",
  year: "Year",
  today: "Today",
  rating: "{value} out of {max}",
  stars: "1 star|{n} stars",
  questionOf: "Question {n} of {total}",
  answerRequired: "Choose or write an answer to continue",
  next: "Next",
  finish: "Finish",
  send: "Send",
  stop: "Stop",
  valueMissing: "Fill in this field",
  typeMismatch: "Enter a value in the right format",
  patternMismatch: "Match the requested format",
  tooShort: "Use at least {min} characters",
  tooLong: "Use at most {max} characters",
  rangeUnderflow: "Enter {min} or more",
  rangeOverflow: "Enter {max} or less",
  stepMismatch: "Enter a valid value",
  badInput: "Enter a valid value",
  decimal: ".",
  group: ",",
  compact: ["K", "M", "B", "T"],
  dateLong: "{weekday}, {month} {day}, {year}",
  monthYear: "{month} {year}",
  dateMedium: "{month_short} {day}, {year}",
  dateSeparator: "/",
  months: ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"],
  monthsShort: ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"],
  weekdays: ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"],
  weekdaysShort: ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"],
  weekdaysNarrow: ["S", "M", "T", "W", "T", "F", "S"],
  dateOrder: ["m", "d", "y"],
  weekStart: 0,
};

/** The labels in the page's language: English, overridden by the JSON the server wrote into #lg-locale. */
export const L = { ...EN };
export function readLocale() {
  try {
    Object.assign(L, EN, JSON.parse($("#lg-locale")?.textContent || "{}"));
  } catch {
    /* keep English */
  }
}

/** Fills {placeholders}. "one|other" templates use the first form when n is 1. */
export function fill(template, values = {}) {
  const forms = template.split("|");
  const text = forms.length > 1 ? (String(values.n) === "1" ? forms[0] : forms[1]) : template;
  return text.replace(/\{(\w+)\}/g, (m, key) => (key in values ? values[key] : m));
}

/** 1284.5 → "1,284.5" with the page's separators. */
export function formatNumber(n, maxDecimals = 2) {
  if (!Number.isFinite(n)) return String(n);
  const [int, frac = ""] = Math.abs(n).toFixed(maxDecimals).split(".");
  const f = frac.replace(/0+$/, "");
  const grouped = int.replace(/\B(?=(\d{3})+(?!\d))/g, L.group);
  return (n < 0 && (int !== "0" || f) ? "-" : "") + grouped + (f ? L.decimal + f : "");
}

export const fold = (s) =>
  s
    .toLowerCase()
    .normalize("NFD")
    .replace(/[̀-ͯ]/g, "");

export const isApple = () => /Mac|iPhone|iPad|iPod/.test(navigator.platform || navigator.userAgent);

/* ---------- Icons ---------- */

const PATHS = {
  x: '<path d="M18 6 6 18M6 6l12 12"></path>',
  check: '<path d="M20 6 9 17l-5-5"></path>',
  menu: '<path d="M4 6h16M4 12h16M4 18h16"></path>',
  eye: '<path d="M2 12s3.5-7 10-7 10 7 10 7-3.5 7-10 7-10-7-10-7Z"></path><circle cx="12" cy="12" r="3"></circle>',
  eyeOff: '<path d="M9.9 4.2A10.9 10.9 0 0 1 12 4c6.5 0 10 8 10 8a17.6 17.6 0 0 1-2.2 3.2M6.6 6.6A17.3 17.3 0 0 0 2 12s3.5 8 10 8a10.7 10.7 0 0 0 5.4-1.6M2 2l20 20M9.9 9.9a3 3 0 0 0 4.2 4.2"></path>',
  sun: '<circle cx="12" cy="12" r="4"></circle><path d="M12 2v2M12 20v2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M2 12h2M20 12h2M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4"></path>',
  moon: '<path d="M12 3a6 6 0 0 0 9 9 9 9 0 1 1-9-9Z"></path>',
  copy: '<rect x="9" y="9" width="13" height="13" rx="2"></rect><path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1"></path>',
  link: '<path d="M10 13a5 5 0 0 0 7.5.5l3-3a5 5 0 0 0-7-7l-1.7 1.7M14 11a5 5 0 0 0-7.5-.5l-3 3a5 5 0 0 0 7 7l1.7-1.7"></path>',
  file: '<path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8l-6-6ZM14 2v6h6"></path>',
  arrowUp: '<path d="M12 19V5M5 12l7-7 7 7"></path>',
  arrowDown: '<path d="M12 5v14M19 12l-7 7-7-7"></path>',
  arrowUpDown: '<path d="m21 16-4 4-4-4M17 20V4M3 8l4-4 4 4M7 4v16"></path>',
  chevronLeft: '<path d="m15 18-6-6 6-6"></path>',
  chevronRight: '<path d="m9 18 6-6-6-6"></path>',
  play: '<path d="M7 4.5v15l12-7.5-12-7.5Z" fill="currentColor"></path>',
  pause: '<rect x="6" y="5" width="4" height="14" rx="1" fill="currentColor"></rect><rect x="14" y="5" width="4" height="14" rx="1" fill="currentColor"></rect>',
  volume: '<path d="M11 5 6 9H2v6h4l5 4V5ZM15.5 8.5a5 5 0 0 1 0 7M18.4 5.6a9 9 0 0 1 0 12.8"></path>',
  volumeOff: '<path d="M11 5 6 9H2v6h4l5 4V5ZM22 9l-6 6M16 9l6 6"></path>',
};

/** The markup of a built-in icon, the same as the server writes. */
export const icon = (name, size = 16, cls) =>
  `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="${size}" height="${size}" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false"${cls ? ` class="${cls}"` : ""}>${PATHS[name]}</svg>`;

/** Replaces the first icon inside an element. */
export function swapIcon(el, name, size) {
  const old = $("svg", el);
  if (!old) return;
  const t = D.createElement("template");
  t.innerHTML = icon(name, size ?? old.getAttribute("width"), old.getAttribute("class") || undefined);
  old.replaceWith(t.content);
}

export const html = (markup) => {
  const t = D.createElement("template");
  t.innerHTML = markup;
  return t.content.firstElementChild;
};

export const escapeHtml = (s) => String(s).replace(/[&<>"]/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" })[c]);

/* ---------- Focus ---------- */

const FOCUSABLE = 'a[href],button:not([disabled]),input:not([disabled]):not([type="hidden"]),select:not([disabled]),textarea:not([disabled]),[tabindex]:not([tabindex="-1"]),[contenteditable="true"]';

export const focusable = (root) => (root ? $$(FOCUSABLE, root).filter((el) => !el.hasAttribute("hidden") && el.getAttribute("aria-hidden") !== "true" && !el.closest("[hidden],[inert]")) : []);

/**
 * Keeps Tab inside a container, focuses into it and gives focus back when released.
 * Escape and a close button always remain a way out, so this is not a keyboard trap in the WCAG 2.1.2 sense.
 */
export function trapFocus(container, initial) {
  const previous = D.activeElement;
  const target = initial || focusable(container).find((el) => !el.hasAttribute("data-autofocus-skip")) || container;
  const raf = requestAnimationFrame(() => target.focus({ preventScroll: true }));
  const onKey = (e) => {
    if (e.key !== "Tab") return;
    const items = focusable(container);
    if (!items.length) {
      e.preventDefault();
      container.focus();
      return;
    }
    const first = items[0];
    const last = items[items.length - 1];
    const active = D.activeElement;
    if (!container.contains(active)) return;
    if (e.shiftKey && (active === first || active === container)) {
      e.preventDefault();
      last.focus();
    } else if (!e.shiftKey && active === last) {
      e.preventDefault();
      first.focus();
    }
  };
  D.addEventListener("keydown", onKey);
  return () => {
    cancelAnimationFrame(raf);
    D.removeEventListener("keydown", onKey);
    if (previous && previous.isConnected && previous.focus) previous.focus({ preventScroll: true });
  };
}

let locks = 0;
let restore = null;
/** Stops the page behind a modal layer from scrolling. Safe to nest; returns the function that undoes it. */
export function lockScroll() {
  if (locks++ === 0) {
    const { style } = D.body;
    restore = { overflow: style.overflow, paddingRight: style.paddingRight };
    const gap = W.innerWidth - D.documentElement.clientWidth;
    style.overflow = "hidden";
    if (gap > 0) style.paddingRight = `${gap}px`;
  }
  return () => {
    if (--locks === 0 && restore) {
      D.body.style.overflow = restore.overflow;
      D.body.style.paddingRight = restore.paddingRight;
      restore = null;
    }
  };
}

/** Hides everything outside `el` from assistive technology; returns the function that undoes it. */
export function hideOthers(el) {
  const changed = [];
  let node = el;
  while (node && node !== D.body) {
    const parent = node.parentElement;
    if (!parent) break;
    for (const sib of parent.children) {
      if (sib === node || sib.tagName === "SCRIPT" || sib.tagName === "STYLE" || sib.hasAttribute("data-lg-live")) continue;
      changed.push([sib, sib.getAttribute("aria-hidden")]);
      sib.setAttribute("aria-hidden", "true");
    }
    node = parent;
  }
  return () => {
    for (const [sib, prev] of changed) attr(sib, "aria-hidden", prev);
  };
}

/** Arrow-key navigation that moves real focus between items (toolbars, tabs, menus). Returns true when the key was used. */
export function rove(e, root, selector, { orientation = "horizontal", loop = true } = {}) {
  const items = $$(selector, root).filter((i) => !i.hasAttribute("disabled") && i.getAttribute("aria-disabled") !== "true" && !i.closest("[hidden]"));
  if (!items.length) return false;
  const idx = items.indexOf(D.activeElement);
  const vertical = orientation !== "horizontal";
  const horizontal = orientation !== "vertical";
  let to;
  if ((vertical && e.key === "ArrowDown") || (horizontal && e.key === "ArrowRight")) to = idx + 1;
  else if ((vertical && e.key === "ArrowUp") || (horizontal && e.key === "ArrowLeft")) to = idx - 1;
  else if (e.key === "Home") to = 0;
  else if (e.key === "End") to = items.length - 1;
  else return false;
  e.preventDefault();
  if (to < 0) to = loop ? items.length - 1 : 0;
  if (to >= items.length) to = loop ? 0 : items.length - 1;
  items[to].focus();
  return true;
}

const buffers = new WeakMap();
/** Collects quickly typed characters for type-ahead. Returns the search text, or "" when the key is not a character. */
export function typeahead(e, owner, timeout = 600) {
  if (e.key.length !== 1 || e.ctrlKey || e.metaKey || e.altKey) return "";
  const state = buffers.get(owner) || { text: "", timer: 0 };
  if (e.key === " " && !state.text) return "";
  state.text += e.key.toLowerCase();
  clearTimeout(state.timer);
  state.timer = setTimeout(() => (state.text = ""), timeout);
  buffers.set(owner, state);
  return state.text;
}

/** Copies text to the clipboard, with a fallback for contexts where the clipboard API is refused. */
export async function copyText(text) {
  try {
    await navigator.clipboard.writeText(text);
    return true;
  } catch {
    try {
      const ta = D.createElement("textarea");
      ta.value = text;
      ta.setAttribute("readonly", "");
      ta.style.cssText = "position:fixed;top:0;left:0;opacity:0";
      D.body.appendChild(ta);
      ta.select();
      const ok = D.execCommand("copy");
      ta.remove();
      return ok;
    } catch {
      return false;
    }
  }
}

/* ---------- Layers: things that float above the page ---------- */

const topLayer = typeof HTMLElement !== "undefined" && typeof HTMLElement.prototype.showPopover === "function";
const homes = new WeakMap();

/** Shows a hidden layer above everything else: in the browser's top layer, or moved to the end of <body> on older browsers. */
export function reveal(el) {
  el.hidden = false;
  if (topLayer) {
    el.setAttribute("popover", "manual");
    try {
      el.showPopover();
    } catch {
      /* already showing */
    }
    return;
  }
  if (homes.has(el)) return;
  const mark = D.createComment("");
  el.before(mark);
  // Fields keep belonging to the form they were written in.
  const form = el.closest("form");
  if (form) for (const c of $$("button,input,select,textarea", el)) if (c.form === form && !c.hasAttribute("form")) c.setAttribute("form", idOf(form));
  if (el.classList.contains("lg-portal")) {
    D.body.appendChild(el);
    homes.set(el, { mark });
  } else {
    const box = D.createElement("div");
    box.className = "lg-root lg-portal";
    box.appendChild(el);
    D.body.appendChild(box);
    homes.set(el, { mark, box });
  }
}

export function conceal(el) {
  if (topLayer) {
    try {
      el.hidePopover();
    } catch {
      /* not showing */
    }
    el.removeAttribute("popover");
  } else {
    const home = homes.get(el);
    if (home) {
      home.mark.replaceWith(el);
      home.box?.remove();
      homes.delete(el);
    }
  }
  el.hidden = true;
}

/**
 * Places `floating` beside `anchor`, flips to the other side when there is no room, keeps it inside the viewport
 * and exposes the free space as --lg-available-height so lists can cap their height.
 */
export function place(anchor, floating, { side = "bottom", align = "start", offset = 6, matchWidth = false } = {}) {
  const r = anchor.getBoundingClientRect();
  const vw = D.documentElement.clientWidth || W.innerWidth;
  const vh = W.innerHeight;
  const pad = 8;
  const s = floating.style;
  s.position = "fixed";
  if (matchWidth) s.minWidth = `${Math.round(r.width)}px`;
  const fw = floating.offsetWidth;
  const fh = floating.offsetHeight;
  const room = { bottom: vh - r.bottom - offset - pad, top: r.top - offset - pad, right: vw - r.right - offset - pad, left: r.left - offset - pad };
  const opposite = { bottom: "top", top: "bottom", left: "right", right: "left" };
  const need = side === "top" || side === "bottom" ? fh : fw;
  const at = room[side] >= need || room[side] >= room[opposite[side]] ? side : opposite[side];
  let top;
  let left;
  if (at === "bottom" || at === "top") {
    top = at === "bottom" ? r.bottom + offset : r.top - offset - fh;
    left = align === "start" ? r.left : align === "end" ? r.right - fw : r.left + r.width / 2 - fw / 2;
  } else {
    left = at === "right" ? r.right + offset : r.left - offset - fw;
    top = align === "start" ? r.top : align === "end" ? r.bottom - fh : r.top + r.height / 2 - fh / 2;
  }
  s.left = `${Math.round(Math.max(pad, Math.min(left, vw - fw - pad)))}px`;
  s.top = `${Math.round(Math.max(pad, Math.min(top, vh - fh - pad)))}px`;
  s.visibility = "visible";
  s.setProperty("--lg-available-height", `${Math.max(120, Math.round(at === "top" || at === "bottom" ? room[at] : vh - pad * 2))}px`);
}

/** The open layers, oldest first. Escape and a click outside close the newest one that allows it. */
const stack = [];

export const isOpen = (el) => stack.some((l) => l.el === el);
export const layerOf = (el) => stack.find((l) => l.el === el);

/**
 * Opens a layer.
 *   anchor       element (or {getBoundingClientRect}) to float beside; none for modal layers
 *   position     options for `place`
 *   escape       Escape closes it (default true)
 *   outside      a pointer press outside closes it (default true for anchored layers)
 *   inside       extra elements that count as inside
 *   onClose      called once when it closes, with the reason: "escape", "outside" or undefined
 */
export function openLayer(el, opts = {}) {
  if (isOpen(el)) return layerOf(el);
  const layer = { el, escape: true, outside: !!opts.anchor, inside: [], ...opts, undo: [] };
  // A layer opened from inside another one belongs to it: pressing in the child is not "outside" the parent.
  const origin = opts.anchor instanceof Element ? opts.anchor : null;
  layer.parent = origin ? stack.find((l) => l.el.contains(origin)) : null;
  reveal(el);
  if (opts.anchor) {
    const update = () => place(layer.anchor, el, layer.position);
    el.style.visibility = "hidden";
    update();
    W.addEventListener("resize", update);
    W.addEventListener("scroll", update, true);
    const ro = typeof ResizeObserver !== "undefined" ? new ResizeObserver(update) : null;
    ro?.observe(el);
    layer.update = update;
    layer.undo.push(() => {
      W.removeEventListener("resize", update);
      W.removeEventListener("scroll", update, true);
      ro?.disconnect();
    });
  }
  stack.push(layer);
  return layer;
}

export function closeLayer(el, reason) {
  const i = stack.findIndex((l) => l.el === el);
  if (i === -1) return;
  const [layer] = stack.splice(i, 1);
  // Layers opened from inside this one go with it.
  for (const child of stack.filter((l) => l.parent === layer)) closeLayer(child.el, reason);
  layer.undo.forEach((fn) => fn());
  conceal(el);
  for (const p of ["position", "top", "left", "visibility", "min-width", "--lg-available-height"]) el.style.removeProperty(p);
  layer.onClose?.(reason);
}

const within = (layer, target) => layer.el.contains(target) || layer.inside.some((n) => n && n.contains(target)) || stack.some((l) => l.parent === layer && within(l, target));

export function startLayers() {
  D.addEventListener(
    "keydown",
    (e) => {
      if (e.key !== "Escape" || e.defaultPrevented) return;
      const layer = [...stack].reverse().find((l) => l.escape);
      if (!layer) return;
      e.stopPropagation();
      e.preventDefault();
      closeLayer(layer.el, "escape");
    },
    true,
  );
  D.addEventListener(
    "pointerdown",
    (e) => {
      for (const layer of [...stack].reverse()) {
        if (!layer.outside || within(layer, e.target)) continue;
        closeLayer(layer.el, "outside");
      }
    },
    true,
  );
}

/* ---------- Setting things up ---------- */

const setups = [];
const done = new WeakMap();
/** Registers a function to run once for every element matching `sel`, now and whenever such an element is added to the page. */
export const setup = (sel, fn) => setups.push([sel, fn]);

export function scan(root = D) {
  for (const [sel, fn] of setups) {
    const found = root instanceof Element && root.matches(sel) ? [root, ...$$(sel, root)] : $$(sel, root);
    for (const el of found) {
      let seen = done.get(el);
      if (!seen) done.set(el, (seen = new Set()));
      if (seen.has(fn)) continue;
      seen.add(fn);
      fn(el);
    }
  }
}
