// Lists of options: select, combobox, multi-select and the command palette.
import { $, $$, D, L, attr, closeLayer, data, emit, escapeHtml, fill, flag, fold, has, html, icon, isOpen, num, on, openLayer, setup, typeahead } from "./core.js";

const OPTION = '[role="option"]:not([aria-disabled="true"])';
const CHECK = icon("check", 16);
const labelOf = (o) => $(".lg-option__label", o)?.textContent ?? o.textContent;
const valueOf = (o) => data(o, "value", labelOf(o));

/* ---------- "Active descendant" navigation: focus stays on the input or button while a highlight moves ---------- */

const activeOf = (list) => $('[role="option"][data-active="true"]', list);
function setActive(owner, list, el, scroll = true) {
  for (const o of $$('[role="option"][data-active]', list)) {
    o.removeAttribute("data-active");
    if (list.classList.contains("lg-command__list")) o.setAttribute("aria-selected", "false");
  }
  if (el) {
    el.setAttribute("data-active", "true");
    if (list.classList.contains("lg-command__list")) el.setAttribute("aria-selected", "true");
    owner.setAttribute("aria-activedescendant", el.id);
    if (scroll && el.scrollIntoView) el.scrollIntoView({ block: "nearest" });
  } else owner.removeAttribute("aria-activedescendant");
}
function move(owner, list, to) {
  const items = $$(OPTION, list);
  if (!items.length) return setActive(owner, list, null);
  if (to === "first") return setActive(owner, list, items[0]);
  if (to === "last") return setActive(owner, list, items[items.length - 1]);
  if (to === "selected") return setActive(owner, list, items.find((i) => i.getAttribute("aria-selected") === "true") || items[0]);
  const idx = items.indexOf(activeOf(list));
  let next = idx + to;
  if (idx === -1) next = to > 0 ? 0 : items.length - 1;
  else if (next < 0) next = Math.abs(to) === 1 ? items.length - 1 : 0;
  else if (next >= items.length) next = Math.abs(to) === 1 ? 0 : items.length - 1;
  setActive(owner, list, items[next]);
}
/** Handles ArrowUp/Down and PageUp/Down. Returns true when the key was used. */
function moveByKey(e, owner, list) {
  const step = e.key === "ArrowDown" ? 1 : e.key === "ArrowUp" ? -1 : e.key === "PageDown" ? 8 : e.key === "PageUp" ? -8 : 0;
  if (!step) return false;
  e.preventDefault();
  move(owner, list, step);
  return true;
}

const ownerOf = (list) => {
  if (list.classList.contains("lg-command__list")) return $("input", list.parentElement);
  const id = list.id.replace(/-list$/, "");
  return D.getElementById(id);
};
// Options are not focusable: pressing one must not take focus from the input or button.
on("mousedown", ".lg-listbox, .lg-command__list", (e) => e.preventDefault());
D.addEventListener("pointermove", (e) => {
  const o = e.target instanceof Element && e.target.closest('.lg-listbox [role="option"], .lg-command__list [role="option"]');
  if (!o || o.getAttribute("aria-disabled") === "true" || o.getAttribute("data-active") === "true") return;
  const list = o.closest(".lg-listbox, .lg-command__list");
  const owner = ownerOf(list);
  if (owner) setActive(owner, list, o, false);
});

const setSelected = (o, on) => {
  o.setAttribute("aria-selected", String(on));
  const check = $(".lg-option__check", o);
  if (check) check.innerHTML = on ? CHECK : "";
};
const hiddenAfter = (el) => (el.nextElementSibling?.matches('input[type="hidden"]') ? el.nextElementSibling : null);

/* ---------- Filtering: the options stay in the page; the list is rebuilt from the ones that match ---------- */

