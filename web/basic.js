// Behaviour of the simple components: dismissing, toggling, copying, tabs, accordions, navigation.
import { $, $$, D, L, W, attr, copyText, data, emit, fill, flag, has, html, icon, isApple, num, on, rove, setup, swapIcon } from "./core.js";

/* ---------- Alert and banner ---------- */

on("click", ".lg-alert__close", (e, btn) => {
  const alert = btn.closest(".lg-alert");
  if (alert && emit(alert, "dismiss", null, true)) alert.remove();
});

const stored = (key) => {
  try {
    return W.localStorage.getItem(key);
  } catch {
    return null;
  }
};
const store = (key, value) => {
  try {
    W.localStorage.setItem(key, value);
  } catch {
    /* storage unavailable */
  }
};

setup(".lg-banner[data-lg-storage-key]", (banner) => {
  if (stored(data(banner, "storage-key")) === "1") banner.remove();
});
on("click", ".lg-banner__close", (e, btn) => {
  const banner = btn.closest(".lg-banner");
  if (!banner || !emit(banner, "dismiss", null, true)) return;
  if (has(banner, "storage-key")) store(data(banner, "storage-key"), "1");
  banner.remove();
});

/* ---------- Avatar: initials when the picture fails ---------- */

function avatarFallback(img) {
  const avatar = img.closest(".lg-avatar");
  if (!avatar) return;
  const name = img.alt || "";
  const initials = name
    .trim()
    .split(/\s+/)
    .slice(0, 2)
    .map((s) => (s[0] || "").toUpperCase())
    .join("");
  avatar.setAttribute("role", "img");
  if (name) avatar.setAttribute("aria-label", name);
  const span = D.createElement("span");
  span.setAttribute("aria-hidden", "true");
  span.textContent = initials;
  img.replaceWith(span);
}
D.addEventListener("error", (e) => e.target instanceof HTMLImageElement && e.target.classList.contains("lg-avatar__img") && avatarFallback(e.target), true);
setup(".lg-avatar__img", (img) => img.complete && img.naturalWidth === 0 && img.getAttribute("src") && avatarFallback(img));

/* ---------- Button: loading state ---------- */

/** Turns a button's loading state on or off: spinner, aria-busy, and no clicks meanwhile. */
export function loading(btn, on = true) {
  flag(btn, "data-loading", on);
  flag(btn, "aria-busy", on);
  if (btn.tagName === "BUTTON") btn.disabled = on;
  else flag(btn, "aria-disabled", on);
  const spinner = $(":scope > .lg-btn__spinner", btn);
  if (on && !spinner) btn.appendChild(html('<span class="lg-btn__spinner" aria-hidden="true"><span class="lg-spinner" data-size="sm"></span></span>'));
  else if (!on && spinner) spinner.remove();
}

// The button that submitted a form shows its spinner while the request is on its way. It is switched off a moment
// later, not at once: a disabled button would not send its own name and value.
D.addEventListener("submit", (e) => {
  const btn = e.submitter;
  if (btn && has(btn, "loading-on-submit")) setTimeout(() => !e.defaultPrevented && loading(btn, true), 0);
});
// A page restored from the back/forward cache must not come back with a spinning button.
W.addEventListener("pageshow", (e) => e.persisted && $$("[data-lg-loading-on-submit][data-loading]").forEach((b) => loading(b, false)));

/** Sets the value of a Progress bar; `null` shows work of unknown length. */
export function progress(el, value) {
  const bar = $(".lg-progress__bar", el);
  const max = parseFloat(el.getAttribute("aria-valuemax")) || 100;
  if (value == null) {
    el.removeAttribute("aria-valuenow");
    el.removeAttribute("aria-valuetext");
    flag(el, "data-indeterminate", true);
    if (bar) bar.style.width = "";
    return;
  }
  const pct = Math.min(100, Math.max(0, (value / max) * 100));
  el.setAttribute("aria-valuenow", String(value));
  el.setAttribute("aria-valuetext", `${Math.round(pct)}%`);
  flag(el, "data-indeterminate", false);
  if (bar) bar.style.width = `${pct}%`;
}

/* ---------- Theme ---------- */

