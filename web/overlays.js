// Floating layers: popovers, tooltips, dialogs, sheets, drawers and menus.
import { $, $$, D, L, W, attr, closeLayer, copyText, data, emit, focusable, has, hideOthers, idOf, isApple, isOpen, layerOf, lockScroll, num, on, openLayer, rove, setup, swapIcon, trapFocus, typeahead } from "./core.js";

const position = (el, defaults = {}) => ({ side: data(el, "side", defaults.side || "bottom"), align: data(el, "align", defaults.align || "start"), offset: defaults.offset ?? 6, matchWidth: has(el, "match-width") });

/* ---------- Popover ---------- */

export function openPopover(panel, trigger) {
  if (isOpen(panel)) return;
  trigger = trigger || $(`[data-lg-popover="${panel.id}"]`);
  let release;
  openLayer(panel, {
    anchor: trigger,
    inside: [trigger],
    position: position(panel),
    onClose() {
      trigger?.setAttribute("aria-expanded", "false");
      trigger?.removeAttribute("aria-controls");
      release?.();
      emit(panel, "close");
    },
  });
  trigger?.setAttribute("aria-expanded", "true");
  trigger?.setAttribute("aria-controls", panel.id);
  release = trapFocus(panel);
  emit(panel, "open");
}
on("click", "[data-lg-popover]", (e, trigger) => {
  const panel = D.getElementById(data(trigger, "popover"));
  if (!panel) return;
  if (isOpen(panel)) closeLayer(panel);
  else openPopover(panel, trigger);
});
setup('[data-lg-layer="popover"]:not([hidden])', (panel) => openPopover(panel));

/* ---------- Tooltip ---------- */

const tipTimers = new WeakMap();
function tooltip(trigger, show, wait) {
  const tip = D.getElementById(data(trigger, "tooltip"));
  if (!tip) return;
  clearTimeout(tipTimers.get(tip));
  const run = () => {
    if (show && !isOpen(tip)) {
      const before = trigger.getAttribute("aria-describedby");
      openLayer(tip, { anchor: trigger, outside: false, position: position(tip, { side: "top", align: "center" }), onClose: () => attr(trigger, "aria-describedby", before) });
      trigger.setAttribute("aria-describedby", tip.id);
    } else if (!show) closeLayer(tip);
  };
  if (wait) tipTimers.set(tip, setTimeout(run, wait));
  else run();
}
const tipOwner = (target) => {
  if (!(target instanceof Element)) return null;
  const trigger = target.closest("[data-lg-tooltip]");
  if (trigger) return trigger;
  const tip = target.closest('[data-lg-layer="tooltip"]');
  return tip ? $(`[data-lg-tooltip="${tip.id}"]`) : null;
};
const leaves = (e, owner) => !(e.relatedTarget instanceof Element && tipOwner(e.relatedTarget) === owner);
D.addEventListener("mouseover", (e) => {
  const owner = tipOwner(e.target);
  if (!owner) return;
  const tip = D.getElementById(data(owner, "tooltip"));
  // Resting on the tooltip itself keeps it open (WCAG 1.4.13).
  tooltip(owner, true, e.target.closest("[data-lg-tooltip]") ? num(tip || owner, "delay", 300) : 0);
});
D.addEventListener("mouseout", (e) => {
  const owner = tipOwner(e.target);
  if (owner && leaves(e, owner)) tooltip(owner, false, 80);
});
D.addEventListener("focusin", (e) => e.target instanceof Element && e.target.matches("[data-lg-tooltip]") && tooltip(e.target, true, 0));
D.addEventListener("focusout", (e) => e.target instanceof Element && e.target.matches("[data-lg-tooltip]") && tooltip(e.target, false, 0));

/* ---------- Hover card ---------- */