const all = new WeakMap();
const entries = (list) => {
  if (!all.has(list)) all.set(list, $$('[role="option"]:not([data-lg-create])', list));
  return all.get(list);
};
const matches = (o, q) => [labelOf(o), $(".lg-option__desc", o)?.textContent || "", ...(data(o, "keywords", "").split(/\s+/))].some((s) => fold(s).includes(q));
function filtered(list, query) {
  const items = entries(list);
  const q = fold(query.trim());
  if (!q) return items;
  const hits = items.filter((o) => matches(o, q));
  // Labels that start with the query come first; the rest keep their order.
  return [...hits.filter((o) => fold(labelOf(o)).startsWith(q)), ...hits.filter((o) => !fold(labelOf(o)).startsWith(q))];
}
/** Rebuilds a list from the given options, under their group headings, with an optional extra row. */
function draw(list, items, { footer, headingId = (i) => `${list.id}-group-${i}`, grouped = (o) => data(o, "group"), merge = false } = {}) {
  const groups = [];
  for (const o of items) {
    const name = grouped(o);
    const last = merge ? groups.find((g) => g.name === name) : groups[groups.length - 1];
    if (last && last.name === name) last.items.push(o);
    else groups.push({ name, items: [o] });
  }
  const nodes = [];
  groups.forEach((g, i) => {
    if (g.name == null) return nodes.push(...g.items);
    const box = html(`<div role="group" aria-labelledby="${headingId(i)}" class="lg-listbox__group"><div id="${headingId(i)}" class="lg-listbox__heading" role="presentation">${escapeHtml(g.name)}</div></div>`);
    box.append(...g.items);
    nodes.push(box);
  });
  if (footer) nodes.push(footer);
  const empty = !items.length && !footer;
  if (empty) nodes.push(html(`<div role="status" class="lg-listbox__empty">${escapeHtml(data(list, "empty", L.noResults))}</div>`));
  list.replaceChildren(...nodes);
  attr(list, "role", empty ? null : "listbox");
  return empty;
}

/* ---------- Select ---------- */

const selectList = (trigger) => D.getElementById(`${trigger.id}-list`);

function chooseSelect(trigger, option) {
  const list = selectList(trigger);
  for (const o of $$('[role="option"]', list)) setSelected(o, o === option);
  $(".lg-option__icon", trigger)?.remove();
  const icon = $(".lg-option__icon", option);
  const value = $(".lg-select-trigger__value", trigger);
  if (icon) value.before(icon.cloneNode(true));
  value.textContent = labelOf(option);
  flag(trigger, "data-placeholder", false);
  const hidden = hiddenAfter(trigger);
  if (hidden) hidden.value = valueOf(option);
  emit(trigger, "change", { value: valueOf(option) });
}
function openSelect(trigger) {
  const list = selectList(trigger);
  if (!list || isOpen(list) || trigger.disabled) return;
  openLayer(list, {
    anchor: trigger,
    inside: [trigger],
    position: { matchWidth: true, offset: 4 },
    onClose() {
      trigger.setAttribute("aria-expanded", "false");
      trigger.removeAttribute("aria-controls");
      trigger.removeAttribute("aria-activedescendant");
    },
  });
  trigger.setAttribute("aria-expanded", "true");
  trigger.setAttribute("aria-controls", list.id);
  // Highlight the selected option (or the first) whenever the list opens.
  requestAnimationFrame(() => move(trigger, list, "selected"));
}
const closeSelect = (trigger) => closeLayer(selectList(trigger));
function pickActive(trigger) {
  const list = selectList(trigger);
  const el = activeOf(list);
  if (el) chooseSelect(trigger, el);
  closeSelect(trigger);
}
on("click", ".lg-select-trigger", (e, trigger) => (isOpen(selectList(trigger)) ? closeSelect(trigger) : openSelect(trigger)));
D.addEventListener("focusout", (e) => e.target instanceof Element && e.target.matches(".lg-select-trigger") && closeSelect(e.target));
on("keydown", ".lg-select-trigger", (e, trigger) => {
  if (e.defaultPrevented || trigger.disabled) return;
  const list = selectList(trigger);
  if (!list) return;
  const jump = () => {
    const text = typeahead(e, trigger);
    if (!text) return;
    const hit = $$(OPTION, list).find((o) => labelOf(o).toLowerCase().startsWith(text));
    if (!hit) return;
    if (isOpen(list)) setActive(trigger, list, hit);
    else chooseSelect(trigger, hit);
  };
  if (!isOpen(list)) {
    if (["ArrowDown", "ArrowUp", "Enter", " ", "Home", "End"].includes(e.key)) {
      e.preventDefault();
      openSelect(trigger);
    } else jump();
    return;
  }
  if (moveByKey(e, trigger, list)) return;
  if (e.key === "Home") (e.preventDefault(), move(trigger, list, "first"));
  else if (e.key === "End") (e.preventDefault(), move(trigger, list, "last"));
  else if (e.key === "Enter" || e.key === " ") (e.preventDefault(), pickActive(trigger));
  else if (e.key === "Tab") pickActive(trigger);
  else jump();
});