const root = D.documentElement;
const dark = W.matchMedia("(prefers-color-scheme: dark)");
const resolvedTheme = () => {
  const t = root.getAttribute("data-theme");
  return t === "dark" || t === "light" ? t : dark.matches ? "dark" : "light";
};
const syncThemeIcons = () => $$("[data-lg-theme-toggle]").forEach((b) => swapIcon(b, resolvedTheme() === "dark" ? "sun" : "moon"));

/** Sets the theme ("light", "dark" or "auto") and remembers it under `key` unless that is empty. */
export function setTheme(theme, key = "lg-theme") {
  root.setAttribute("data-theme", theme);
  if (key) store(key, theme);
  syncThemeIcons();
  emit(root, "theme", { theme, resolved: resolvedTheme() });
}

setup("[data-lg-theme-toggle]", syncThemeIcons);
on("click", "[data-lg-theme-toggle]", (e, btn) => setTheme(resolvedTheme() === "dark" ? "light" : "dark", data(btn, "theme-toggle")));
dark.addEventListener("change", syncThemeIcons);
// Another tab changed the choice.
W.addEventListener("storage", (e) => {
  const toggle = $("[data-lg-theme-toggle]");
  if (toggle && e.key === data(toggle, "theme-toggle") && e.newValue) {
    root.setAttribute("data-theme", e.newValue);
    syncThemeIcons();
  }
});

/* ---------- Small field helpers ---------- */

const autosize = (el) => {
  el.style.height = "auto";
  el.style.height = `${el.scrollHeight + 2}px`;
};
setup("textarea[data-lg-autoresize]", (el) => el.value && autosize(el));
on("input", "textarea[data-lg-autoresize]", (e, el) => autosize(el));

setup("input[data-lg-indeterminate]", (el) => (el.indeterminate = true));

/* ---------- Scrolling boxes become keyboard tab stops while they scroll (WCAG 2.1.1) ---------- */

const observe = (el, fn) => {
  fn();
  if (typeof ResizeObserver === "undefined") return;
  const ro = new ResizeObserver(fn);
  ro.observe(el);
  for (const child of el.children) ro.observe(child);
};

setup(".lg-prose", (prose) =>
  observe(prose, () => {
    for (const box of $$("table, pre", prose)) {
      const scrolls = box.scrollWidth > box.clientWidth + 1;
      if (scrolls && !box.hasAttribute("tabindex")) {
        box.tabIndex = 0;
        box.dataset.lgScroll = "";
      } else if (!scrolls && box.dataset.lgScroll !== undefined) {
        box.removeAttribute("tabindex");
        delete box.dataset.lgScroll;
      }
    }
  }),
);

setup(".lg-codeblock__pre", (pre) =>
  observe(pre, () => {
    const scrolls = pre.scrollWidth > pre.clientWidth + 1 || pre.scrollHeight > pre.clientHeight + 1;
    attr(pre, "tabindex", scrolls ? "0" : null);
    attr(pre, "role", scrolls ? "group" : null);
    attr(pre, "aria-label", scrolls ? data(pre, "label", "Code") : null);
  }),
);

/* ---------- Events for controls the page handles itself ---------- */

on("click", "button[data-lg-page]", (e, btn) => emit(btn.closest(".lg-pagination") || btn, "page", { page: Number(data(btn, "page")) }));

on("click", "button.lg-table__sort", (e, btn) => {
  const th = btn.closest("th");
  if (!th || btn.closest(".lg-datatable")) return;
  const now = th.getAttribute("aria-sort") || "none";
  emit(th, "sort", { index: th.cellIndex, sort: now, next: now === "ascending" ? "descending" : "ascending" });
});

on("click", "button.lg-bottomnav__item", (e, item) => emit(item, "select", null));

