/*! Logos UI: behaviour for the server-rendered components. MIT licence. https://github.com/NathPribady/logos-ui-rust */
import { D, W, closeLayer, data, isOpen, on, readLocale, scan, startLayers } from "./core.js";
import { loading, progress, selectTab, setStep, setTheme } from "./basic.js";

// The rest of the script is split by kind of component and fetched only by pages that use it.
const PARTS = {
  forms: () => import("./forms.js"),
  overlays: () => import("./overlays.js"),
  listbox: () => import("./listbox.js"),
  map: () => import("./map.js"),
  media: () => import("./media.js"),
  charts: () => import("./charts.js"),
  chat: () => import("./chat.js"),
  dates: () => import("./dates.js"),
  table: () => import("./table.js"),
  toast: () => import("./toast.js"),
  widgets: () => import("./widgets.js"),
};
const NEEDS = {
  forms: ".lg-form, .lg-field, .lg-search, [data-lg-password], .lg-number, .lg-otp, fieldset.lg-rating, .lg-upload",
  overlays: '[data-lg-layer="modal"], [data-lg-layer="popover"], [data-lg-layer="menu"], [data-lg-tooltip], [data-lg-hovercard], [data-lg-infotip], [data-lg-open], .lg-menubar, [data-lg-sidebar-trigger]',
  listbox: ".lg-select-trigger, .lg-combobox, .lg-multiselect, .lg-command",
  map: ".lg-map, .lg-geo",
  media: ".lg-carousel, .lg-video, .lg-audio, .lg-gallery",
  charts: ".lg-chart__plot, [data-lg-chart-table]",
  chat: ".lg-chat, .lg-compose, .lg-attachment__remove, .lg-questionnaire",
  dates: ".lg-cal, .lg-datepicker, .lg-daterange",
  table: ".lg-datatable",
  toast: ".lg-toaster > .lg-toast",
  widgets: ".lg-resizable, .lg-tree, .lg-slider:not(.lg-audio__seek > *), .lg-range, .lg-facet, .lg-facet-list",
};
const loaded = {};
/** Loads one part of the script; the promise resolves to its exports. */
const part = (name) => (loaded[name] ||= PARTS[name]().then((m) => (scan(), m)));

/** Sets up the components in a piece of the page; call it for markup you add yourself if the page hides mutations from it. */
function init(root = D) {
  // The whole page: its language may have changed with its content.
  if (root === D) readLocale();
  // Floating elements written inside a <template> (so they survive in paragraphs and table rows) take their place.
  for (const tpl of root.querySelectorAll("template[data-lg-unpack]")) tpl.replaceWith(tpl.content);
  for (const name in NEEDS) if (!loaded[name] && ((root instanceof Element && root.matches(NEEDS[name])) || root.querySelector(NEEDS[name]))) part(name);
  scan(root);
}

/** Opens a dialog, sheet, drawer, command palette or popover: the element, or its id. */
async function open(target) {
  const el = typeof target === "string" ? D.getElementById(target) : target;
  if (!el) return;
  const { openModal, openPopover } = await part("overlays");
  if (el.matches('[data-lg-layer="popover"]')) openPopover(el);
  else openModal(el);
}

/** Closes the layer that is, or contains, the element (or the element with this id). */
function close(target) {
  const el = typeof target === "string" ? D.getElementById(target) : target;
  const layer = el && (el.matches("[data-lg-layer]") ? el : el.closest("[data-lg-layer]") || el.parentElement?.closest("[data-lg-layer]"));
  if (layer && isOpen(layer)) closeLayer(layer);
}

function start() {
  startLayers();
  init();
  new MutationObserver((records) => {
    for (const r of records) for (const node of r.addedNodes) if (node.nodeType === 1) init(node);
  }).observe(D.documentElement, { childList: true, subtree: true });
}

/**
 * Shows a brief message that does not interrupt: `toast("Saved")`, or
 * `toast({ title, description, tone, duration, action: { label, onClick } })`. Returns an id for
 * `toast.update(id, …)` and `toast.dismiss(id)`. Also `toast.success(title, description)`, `.error`, `.warning`,
 * `.info`, and `toast.promise(promise, { loading, success, error })`.
 */
let toasts = 0;
function toast(opts) {
  const id = ++toasts;
  part("toast").then((m) => m.show(id, opts));
  return id;
}
const toastAs = (tone) => (title, description) => toast({ title, description, tone });
const settle = (message, value) => (typeof message === "function" ? message(value) : message);
Object.assign(toast, {
  success: toastAs("success"),
  error: toastAs("danger"),
  warning: toastAs("warning"),
  info: toastAs("info"),
  update: (id, opts) => void part("toast").then((m) => m.update(id, opts)),
  dismiss: (id) => void part("toast").then((m) => m.dismiss(id)),
  promise(promise, messages) {
    const id = toast({ title: messages.loading, duration: 0 });
    promise.then(
      (value) => toast.update(id, { title: settle(messages.success, value), tone: "success" }),
      (reason) => toast.update(id, { title: settle(messages.error, reason), tone: "danger" }),
    );
    return promise;
  },
});
// A control can show a message without any script of your own: data-lg-toast="Saved".
on("click", "[data-lg-toast]", (e, el) => toast({ title: data(el, "toast"), description: data(el, "toast-description"), tone: data(el, "toast-tone") }));

/** Switches a message composer between its send button and its stop button. */
const busy = (...args) => part("chat").then((m) => m.busy(...args));
/** The controls of a tile map: `(await LogosUI.map(element)).flyTo({ center: [lng, lat], zoom })`, `.fitBounds(..)`, `.getView()`, `.setMarkers(..)`, `.setLayer(id, items)`. */
const map = (el) => part("map").then((m) => m.mapOf(el));
/** Opens the full-screen image viewer: `lightbox({ images: [{ src, alt, caption }], index, label })`. */
const lightbox = (...args) => part("media").then((m) => m.lightbox(...args));
/** Redraws a pagination of buttons for another page (and, if given, another number of pages). */
const setPage = (...args) => part("table").then((m) => m.setPage(...args));
/** Sets both values of a range slider. */
const setRange = (...args) => part("widgets").then((m) => m.setRange(...args));
/** Replaces a combobox's suggestions; see `setOptions` in the list part. */
const setOptions = (...args) => part("listbox").then((m) => m.setOptions(...args));
W.LogosUI = { version: VERSION, init, open, close, lightbox, map, selectTab, setBusy: busy, setLoading: loading, setOptions, setPage, setProgress: progress, setRange, setStep, setTheme, toast, part };

if (D.readyState === "loading") D.addEventListener("DOMContentLoaded", start);
else start();