/* ---------- Combobox ---------- */

const comboList = (input) => D.getElementById(`${input.id}-list`);
const combo = new WeakMap();
const comboState = (box) => {
  if (!combo.has(box)) {
    const input = $(".lg-control__input", box);
    const selected = $('[role="option"][aria-selected="true"]', comboList(input));
    combo.set(box, { dirty: false, current: selected || null });
  }
  return combo.get(box);
};

function syncComboClear(box) {
  const input = $(".lg-control__input", box);
  const existing = $(':scope > button.lg-control__btn:not([aria-hidden="true"])', box);
  const want = !has(box, "not-clearable") && !!input.value && !input.disabled;
  if (want && !existing) {
    const btn = html(`<button type="button" class="lg-control__btn" aria-label="${escapeHtml(L.clear)}" tabindex="-1">${icon("x", 14)}</button>`);
    ($(':scope > button.lg-control__btn[aria-hidden="true"]', box) || { before: (n) => box.appendChild(n) }).before(btn);
  } else if (!want && existing) existing.remove();
}
function setComboValue(box, option, text) {
  const input = $(".lg-control__input", box);
  const state = comboState(box);
  const changed = state.current !== option;
  state.current = option;
  for (const o of entries(comboList(input))) setSelected(o, o === option);
  if (text !== undefined) input.value = text;
  syncComboClear(box);
  const hidden = hiddenAfter(box);
  const value = option ? valueOf(option) : has(box, "custom") ? input.value : "";
  if (hidden) hidden.value = value;
  if (changed) emit(box, "change", { value: option ? valueOf(option) : null });
}
function drawCombo(box) {
  const input = $(".lg-control__input", box);
  const list = comboList(input);
  const state = comboState(box);
  if (has(box, "prefiltered")) {
    all.delete(list);
    return !$$('[role="option"]', list).length;
  }
  const shown = state.dirty ? filtered(list, input.value) : entries(list);
  const empty = draw(list, shown);
  // When suggestions change, highlight the first one so Enter picks it (unless free text is allowed).
  const first = shown.find((o) => o.getAttribute("aria-disabled") !== "true");
  if (state.dirty && !has(box, "custom") && first) setActive(input, list, first);
  else if (activeOf(list) && !shown.includes(activeOf(list))) setActive(input, list, null);
  return empty;
}
function openCombo(box, then) {
  const input = $(".lg-control__input", box);
  const list = comboList(input);
  if (!list || input.disabled) return;
  const empty = drawCombo(box);
  if (has(box, "custom") && empty && !$(".lg-combobox__spinner", box)) return closeCombo(box);
  if (!isOpen(list)) {
    openLayer(list, {
      anchor: box,
      inside: [box],
      position: { matchWidth: true, offset: 4 },
      onClose() {
        input.setAttribute("aria-expanded", "false");
        input.removeAttribute("aria-controls");
        setActive(input, list, null);
      },
    });
    input.setAttribute("aria-expanded", "true");
    input.setAttribute("aria-controls", list.id);
  }
  then?.(list);
}
const closeCombo = (box) => closeLayer(comboList($(".lg-control__input", box)));
function pickCombo(box, option) {
  comboState(box).dirty = false;
  setComboValue(box, option, labelOf(option));
  closeCombo(box);
}
function clearCombo(box) {
  comboState(box).dirty = false;
  setComboValue(box, null, "");
  $(".lg-control__input", box).focus();
}

/**
 * Replaces a combobox's suggestions: for searches answered by your server (a combobox written with `prefiltered`).
 * `options` are `{ value, label, description?, disabled? }`; `loading` shows the spinner; `emptyText` is the line
 * shown when there is nothing to suggest.
 */