/** Moves a Stepper to the step with this index: earlier steps become complete, later ones upcoming. */
export function setStep(stepper, current) {
  $$(".lg-stepper__step", stepper).forEach((step, i) => {
    const state = i < current ? "complete" : i === current ? "current" : "upcoming";
    step.setAttribute("data-state", state);
    attr(step, "aria-current", state === "current" ? "step" : null);
    $(".lg-stepper__marker", step).innerHTML = state === "complete" ? icon("check", 14).replace('stroke-width="2"', 'stroke-width="3"') : String(i + 1);
    const label = $(".lg-stepper__label", step);
    $(".lg-sr-only", label)?.remove();
    if (state === "complete") label.appendChild(html(`<span class="lg-sr-only"> (${data(stepper, "completed", "Completed")})</span>`));
    // In a clickable stepper, completed steps are buttons.
    const btn = $(".lg-stepper__btn", step);
    const tag = state === "complete" && has(stepper, "clickable") ? "BUTTON" : btn.tagName === "A" ? "A" : "SPAN";
    if (btn.tagName !== tag) {
      const next = D.createElement(tag);
      next.className = btn.className;
      if (tag === "BUTTON") next.type = "button";
      next.append(...btn.childNodes);
      btn.replaceWith(next);
    }
  });
}
on("click", "button.lg-stepper__btn", (e, btn) => {
  const stepper = btn.closest(".lg-stepper");
  emit(stepper, "step", { index: $$(".lg-stepper__step", stepper).indexOf(btn.closest(".lg-stepper__step")) });
});

/* ---------- Copy ---------- */

const timers = new WeakMap();
function confirmCopy(btn, label) {
  const status = btn.nextElementSibling && btn.nextElementSibling.getAttribute("role") === "status" ? btn.nextElementSibling : null;
  const text = [...btn.childNodes].find((n) => n.nodeType === 3 && n.nodeValue.trim());
  if (!timers.has(btn)) timers.set(btn, { text: text && text.nodeValue });
  const state = timers.get(btn);
  flag(btn, "data-copied", true);
  swapIcon(btn, "check");
  if (text) text.nodeValue = label;
  if (status) status.textContent = label;
  clearTimeout(state.timer);
  state.timer = setTimeout(() => {
    flag(btn, "data-copied", false);
    swapIcon(btn, "copy");
    if (text) text.nodeValue = state.text;
    if (status) status.textContent = "";
    timers.delete(btn);
  }, 2000);
}

on("click", "[data-lg-copy]", async (e, btn) => {
  let text = data(btn, "copy");
  if (!text) {
    const from =
      (has(btn, "copy-target") && $(data(btn, "copy-target"))) ||
      $(".lg-snippet__code", btn.closest(".lg-snippet") || D.createElement("i")) ||
      $("pre", btn.closest(".lg-codeblock") || D.createElement("i")) ||
      $(".lg-tabs__panel:not([hidden]) .lg-cite__text, :scope > .lg-cite__text", btn.closest(".lg-cite") || D.createElement("i"));
    text = from ? ("value" in from && from.value !== undefined && from.tagName !== "LI" ? from.value : from.textContent).replace(/\n$/, "") : "";
  }
  if (!(await copyText(text))) return;
  confirmCopy(btn, L.copied);
  emit(btn, "copied", { text });
});

/* ---------- Disclosures ---------- */

setup(".lg-showmore", (box) => {
  const content = $(".lg-showmore__content", box);
  const btn = $(":scope > button", box);
  if (!content || !btn) return;
  // Short text needs no button.
  const measure = () => content.getAttribute("data-clamped") === "true" && (btn.hidden = !(content.scrollHeight > content.clientHeight + 1));
  measure();
  if (typeof ResizeObserver !== "undefined") new ResizeObserver(measure).observe(content);
  btn.addEventListener("click", () => {
    const open = btn.getAttribute("aria-expanded") !== "true";
    btn.setAttribute("aria-expanded", String(open));
    content.setAttribute("data-clamped", String(!open));
    btn.textContent = open ? data(btn, "less", L.showLess) : data(btn, "more", L.showMore);
  });
});

function setCollapsible(box, open) {
  const trigger = $(":scope > [aria-controls]", box);
  const content = $(":scope > .lg-collapsible__content", box);
  if (!trigger || !content) return;
  box.setAttribute("data-open", String(open));
  trigger.setAttribute("aria-expanded", String(open));
  content.hidden = !open;
  emit(box, "toggle", { open });
}
on("click", ".lg-collapsible > [aria-controls]", (e, trigger) => setCollapsible(trigger.parentElement, trigger.getAttribute("aria-expanded") !== "true"));