const cardTimers = new WeakMap();
function hoverCard(trigger, show) {
  const card = D.getElementById(data(trigger, "hovercard"));
  if (!card) return;
  clearTimeout(cardTimers.get(card));
  cardTimers.set(
    card,
    setTimeout(
      () => {
        if (show && !isOpen(card)) openLayer(card, { anchor: trigger, outside: false, position: position(card) });
        else if (!show) closeLayer(card);
      },
      show ? num(card, "open-delay", 400) : num(card, "close-delay", 150),
    ),
  );
}
const cardOwner = (target) => {
  if (!(target instanceof Element)) return null;
  const trigger = target.closest("[data-lg-hovercard]");
  if (trigger) return trigger;
  const card = target.closest('[data-lg-layer="hovercard"]');
  return card ? $(`[data-lg-hovercard="${card.id}"]`) : null;
};
D.addEventListener("mouseover", (e) => {
  const owner = cardOwner(e.target);
  if (owner) hoverCard(owner, true);
});
D.addEventListener("mouseout", (e) => {
  const owner = cardOwner(e.target);
  if (owner && !(e.relatedTarget instanceof Element && cardOwner(e.relatedTarget) === owner)) hoverCard(owner, false);
});
D.addEventListener("focusin", (e) => e.target instanceof Element && e.target.matches("[data-lg-hovercard]") && hoverCard(e.target, true));
D.addEventListener("focusout", (e) => e.target instanceof Element && e.target.matches("[data-lg-hovercard]") && hoverCard(e.target, false));

/* ---------- Info tip ---------- */

// The live region is created on first focus or hover, so it already exists when a click fills it.
const regions = new WeakMap();
function infoRegion(btn) {
  let region = regions.get(btn);
  if (!region) {
    region = D.createElement("div");
    region.setAttribute("role", "status");
    region.className = "lg-sr-only";
    const box = D.createElement("div");
    box.className = "lg-root lg-portal";
    box.appendChild(region);
    D.body.appendChild(box);
    regions.set(btn, region);
  }
  return region;
}
function infoTip(btn, open) {
  const region = infoRegion(btn);
  if (open === isOpen(region)) return;
  if (!open) return closeLayer(region);
  const source = D.getElementById(data(btn, "infotip"));
  region.replaceChildren(source ? source.content.cloneNode(true) : "");
  region.className = "lg-popover lg-infotip__panel";
  btn.setAttribute("aria-expanded", "true");
  openLayer(region, {
    anchor: btn,
    inside: [btn],
    position: { side: data(btn, "side", "top"), align: "center" },
    onClose() {
      btn.setAttribute("aria-expanded", "false");
      region.className = "lg-sr-only";
      region.replaceChildren();
      // The region stays in the page, ready for the next announcement.
      region.hidden = false;
    },
  });
}
D.addEventListener("focusin", (e) => e.target instanceof Element && e.target.matches("[data-lg-infotip]") && infoRegion(e.target));
D.addEventListener("pointerover", (e) => {
  const btn = e.target instanceof Element && e.target.closest("[data-lg-infotip]");
  if (btn) infoRegion(btn);
});
on("click", "[data-lg-infotip]", (e, btn) => infoTip(btn, btn.getAttribute("aria-expanded") !== "true"));
D.addEventListener("focusout", (e) => e.target instanceof Element && e.target.matches("[data-lg-infotip]") && infoTip(e.target, false));

/* ---------- Modal layers: dialog, alert dialog, sheet, drawer, command palette ---------- */

const modalOf = (el) => (el ? (el.matches('[data-lg-layer="modal"]') ? el : el.closest('[data-lg-layer="modal"]')) : null);
const dialogOf = (wrap) => $(':scope > [role="dialog"], :scope > [role="alertdialog"]', wrap);

/** Opens a dialog, sheet or drawer, given the element or its id. */
export function openModal(target) {
  const wrap = modalOf(typeof target === "string" ? D.getElementById(target) : target);
  if (!wrap || isOpen(wrap)) return;
  const dialog = dialogOf(wrap);
  const dismissable = !has(dialog, "static");
  const undo = [];
  openLayer(wrap, {
    escape: dismissable,
    outside: false,
    onClose() {
      undo.forEach((fn) => fn());
      emit(dialog, "close");
    },
  });
  // The page's own script may fill the dialog when it opens.
  emit(dialog, "open");
  undo.push(trapFocus(dialog, $("[data-lg-autofocus]", dialog) || $(".lg-command input", dialog)), lockScroll(), hideOthers(wrap));
}