export function setOptions(box, options, { loading = false, emptyText } = {}) {
  const input = $(".lg-control__input", box);
  const list = comboList(input);
  const state = comboState(box);
  if (emptyText !== undefined) list.dataset.lgEmpty = emptyText;
  const rows = options.map((o, i) =>
    html(
      `<div id="${list.id}-opt-${i}" role="option" aria-selected="false"${o.disabled ? ' aria-disabled="true"' : ""} class="lg-option" data-lg-value="${escapeHtml(String(o.value))}"><span class="lg-option__text"><span class="lg-option__label">${escapeHtml(o.label)}</span>${o.description ? `<span class="lg-option__desc">${escapeHtml(o.description)}</span>` : ""}</span><span class="lg-option__check" aria-hidden="true"></span></div>`,
    ),
  );
  all.delete(list);
  state.current = null;
  list.replaceChildren(...(rows.length ? rows : [html(`<div role="status" class="lg-listbox__empty">${escapeHtml(data(list, "empty", L.noResults))}</div>`)]));
  attr(list, "role", rows.length ? "listbox" : null);
  const spinner = $(".lg-combobox__spinner", box);
  if (loading && !spinner) input.after(html('<span class="lg-spinner lg-combobox__spinner" data-size="sm" aria-hidden="true"></span>'));
  else if (!loading) spinner?.remove();
  setActive(input, list, null);
  if (D.activeElement === input && state.dirty) openCombo(box);
}

on("input", ".lg-combobox .lg-control__input", (e, input) => {
  const box = input.closest(".lg-combobox");
  const state = comboState(box);
  state.dirty = true;
  emit(box, "input", { text: input.value });
  if (!has(box, "custom") && state.current && input.value === "") setComboValue(box, null);
  else if (has(box, "custom")) {
    const hidden = hiddenAfter(box);
    if (hidden && !state.current) hidden.value = input.value;
  }
  syncComboClear(box);
  openCombo(box);
});
on("click", ".lg-combobox", (e, box) => {
  const input = $(".lg-control__input", box);
  const btn = e.target.closest("button.lg-control__btn");
  if (btn && btn.getAttribute("aria-hidden") !== "true") return clearCombo(box);
  if (btn) {
    if (isOpen(comboList(input))) closeCombo(box);
    else openCombo(box);
  } else if (e.target === input) openCombo(box);
  input.focus();
});
on("mousedown", ".lg-combobox > button", (e) => e.preventDefault());
D.addEventListener("focusout", (e) => {
  const input = e.target instanceof Element && e.target.matches(".lg-combobox .lg-control__input") ? e.target : null;
  if (!input) return;
  const box = input.closest(".lg-combobox");
  const state = comboState(box);
  closeCombo(box);
  state.dirty = false;
  // Free text is kept; otherwise fall back to the selected option's label.
  if (!has(box, "custom")) {
    input.value = state.current ? labelOf(state.current) : "";
    syncComboClear(box);
  }
});
on("keydown", ".lg-combobox .lg-control__input", (e, input) => {
  if (e.defaultPrevented) return;
  const box = input.closest(".lg-combobox");
  const list = comboList(input);
  const state = comboState(box);
  const open = isOpen(list);
  if (e.key === "ArrowDown" || e.key === "ArrowUp") {
    e.preventDefault();
    if (!open) openCombo(box, () => requestAnimationFrame(() => move(input, list, e.key === "ArrowUp" ? "last" : state.current ? "selected" : "first")));
    else move(input, list, e.key === "ArrowDown" ? 1 : -1);
  } else if (e.key === "Enter") {
    const el = open ? activeOf(list) : null;
    if (el) {
      e.preventDefault();
      pickCombo(box, el);
    } else if (has(box, "custom")) {
      closeCombo(box);
      emit(box, "submit", { text: input.value });
    }
  } else if (e.key === "Escape" && !open && input.value && !has(box, "not-clearable")) {
    e.preventDefault();
    clearCombo(box);
  } else if (open && (e.key === "PageDown" || e.key === "PageUp")) moveByKey(e, input, list);
});

/* ---------- Multi-select ---------- */