function setSection(trigger, open) {
  trigger.setAttribute("aria-expanded", String(open));
  const panel = D.getElementById(trigger.getAttribute("aria-controls"));
  if (panel) panel.hidden = !open;
}
on("click", ".lg-accordion__trigger", (e, trigger) => {
  const accordion = trigger.closest(".lg-accordion");
  const open = trigger.getAttribute("aria-expanded") !== "true";
  if (open && !has(accordion, "multiple")) for (const other of $$(".lg-accordion__trigger[aria-expanded=true]", accordion)) if (other.closest(".lg-accordion") === accordion) setSection(other, false);
  setSection(trigger, open);
  emit(accordion, "change", { value: $$(".lg-accordion__trigger[aria-expanded=true]", accordion).map((t) => t.id.replace(/-trigger$/, "").split("-").slice(2).join("-")) });
});
on("keydown", ".lg-accordion", (e, accordion) => e.target.classList.contains("lg-accordion__trigger") && rove(e, accordion, ".lg-accordion__trigger", { orientation: "vertical" }));

on("click", "button.lg-sidebar__label", (e, btn) => {
  const open = btn.getAttribute("aria-expanded") !== "true";
  btn.setAttribute("aria-expanded", String(open));
  const list = D.getElementById(btn.getAttribute("aria-controls"));
  if (list) list.hidden = !open;
});

/* ---------- Tabs ---------- */

export function selectTab(tab) {
  const tabs = tab.closest(".lg-tabs");
  if (!tabs || tab.getAttribute("aria-selected") === "true" || tab.disabled) return;
  const list = tab.closest('[role="tablist"]');
  for (const other of $$('[role="tab"]', list)) {
    const on = other === tab;
    other.setAttribute("aria-selected", String(on));
    other.tabIndex = on ? 0 : -1;
    const panel = D.getElementById(other.getAttribute("aria-controls"));
    if (panel) panel.hidden = !on;
  }
  emit(tabs, "change", { value: tab.getAttribute("data-value") });
}
on("click", ".lg-tabs__tab", (e, tab) => selectTab(tab));
on("keydown", ".lg-tabs__list", (e, list) => {
  if (rove(e, list, '[role="tab"]', { orientation: list.getAttribute("aria-orientation") || "horizontal" }) && D.activeElement.getAttribute("role") === "tab") selectTab(D.activeElement);
});
// Tabs beside their panel need room. On narrow screens they sit in a row above it, like the others.
const narrowTabs = W.matchMedia("(max-width: 639px)");
const orientTabs = (tabs) => {
  const o = narrowTabs.matches ? "horizontal" : "vertical";
  tabs.setAttribute("data-orientation", o);
  $(":scope > .lg-tabs__list", tabs)?.setAttribute("aria-orientation", o);
};
setup('.lg-tabs[data-lg-orientation="vertical"]', orientTabs);
narrowTabs.addEventListener("change", () => $$('.lg-tabs[data-lg-orientation="vertical"]').forEach(orientTabs));

/* ---------- Navbar ---------- */

function setNavbar(navbar, open) {
  const toggle = $(".lg-navbar__toggle", navbar);
  if (!toggle) return;
  flag(navbar, "data-open", open);
  toggle.setAttribute("aria-expanded", String(open));
  swapIcon(toggle, open ? "x" : "menu");
}
on("click", ".lg-navbar__toggle", (e, toggle) => setNavbar(toggle.closest(".lg-navbar"), toggle.getAttribute("aria-expanded") !== "true"));
on("click", ".lg-navbar__nav a", (e, link) => setNavbar(link.closest(".lg-navbar"), false));
D.addEventListener("keydown", (e) => {
  // Escape inside an open dropdown closes that dropdown first; the next one closes the menu.
  if (e.key !== "Escape" || (e.target instanceof Element && e.target.closest('.lg-navbar__dropdown[data-open="true"]'))) return;
  for (const navbar of $$('.lg-navbar[data-open="true"]')) {
    setNavbar(navbar, false);
    $(".lg-navbar__toggle", navbar)?.focus();
  }
});
for (const width of [768, 1024]) {
  W.matchMedia(`(min-width: ${width}px)`).addEventListener("change", (e) => e.matches && $$(`.lg-navbar[data-open="true"][data-collapse="${width === 768 ? "md" : "lg"}"]`).forEach((n) => setNavbar(n, false)));
}