/** Closes the dialog, sheet, drawer, popover or menu that contains the element (or is the element). */
export function closeNearest(el) {
  const layer = el.closest("[data-lg-layer]");
  if (layer) closeLayer(layer);
}

on("click", "[data-lg-open]", (e, trigger) => {
  if (trigger.tagName === "A") e.preventDefault();
  openModal(data(trigger, "open"));
});
on("click", "[data-lg-close], .lg-dialog__close", (e, btn) => closeNearest(btn));
on("click", ".lg-overlay", (e, overlay) => {
  const wrap = modalOf(overlay);
  if (wrap && !has(dialogOf(wrap), "static")) closeLayer(wrap, "outside");
});
on("click", "[data-lg-confirm]", (e, btn) => {
  const dialog = btn.closest('[role="alertdialog"], [role="dialog"]');
  // A listener that has work to finish first calls preventDefault and closes the dialog itself.
  if (dialog && !emit(dialog, "confirm", null, true)) return e.preventDefault();
  // Let a form submission start before the dialog goes away.
  if (dialog) setTimeout(() => closeNearest(dialog), 0);
});
setup('[data-lg-layer="modal"]:not([hidden])', (wrap) => openModal(wrap));

// Drawer: drag the grip down to close.
let drag = null;
on("pointerdown", ".lg-drawer__grip", (e, grip) => {
  const drawer = grip.closest(".lg-drawer");
  if (has(drawer, "static")) return;
  drag = { y: e.clientY, t: e.timeStamp, drawer };
  grip.setPointerCapture?.(e.pointerId);
});
on("pointermove", ".lg-drawer__grip", (e) => {
  if (!drag) return;
  drag.drawer.style.transform = `translateY(${Math.max(0, e.clientY - drag.y)}px)`;
  drag.drawer.style.transition = "none";
});
const endDrag = (e) => {
  if (!drag) return;
  const { y, t, drawer } = drag;
  const dy = e.clientY - y;
  const fast = dy / Math.max(1, e.timeStamp - t) > 0.6;
  drag = null;
  drawer.style.transition = "";
  drawer.style.transform = "";
  if (dy > 120 || (fast && dy > 30)) closeNearest(drawer);
};
on("pointerup", ".lg-drawer__grip", endDrag);
on("pointercancel", ".lg-drawer__grip", endDrag);

// Command palette shortcut: "mod+k" is ⌘K on Apple devices and Ctrl+K elsewhere.
D.addEventListener("keydown", (e) => {
  for (const dialog of $$("[data-lg-hotkey]")) {
    const parts = data(dialog, "hotkey").toLowerCase().split("+");
    const key = parts[parts.length - 1];
    const want = { mod: parts.includes("mod"), shift: parts.includes("shift"), alt: parts.includes("alt"), ctrl: parts.includes("ctrl") };
    const cmd = isApple() ? e.metaKey : e.ctrlKey;
    if (want.mod ? !cmd : want.ctrl ? !e.ctrlKey : e.metaKey || e.ctrlKey) continue;
    if (want.alt !== e.altKey) continue;
    if ((key.length > 1 || /[a-z0-9]/.test(key)) && want.shift !== e.shiftKey) continue;
    if (e.key.toLowerCase() !== key) continue;
    const t = e.target;
    const typing = t instanceof HTMLElement && (t.isContentEditable || /^(INPUT|TEXTAREA|SELECT)$/.test(t.tagName));
    if (typing && !want.mod && !want.ctrl && !want.alt) continue;
    e.preventDefault();
    const wrap = modalOf(dialog);
    if (isOpen(wrap)) closeLayer(wrap);
    else openModal(wrap);
  }
});

/* ---------- Sidebar: beside the page on wide screens, a sheet on narrow ones ---------- */