const multiValues = (box) => $$(":scope > .lg-chip", box).map((c) => data(c, "value"));
const multiLabel = (list, value) => {
  const o = entries(list).find((x) => valueOf(x) === value);
  return o ? labelOf(o) : value;
};
function setMulti(box, values) {
  const input = $(".lg-control__input", box);
  const list = comboList(input);
  $$(":scope > .lg-chip", box).forEach((c) => c.remove());
  for (const v of values) {
    const label = multiLabel(list, v);
    input.before(html(`<span class="lg-chip" data-size="sm" data-removable="true" data-lg-value="${escapeHtml(v)}"><span class="lg-chip__label">${escapeHtml(label)}</span><button type="button" class="lg-chip__remove"${input.disabled ? " disabled" : ""} aria-label="${escapeHtml(fill(L.remove, { label }))}">${icon("x", 12)}</button></span>`));
  }
  for (const o of entries(list)) setSelected(o, values.includes(valueOf(o)));
  attr(input, "placeholder", values.length ? null : data(box, "placeholder", null));
  // The hidden inputs sit between the field and its status text.
  let node = box.nextElementSibling;
  while (node && node.matches('input[type="hidden"]')) {
    const next = node.nextElementSibling;
    node.remove();
    node = next;
  }
  if (has(box, "name")) for (const v of [...values].reverse()) box.after(html(`<input type="hidden" name="${escapeHtml(data(box, "name"))}" value="${escapeHtml(v)}">`));
  const status = node && node.getAttribute("role") === "status" ? node : null;
  if (status) status.textContent = values.length ? fill(L.selectedCount, { n: values.length }) : "";
  emit(box, "change", { value: values });
  if (isOpen(list)) drawMulti(box);
}
const multiFull = (box) => has(box, "max") && multiValues(box).length >= num(box, "max", Infinity);
function canCreate(box) {
  const input = $(".lg-control__input", box);
  const typed = input.value.trim();
  return has(box, "creatable") && !!typed && !multiFull(box) && !multiValues(box).includes(typed) && !entries(comboList(input)).some((o) => labelOf(o).toLowerCase() === typed.toLowerCase());
}
function drawMulti(box) {
  const input = $(".lg-control__input", box);
  const list = comboList(input);
  const shown = filtered(list, input.value);
  const create = canCreate(box);
  const footer = create ? html(`<div id="${list.id}-create" role="option" aria-selected="false" class="lg-option" data-lg-create><span class="lg-option__text">${escapeHtml(fill(L.create, { label: input.value.trim() }))}</span></div>`) : null;
  draw(list, shown, { footer });
  return shown.length > 0 || create || !has(box, "creatable");
}
function openMulti(box, highlight) {
  const input = $(".lg-control__input", box);
  const list = comboList(input);
  if (!list || input.disabled) return;
  if (!drawMulti(box)) return closeLayer(list);
  if (!isOpen(list)) {
    openLayer(list, {
      anchor: box,
      inside: [box],
      position: { matchWidth: true, offset: 4 },
      onClose() {
        input.setAttribute("aria-expanded", "false");
        input.removeAttribute("aria-controls");
        setActive(input, list, null);
      },
    });
    input.setAttribute("aria-expanded", "true");
    input.setAttribute("aria-controls", list.id);
  }
  if (highlight) setActive(input, list, $(OPTION, list));
}
function toggleMulti(box, value) {
  const values = multiValues(box);
  const input = $(".lg-control__input", box);
  if (values.includes(value)) setMulti(box, values.filter((v) => v !== value));
  else if (!multiFull(box)) setMulti(box, [...values, value]);
  input.value = "";
  if (isOpen(comboList(input))) drawMulti(box);
}
function createMulti(box) {
  const input = $(".lg-control__input", box);
  const typed = input.value.trim();
  const create = canCreate(box);
  input.value = "";
  if (create) setMulti(box, [...multiValues(box), typed]);
}
on("input", ".lg-multiselect .lg-control__input", (e, input) => openMulti(input.closest(".lg-multiselect"), !!input.value));
on("click", ".lg-multiselect", (e, box) => {
  const input = $(".lg-control__input", box);
  const remove = e.target.closest(".lg-chip__remove");
  if (remove) setMulti(box, multiValues(box).filter((v) => v !== data(remove.closest(".lg-chip"), "value")));
  else if (e.target === input) openMulti(box);
  input.focus();
});
on("mousedown", ".lg-multiselect .lg-chip__remove", (e) => e.preventDefault());
D.addEventListener("focusout", (e) => {
  const input = e.target instanceof Element && e.target.matches(".lg-multiselect .lg-control__input") ? e.target : null;
  if (!input) return;
  const box = input.closest(".lg-multiselect");
  if (has(box, "creatable")) createMulti(box);
  else input.value = "";
  closeLayer(comboList(input));
});
on("keydown", ".lg-multiselect .lg-control__input", (e, input) => {
  if (e.defaultPrevented) return;
  const box = input.closest(".lg-multiselect");
  const list = comboList(input);
  const open = isOpen(list);
  if (e.key === "ArrowDown" || e.key === "ArrowUp") {
    e.preventDefault();
    if (!open) {
      openMulti(box);
      requestAnimationFrame(() => move(input, list, e.key === "ArrowUp" ? "last" : "first"));
    } else move(input, list, e.key === "ArrowDown" ? 1 : -1);
  } else if (e.key === "Enter" || (has(box, "creatable") && e.key === ",")) {
    const el = open && e.key === "Enter" ? activeOf(list) : null;
    if ((el && has(el, "create")) || (!el && canCreate(box))) {
      e.preventDefault();
      createMulti(box);
    } else if (el) {
      e.preventDefault();
      toggleMulti(box, valueOf(el));
    } else if (e.key === ",") e.preventDefault();
  } else if (e.key === "Backspace" && !input.value && multiValues(box).length) {
    setMulti(box, multiValues(box).slice(0, -1));
  }
});