const canHover = () => W.matchMedia("(hover: hover) and (min-width: 1024px)").matches;
const dropTimers = new WeakMap();
function setDropdown(item, open) {
  const btn = $(":scope > button", item);
  const panel = $(":scope > .lg-navbar__panel", item);
  if (!btn || !panel) return;
  flag(item, "data-open", open);
  btn.setAttribute("aria-expanded", String(open));
  panel.hidden = !open;
}
// A press right after the pointer opened the panel keeps it open: people move to the button and press it.
const hoverOpened = new WeakMap();
on("click", ".lg-navbar__dropdown > button", (e, btn) => {
  const item = btn.parentElement;
  const open = btn.getAttribute("aria-expanded") === "true";
  if (open && e.detail > 0 && performance.now() - (hoverOpened.get(item) ?? -1e9) < 600) return;
  setDropdown(item, !open);
});
D.addEventListener("mouseover", (e) => {
  const item = e.target instanceof Element && e.target.closest(".lg-navbar__dropdown");
  if (!item || (e.relatedTarget instanceof Node && item.contains(e.relatedTarget))) return;
  clearTimeout(dropTimers.get(item));
  if (!canHover() || item.getAttribute("data-open") === "true") return;
  hoverOpened.set(item, performance.now());
  setDropdown(item, true);
});
D.addEventListener("mouseout", (e) => {
  const item = e.target instanceof Element && e.target.closest(".lg-navbar__dropdown");
  if (!item || (e.relatedTarget instanceof Node && item.contains(e.relatedTarget))) return;
  if (canHover()) dropTimers.set(item, setTimeout(() => setDropdown(item, false), 150));
});
D.addEventListener("focusout", (e) => {
  const item = e.target instanceof Element && e.target.closest(".lg-navbar__dropdown");
  if (item && !(e.relatedTarget instanceof Node && item.contains(e.relatedTarget))) setDropdown(item, false);
});
on("keydown", '.lg-navbar__dropdown[data-open="true"]', (e, item) => {
  if (e.key !== "Escape") return;
  e.stopPropagation();
  setDropdown(item, false);
  $(":scope > button", item)?.focus();
});
D.addEventListener("pointerdown", (e) => {
  for (const item of $$('.lg-navbar__dropdown[data-open="true"]')) if (!item.contains(e.target)) setDropdown(item, false);
});

/* ---------- Table of contents and back to top ---------- */

setup(".lg-toc", (toc) => {
  const links = $$("a[href^='#']", toc);
  const offset = num(toc, "offset", 96);
  let frame = 0;
  const measure = () => {
    let current = links[0];
    for (const link of links) {
      const target = D.getElementById(decodeURIComponent(link.getAttribute("href").slice(1)));
      if (target && target.getBoundingClientRect().top <= offset + 1) current = link;
    }
    for (const link of links) attr(link, "aria-current", link === current ? "location" : null);
  };
  const onScroll = () => {
    cancelAnimationFrame(frame);
    frame = requestAnimationFrame(measure);
  };
  measure();
  W.addEventListener("scroll", onScroll, { passive: true });
  W.addEventListener("resize", onScroll);
});

setup(".lg-backtotop", (btn) => {
  const threshold = num(btn, "threshold", 600);
  const onScroll = () => (btn.hidden = !(W.scrollY > threshold));
  onScroll();
  W.addEventListener("scroll", onScroll, { passive: true });
  btn.addEventListener("click", () => {
    const calm = W.matchMedia("(prefers-reduced-motion: reduce)").matches;
    W.scrollTo({ top: 0, behavior: calm ? "auto" : "smooth" });
    const target = has(btn, "focus") ? D.getElementById(data(btn, "focus")) : null;
    if (target) {
      if (!target.hasAttribute("tabindex")) target.setAttribute("tabindex", "-1");
      target.focus({ preventScroll: true });
    }
  });
});