const wide = W.matchMedia("(min-width: 1024px)");
const sidebarParts = (layout) => ({ nav: $(".lg-sidebar__nav", layout), home: $(":scope > .lg-sidebar", layout), sheet: $(":scope > [data-lg-layer] > .lg-sidebar-sheet", layout) });
const syncTriggers = (layout, expanded) => $$("[data-lg-sidebar-trigger]", layout).forEach((t) => t.setAttribute("aria-expanded", String(expanded)));
function restoreSidebar(layout) {
  const { nav, home } = sidebarParts(layout);
  if (nav && home && nav.parentElement !== home) home.appendChild(nav);
}
on("click", "[data-lg-sidebar-trigger]", (e, trigger) => {
  const layout = trigger.closest(".lg-sidebar-layout") || $(".lg-sidebar-layout");
  if (!layout) return;
  if (wide.matches) {
    const collapsed = layout.getAttribute("data-collapsed") !== "true";
    attr(layout, "data-collapsed", collapsed ? "true" : null);
    return syncTriggers(layout, !collapsed);
  }
  const { nav, sheet } = sidebarParts(layout);
  if (!sheet || !nav) return;
  $(".lg-dialog__body", sheet).appendChild(nav);
  sheet.addEventListener("lg:close", () => (restoreSidebar(layout), syncTriggers(layout, false)), { once: true });
  openModal(sheet);
  syncTriggers(layout, true);
});
on("click", ".lg-sidebar-sheet a", (e, link) => closeNearest(link));
const syncSidebars = () =>
  $$(".lg-sidebar-layout").forEach((layout) => {
    const { sheet } = sidebarParts(layout);
    if (wide.matches && sheet && isOpen(modalOf(sheet))) closeLayer(modalOf(sheet));
    syncTriggers(layout, wide.matches ? layout.getAttribute("data-collapsed") !== "true" : false);
  });
wide.addEventListener("change", syncSidebars);
setup(".lg-sidebar-layout", syncSidebars);

/* ---------- Menus ---------- */

const ITEM = '[role^="menuitem"]:not([aria-disabled="true"])';

function openMenu(menu, { anchor, trigger, focus = "first", inside = [], onNavigate } = {}) {
  if (isOpen(menu)) return;
  const layer = openLayer(menu, {
    anchor,
    inside: [trigger, ...inside],
    position: position(menu, { offset: 4 }),
    onClose(reason) {
      trigger?.setAttribute?.("aria-expanded", "false");
      trigger?.removeAttribute?.("aria-controls");
      // Focus goes back to the button, except when the pointer went elsewhere.
      if (reason !== "outside" && !layer.keepFocus) trigger?.focus?.();
      emit(menu, "close");
    },
  });
  layer.onNavigate = onNavigate;
  trigger?.setAttribute?.("aria-expanded", "true");
  trigger?.setAttribute?.("aria-controls", idOf(menu));
  emit(menu, "open");
  requestAnimationFrame(() => {
    const items = $$(ITEM, menu).filter((i) => !i.closest("[hidden]"));
    (items.length ? items[focus === "last" ? items.length - 1 : 0] : menu).focus();
  });
}

on("click", "[data-lg-menu]", (e, trigger) => {
  const menu = D.getElementById(data(trigger, "menu"));
  if (!menu) return;
  if (isOpen(menu)) closeLayer(menu);
  else openMenu(menu, { anchor: trigger, trigger });
});
on("keydown", "[data-lg-menu]", (e, trigger) => {
  if (e.key !== "ArrowDown" && e.key !== "ArrowUp") return;
  const menu = D.getElementById(data(trigger, "menu"));
  if (!menu) return;
  e.preventDefault();
  if (isOpen(menu)) closeLayer(menu);
  openMenu(menu, { anchor: trigger, trigger, focus: e.key === "ArrowUp" ? "last" : "first" });
});