/* ---------- Picking with the pointer ---------- */

on("click", '.lg-listbox [role="option"]', (e, option) => {
  if (option.getAttribute("aria-disabled") === "true") return;
  const list = option.closest(".lg-listbox");
  const owner = ownerOf(list);
  if (!owner) return;
  if (owner.matches(".lg-select-trigger")) {
    chooseSelect(owner, option);
    return closeSelect(owner);
  }
  const multi = owner.closest(".lg-multiselect");
  if (multi) return has(option, "create") ? createMulti(multi) : toggleMulti(multi, valueOf(option));
  const box = owner.closest(".lg-combobox");
  if (box) pickCombo(box, option);
});

/* ---------- Command palette ---------- */

const score = (o, q) => {
  const label = fold(labelOf(o));
  if (label.startsWith(q)) return 3;
  if (label.split(/\s+/).some((w) => w.startsWith(q))) return 2;
  if (label.includes(q)) return 1;
  return [$(".lg-option__desc", o)?.textContent || "", data(o, "group", ""), ...data(o, "keywords", "").split(/\s+/)].some((s) => s && fold(s).includes(q)) ? 0.5 : 0;
};
function drawCommand(command) {
  const input = $(".lg-command__search input", command);
  const list = $(".lg-command__list", command);
  if (!has(command, "prefiltered")) {
    const items = entries(list);
    const q = fold(input.value.trim());
    const shown = q
      ? items
          .map((o, i) => ({ o, i, s: score(o, q) }))
          .filter((x) => x.s > 0)
          .sort((a, b) => b.s - a.s || a.i - b.i)
          .map((x) => x.o)
      : items;
    const empty = draw(list, shown, { merge: true, headingId: (i) => `${list.id.replace(/-list$/, "")}-g${i}` });
    attr(list, "aria-label", empty ? null : input.getAttribute("aria-label"));
  } else all.delete(list);
  // The first match is always ready for Enter.
  setActive(input, list, $(OPTION, list), false);
  list.scrollTop = 0;
}
setup(".lg-command", drawCommand);
on("input", ".lg-command__search input", (e, input) => {
  const command = input.closest(".lg-command");
  emit(command, "input", { text: input.value });
  drawCommand(command);
});
on("keydown", ".lg-command__search input", (e, input) => {
  const list = $(".lg-command__list", input.closest(".lg-command"));
  if (moveByKey(e, input, list)) return;
  if (e.key === "Home" && e.ctrlKey) (e.preventDefault(), move(input, list, "first"));
  else if (e.key === "End" && e.ctrlKey) (e.preventDefault(), move(input, list, "last"));
  else if (e.key === "Enter") {
    const el = activeOf(list);
    if (el) {
      e.preventDefault();
      el.click();
    }
  }
});
on("click", '.lg-command__list [role="option"]', (e, option) => {
  if (option.getAttribute("aria-disabled") === "true") return e.preventDefault();
  const command = option.closest(".lg-command");
  emit(option, "select", { id: data(option, "id", labelOf(option)), label: labelOf(option) });
  const dialog = command.closest(".lg-command-dialog");
  if (dialog && !has(dialog, "keep-open")) closeLayer(dialog.closest("[data-lg-layer]"));
});
// A palette that opens starts from an empty search.
D.addEventListener("lg:open", (e) => {
  const command = e.target instanceof Element && $(".lg-command", e.target);
  if (!command || !e.target.matches(".lg-command-dialog")) return;
  $(".lg-command__search input", command).value = "";
  drawCommand(command);
});