/* ---------- Toggles, segmented controls and chips ---------- */

const syncForm = (el, on) => {
  const input = $(":scope > input[data-lg-form]", el);
  if (input) input.disabled = !on;
};

on("click", ".lg-toggle", (e, btn) => {
  const pressed = btn.getAttribute("aria-pressed") !== "true";
  btn.setAttribute("aria-pressed", String(pressed));
  syncForm(btn, pressed);
  emit(btn, "change", { pressed });
});

function chooseSegment(group, item) {
  if (item.disabled || item.getAttribute("aria-checked") === "true") return;
  for (const other of $$(".lg-seg__item", group)) {
    const on = other === item;
    other.setAttribute("aria-checked", String(on));
    other.tabIndex = on ? 0 : -1;
  }
  const value = item.getAttribute("data-value");
  const input = $(":scope > input[data-lg-form]", group);
  if (input) input.value = value;
  emit(group, "change", { value });
}
on("click", ".lg-seg__item", (e, item) => {
  const group = item.closest(".lg-seg");
  if (group.getAttribute("role") === "radiogroup") return chooseSegment(group, item);
  const pressed = item.getAttribute("aria-pressed") !== "true";
  item.setAttribute("aria-pressed", String(pressed));
  syncForm(item, pressed);
  emit(group, "change", { value: $$('.lg-seg__item[aria-pressed="true"]', group).map((i) => data(i, "value")) });
});
on("keydown", '.lg-seg[role="radiogroup"]', (e, group) => {
  if (rove(e, group, ".lg-seg__item", { orientation: "both" }) && D.activeElement.classList.contains("lg-seg__item")) chooseSegment(group, D.activeElement);
});

on("click", "button.lg-chip[aria-pressed]", (e, chip) => {
  const selected = chip.getAttribute("aria-pressed") !== "true";
  chip.setAttribute("aria-pressed", String(selected));
  syncForm(chip, selected);
  emit(chip, "change", { selected });
});
on("click", "button.lg-chip__remove", (e, btn) => {
  const chip = btn.closest(".lg-chip");
  // Chips inside a multi-select are handled there.
  if (!chip || chip.closest(".lg-multiselect")) return;
  if (emit(chip, "remove", null, true)) chip.remove();
});

/* ---------- A list cut short: the button shows the rest ---------- */

on("click", "[data-lg-reveal]", (e, btn) => {
  const open = btn.getAttribute("aria-expanded") !== "true";
  if (!has(btn, "more")) btn.setAttribute("data-lg-more", btn.textContent);
  for (const item of $$(":scope > [data-lg-kept]", btn.previousElementSibling)) item.hidden = !open;
  btn.setAttribute("aria-expanded", String(open));
  btn.textContent = data(btn, open ? "less" : "more");
});

/* ---------- Toolbar: one tab stop, arrow keys inside ---------- */

const TOOLS = "button:not(:disabled), a[href], [role='button'], [role='checkbox'], [role='radio']";
function syncToolbar(bar, current) {
  const items = $$(TOOLS, bar);
  const stop = current && items.includes(current) ? current : items.find((i) => i.tabIndex === 0 && i.hasAttribute("tabindex")) || items[0];
  items.forEach((i) => (i.tabIndex = i === stop ? 0 : -1));
}
setup(".lg-toolbar", (bar) => syncToolbar(bar));
D.addEventListener("focusin", (e) => {
  const bar = e.target instanceof Element && e.target.closest(".lg-toolbar");
  if (bar) syncToolbar(bar, e.target);
});
on("keydown", ".lg-toolbar", (e, bar) => {
  if (e.target instanceof HTMLInputElement || e.target instanceof HTMLTextAreaElement || e.target instanceof HTMLSelectElement) return;
  rove(e, bar, TOOLS, { orientation: bar.getAttribute("aria-orientation") || "horizontal" });
});

/* ---------- Printed shortcuts follow the platform ---------- */

setup("[data-lg-mod]", (el) => (el.textContent = (isApple() ? "⌘" : "Ctrl") + el.textContent.replace(/^(Ctrl|⌘)/, "")));

export { fill, icon };