on("keydown", ".lg-menu", (e, menu) => {
  if (rove(e, menu, ITEM, { orientation: "vertical" })) return;
  const layer = layerOf(menu);
  if (e.key === "Tab") {
    e.preventDefault();
    closeLayer(menu);
  } else if (layer?.onNavigate && (e.key === "ArrowRight" || e.key === "ArrowLeft")) {
    e.preventDefault();
    layer.onNavigate(e.key === "ArrowRight" ? 1 : -1);
  } else {
    const text = typeahead(e, menu);
    if (text)
      $$(ITEM, menu)
        .find((i) => i.textContent.trim().toLowerCase().startsWith(text))
        ?.focus();
  }
});
D.addEventListener("pointermove", (e) => {
  const item = e.target instanceof Element && e.target.closest(".lg-menu [role^='menuitem']");
  if (item && item.getAttribute("aria-disabled") !== "true" && D.activeElement !== item) item.focus();
});

on("click", ".lg-menu [role^='menuitem']", (e, item) => {
  const menu = item.closest(".lg-menu");
  if (item.getAttribute("aria-disabled") === "true") return e.preventDefault();
  const role = item.getAttribute("role");
  if (role === "menuitemcheckbox") {
    const checked = item.getAttribute("aria-checked") !== "true";
    item.setAttribute("aria-checked", String(checked));
    $(".lg-menu__icon", item).innerHTML = checked ? '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false"><path d="M20 6 9 17l-5-5"></path></svg>' : "";
    const input = $(":scope > input[data-lg-form]", item);
    if (input) input.disabled = !checked;
    return emit(item, "change", { checked });
  }
  if (role === "menuitemradio") {
    const group = item.closest('[role="group"]');
    for (const other of $$('[role="menuitemradio"]', group)) {
      const on = other === item;
      other.setAttribute("aria-checked", String(on));
      $(".lg-menu__icon", other).innerHTML = on ? '<span class="lg-menu__dot"></span>' : "";
    }
    const input = $(":scope > input[data-lg-form]", group);
    if (input) input.value = data(item, "value", "");
    emit(group, "change", { value: data(item, "value") });
    return closeLayer(menu);
  }
  if (has(item, "share") && !shareAction(e, item, menu)) return;
  emit(item, "select", null);
  if (!has(item, "keep-open")) {
    const layer = layerOf(menu);
    // A link takes the visitor away; focus need not return to the button first.
    if (layer && item.tagName === "A") layer.keepFocus = true;
    closeLayer(menu);
  }
});

/* ---------- Context menu ---------- */

const pointAnchor = (x, y) => ({ getBoundingClientRect: () => ({ top: y, bottom: y, left: x, right: x, width: 0, height: 0 }) });
function openContext(target, x, y) {
  const menu = D.getElementById(data(target, "contextmenu"));
  if (!menu) return;
  if (isOpen(menu)) closeLayer(menu);
  openMenu(menu, { anchor: pointAnchor(x, y), trigger: target });
}
on("contextmenu", "[data-lg-contextmenu]", (e, target) => {
  e.preventDefault();
  clearTimeout(press);
  if (e.clientX === 0 && e.clientY === 0) {
    // Opened from the keyboard: anchor to the element instead of the pointer.
    const r = target.getBoundingClientRect();
    openContext(target, r.left + Math.min(r.width / 2, 24), r.top + Math.min(r.height / 2, 24));
  } else openContext(target, e.clientX, e.clientY);
});
// iOS Safari has no contextmenu event, so a long press stands in for it.
let press = 0;
on("touchstart", "[data-lg-contextmenu]", (e, target) => {
  const t = e.touches[0];
  if (!t || e.touches.length > 1) return;
  const { clientX, clientY } = t;
  clearTimeout(press);
  press = setTimeout(() => openContext(target, clientX, clientY), 550);
}, { passive: true });
D.addEventListener("touchmove", () => clearTimeout(press), { passive: true });
D.addEventListener("touchend", () => clearTimeout(press), { passive: true });

/* ---------- Menubar ---------- */

const barButtons = (bar) => $$("[data-menu-id]:not(:disabled)", bar);
function openBarMenu(btn, focus = "first") {
  const bar = btn.closest(".lg-menubar");
  for (const other of barButtons(bar)) {
    const m = D.getElementById(`${other.getAttribute("data-menu-id")}-menu`);
    if (other !== btn && m && isOpen(m)) {
      layerOf(m).keepFocus = true;
      closeLayer(m);
    }
  }
  const menu = D.getElementById(`${btn.getAttribute("data-menu-id")}-menu`);
  if (!menu) return;
  openMenu(menu, {
    anchor: btn,
    trigger: btn,
    focus,
    inside: [bar],
    onNavigate(dir) {
      const all = barButtons(bar);
      const next = all[(all.indexOf(btn) + dir + all.length) % all.length];
      if (!next) return;
      next.focus();
      openBarMenu(next);
    },
  });
}
const barOpen = (bar) => barButtons(bar).some((b) => b.getAttribute("aria-expanded") === "true");
on("click", ".lg-menubar__item", (e, btn) => {
  const menu = D.getElementById(`${btn.getAttribute("data-menu-id")}-menu`);
  if (menu && isOpen(menu)) closeLayer(menu);
  else openBarMenu(btn);
});
D.addEventListener("mouseover", (e) => {
  const btn = e.target instanceof Element && e.target.closest(".lg-menubar__item");
  if (btn && !btn.disabled && barOpen(btn.closest(".lg-menubar")) && btn.getAttribute("aria-expanded") !== "true") openBarMenu(btn);
});
D.addEventListener("focusin", (e) => {
  const btn = e.target instanceof Element && e.target.closest(".lg-menubar__item");
  if (btn) for (const other of $$("[data-menu-id]", btn.closest(".lg-menubar"))) other.tabIndex = other === btn ? 0 : -1;
});
on("keydown", ".lg-menubar", (e, bar) => {
  const btn = e.target instanceof Element && e.target.closest(".lg-menubar__item");
  if (!btn) return;
  if (e.key === "ArrowDown" || e.key === "ArrowUp") {
    e.preventDefault();
    openBarMenu(btn, e.key === "ArrowUp" ? "last" : "first");
  } else rove(e, bar, "[data-menu-id]:not(:disabled)");
});

/* ---------- Share ---------- */

const shareHref = (channel, url, title) => {
  const u = encodeURIComponent(url);
  const t = encodeURIComponent(title);
  switch (channel) {
    case "whatsapp":
      return `https://wa.me/?text=${title ? `${t}%20` : ""}${u}`;
    case "x":
      return `https://x.com/intent/post?url=${u}${title ? `&text=${t}` : ""}`;
    case "facebook":
      return `https://www.facebook.com/sharer/sharer.php?u=${u}`;
    case "telegram":
      return `https://t.me/share/url?url=${u}${title ? `&text=${t}` : ""}`;
    case "linkedin":
      return `https://www.linkedin.com/sharing/share-offsite/?url=${u}`;
    default:
      return `mailto:?subject=${t}&body=${u}`;
  }
};
const shareOf = (menu) => ({ url: data(menu, "share-url", W.location.href), title: data(menu, "share-title", "") });
D.addEventListener("lg:open", (e) => {
  const menu = e.target;
  if (!(menu instanceof Element) || !$("[data-lg-share]", menu)) return;
  const { url, title } = shareOf(menu);
  for (const item of $$("[data-lg-share]", menu)) {
    const channel = data(item, "share");
    if (channel === "native") item.hidden = typeof navigator.share !== "function";
    else if (channel !== "copy" && !has(menu, "share-url")) item.setAttribute("href", shareHref(channel, url, title));
  }
});
/** Runs a share item. Returns false when the menu should stay as it is. */
function shareAction(e, item, menu) {
  const { url, title } = shareOf(menu);
  const channel = data(item, "share");
  if (channel === "copy") {
    copyText(url).then((ok) => {
      if (!ok) return;
      swapIcon(item, "check");
      const trigger = $(`[data-lg-menu="${menu.id}"]`);
      const status = menu.nextElementSibling;
      if (status?.getAttribute("role") === "status") status.textContent = L.linkCopied;
      emit(trigger || menu, "copied", { text: url });
      setTimeout(() => {
        swapIcon(item, "link");
        if (status?.getAttribute("role") === "status") status.textContent = "";
      }, 2000);
    });
  } else if (channel === "native") navigator.share({ url, title }).catch(() => {});
  return true;
}

export { focusable };
