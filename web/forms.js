// Form behaviour: inline validation messages and the enhanced inputs.
import { $, $$, D, L, attr, clamp, data, emit, escapeHtml, fill, flag, has, html, icon, num, on, setup, swapIcon } from "./core.js";

/* ---------- Validation: the browser's rules, reported inline in the page's language ---------- */

function validationMessage(el) {
  const v = el.validity;
  if (!v || v.valid) return "";
  if (v.customError) return el.validationMessage;
  if (v.valueMissing) return L.valueMissing;
  if (v.typeMismatch) return L.typeMismatch;
  if (v.tooShort) return fill(L.tooShort, { min: el.minLength });
  if (v.tooLong) return fill(L.tooLong, { max: el.maxLength });
  if (v.rangeUnderflow) return fill(L.rangeUnderflow, { min: el.min });
  if (v.rangeOverflow) return fill(L.rangeOverflow, { max: el.max });
  if (v.patternMismatch) return el.title || L.patternMismatch;
  if (v.stepMismatch) return L.stepMismatch;
  if (v.badInput) return L.badInput;
  return el.validationMessage;
}

const tokens = (el, name) => (el.getAttribute(name) || "").split(/\s+/).filter(Boolean);

/** Shows (or, with an empty message, clears) a field's validation message. A message the server wrote is left alone. */
function setFieldMessage(control, message) {
  const field = control.closest(".lg-field");
  if (!field || !control.id) return;
  const id = `${control.id}-error`;
  let p = D.getElementById(id);
  if (p && !has(p, "native")) return;
  if (message) {
    if (!p) {
      p = D.createElement("p");
      p.id = id;
      p.className = "lg-field__error";
      p.setAttribute("data-lg-native", "");
      // After the control, or after the box that wraps it.
      let anchor = control;
      while (anchor.parentElement && anchor.parentElement !== field) anchor = anchor.parentElement;
      anchor.after(p);
    }
    p.textContent = message;
    flag(field, "data-invalid", true);
    control.setAttribute("aria-invalid", "true");
    const described = tokens(control, "aria-describedby");
    if (!described.includes(id)) control.setAttribute("aria-describedby", [id, ...described].join(" "));
  } else if (p) {
    p.remove();
    flag(field, "data-invalid", false);
    control.removeAttribute("aria-invalid");
    attr(control, "aria-describedby", tokens(control, "aria-describedby").filter((t) => t !== id).join(" ") || null);
  }
}

D.addEventListener(
  "invalid",
  (e) => {
    const control = e.target;
    if (!(control instanceof Element) || !control.closest(".lg-field")) return;
    e.preventDefault(); // replace the browser's bubble with the inline message
    setFieldMessage(control, validationMessage(control));
  },
  true,
);
D.addEventListener("input", (e) => {
  const control = e.target;
  const shown = control instanceof Element && control.id ? D.getElementById(`${control.id}-error`) : null;
  if (shown && has(shown, "native")) setFieldMessage(control, validationMessage(control));
});
D.addEventListener(
  "submit",
  (e) => {
    const form = e.target;
    if (!(form instanceof HTMLFormElement) || !form.classList.contains("lg-form")) return;
    if (!form.checkValidity()) {
      e.preventDefault();
      e.stopImmediatePropagation();
      $(":invalid:not(fieldset)", form)?.focus();
    }
  },
  true,
);

/* ---------- Search field ---------- */

const clearButton = () => html(`<button type="button" class="lg-control__btn" aria-label="${escapeHtml(L.clear)}">${icon("x", 14)}</button>`);
function syncSearch(box) {
  const input = $(".lg-control__input", box);
  const existing = $(":scope > button.lg-control__btn", box);
  const want = !!input.value && !input.disabled;
  if (want && !existing) input.after(clearButton());
  else if (!want && existing) existing.remove();
}
function setSearch(box, value) {
  const input = $(".lg-control__input", box);
  input.value = value;
  syncSearch(box);
  input.dispatchEvent(new Event("input", { bubbles: true }));
}
on("input", ".lg-search .lg-control__input", (e, input) => syncSearch(input.closest(".lg-search")));
on("click", ".lg-search", (e, box) => {
  const input = $(".lg-control__input", box);
  if (e.target.closest("button.lg-control__btn")) setSearch(box, "");
  input.focus();
});
on("keydown", ".lg-search .lg-control__input", (e, input) => {
  if (e.key === "Escape" && input.value) {
    e.preventDefault();
    e.stopPropagation();
    setSearch(input.closest(".lg-search"), "");
  }
});

/* ---------- Password field ---------- */

on("click", "[data-lg-password] > button.lg-control__btn", (e, btn) => {
  const input = $("input", btn.parentElement);
  const show = input.type === "password";
  input.type = show ? "text" : "password";
  btn.setAttribute("aria-pressed", String(show));
  btn.setAttribute("aria-label", show ? L.hidePassword : L.showPassword);
  swapIcon(btn, show ? "eyeOff" : "eye");
});

/* ---------- Number field ---------- */

const numberParts = (box) => {
  const input = $(".lg-control__input", box);
  const step = num(box, "step", 1);
  const limit = (name, fallback) => (input.hasAttribute(name) ? parseFloat(input.getAttribute(name)) : fallback);
  return { input, step, decimals: (String(step).split(".")[1] || "").length, min: limit("aria-valuemin", -Infinity), max: limit("aria-valuemax", Infinity), formatted: has(box, "prefix") || has(box, "suffix") || has(box, "grouped") };
};
const numberOf = (input) => (input.hasAttribute("aria-valuenow") ? parseFloat(input.getAttribute("aria-valuenow")) : null);
// Thousands are grouped with the separators the server used, so the text stays the same after an edit.
const grouped = (box, n) => {
  const [int, frac] = String(Math.abs(n)).split(".");
  return (n < 0 ? "-" : "") + int.replace(/\B(?=(\d{3})+(?!\d))/g, data(box, "grouped")) + (frac ? data(box, "decimal", ".") + frac : "");
};
const showNumber = (box, n) => (n === null ? "" : numberParts(box).formatted ? data(box, "prefix", "") + (has(box, "grouped") ? grouped(box, n) : String(n)) + data(box, "suffix", "") : String(n));

function setNumber(box, value) {
  const { input, min, max, formatted } = numberParts(box);
  const before = numberOf(input);
  attr(input, "aria-valuenow", value === null ? null : String(value));
  attr(input, "aria-valuetext", value !== null && formatted ? showNumber(box, value) : null);
  input.value = D.activeElement === input && formatted ? (value === null ? "" : String(value)) : showNumber(box, value);
  const [minus, plus] = $$(":scope > button.lg-control__btn", box);
  if (minus) minus.disabled = input.disabled || (value !== null && value <= min);
  if (plus) plus.disabled = input.disabled || (value !== null && value >= max);
  const hidden = $(":scope > input[data-lg-form]", box);
  if (hidden) hidden.value = value === null ? "" : String(value);
  if (before !== value) {
    emit(box, "change", { value });
    input.dispatchEvent(new Event("change", { bubbles: true }));
  }
}
const editing = new WeakSet();
function commitNumber(box) {
  const { input, min, max, decimals } = numberParts(box);
  if (!editing.has(input)) return;
  editing.delete(input);
  const text = input.value.trim();
  const parsed = text === "" ? null : Number(text.replace(",", "."));
  setNumber(box, parsed === null || Number.isNaN(parsed) ? null : Number(clamp(parsed, min, max).toFixed(decimals)));
}
function bumpNumber(box, dir) {
  const { input, step, min, max, decimals } = numberParts(box);
  const current = numberOf(input);
  setNumber(box, Number(clamp((current ?? (Number.isFinite(min) ? min : 0)) + dir * step, min, max).toFixed(decimals)));
}
on("input", ".lg-number .lg-control__input", (e, input) => editing.add(input));
on("click", ".lg-number > button.lg-control__btn", (e, btn) => {
  const box = btn.parentElement;
  commitNumber(box);
  bumpNumber(box, btn === $(":scope > button.lg-control__btn", box) ? -1 : 1);
});
D.addEventListener("focusin", (e) => {
  const input = e.target instanceof Element && e.target.matches(".lg-number .lg-control__input") ? e.target : null;
  if (!input) return;
  const box = input.closest(".lg-number");
  const n = numberOf(input);
  // While editing, the plain number is shown.
  if (numberParts(box).formatted && n !== null) input.value = String(n);
});
D.addEventListener("focusout", (e) => {
  const input = e.target instanceof Element && e.target.matches(".lg-number .lg-control__input") ? e.target : null;
  if (!input) return;
  const box = input.closest(".lg-number");
  if (editing.has(input)) commitNumber(box);
  else input.value = showNumber(box, numberOf(input));
});
on("keydown", ".lg-number .lg-control__input", (e, input) => {
  const box = input.closest(".lg-number");
  const { min, max } = numberParts(box);
  const jump = e.key === "ArrowUp" ? 1 : e.key === "ArrowDown" ? -1 : e.key === "PageUp" ? 10 : e.key === "PageDown" ? -10 : 0;
  if (jump) {
    e.preventDefault();
    commitNumber(box);
    bumpNumber(box, jump);
  } else if (e.key === "Home" && Number.isFinite(min)) {
    e.preventDefault();
    editing.delete(input);
    setNumber(box, min);
  } else if (e.key === "End" && Number.isFinite(max)) {
    e.preventDefault();
    editing.delete(input);
    setNumber(box, max);
  } else if (e.key === "Enter") commitNumber(box);
});

/* ---------- One-time code ---------- */

function drawOtp(box) {
  const input = $(".lg-otp__input", box);
  const slots = $$(".lg-otp__slot", box);
  const numeric = input.getAttribute("inputmode") === "numeric";
  const value = (numeric ? input.value.replace(/\D/g, "") : input.value.replace(/\s/g, "")).slice(0, slots.length);
  if (input.value !== value) input.value = value;
  const focused = D.activeElement === input;
  slots.forEach((slot, i) => {
    flag(slot, "data-active", focused && i === Math.min(value.length, slots.length - 1));
    flag(slot, "data-filled", i < value.length);
    slot.textContent = value[i] || "";
    if (focused && i === value.length) slot.appendChild(html('<span class="lg-otp__caret"></span>'));
  });
  return value;
}
on("input", ".lg-otp__input", (e, input) => {
  const box = input.closest(".lg-otp");
  const before = data(box, "value", "");
  const value = drawOtp(box);
  box.setAttribute("data-lg-value", value);
  if (value.length === $$(".lg-otp__slot", box).length && value !== before) emit(box, "complete", { value });
});
D.addEventListener("focusin", (e) => {
  const input = e.target instanceof Element && e.target.matches(".lg-otp__input") ? e.target : null;
  if (!input) return;
  drawOtp(input.closest(".lg-otp"));
  requestAnimationFrame(() => input.setSelectionRange(input.value.length, input.value.length));
});
D.addEventListener("focusout", (e) => e.target instanceof Element && e.target.matches(".lg-otp__input") && drawOtp(e.target.closest(".lg-otp")));

/* ---------- Rating ---------- */

const paintRating = (set, upTo) => $$(".lg-rating__item", set).forEach((item, i) => flag($(".lg-rating__star", item), "data-on", i + 1 <= upTo));
const ratingOf = (set) => Number($("input:checked", set)?.value || 0);
on("change", "fieldset.lg-rating input", (e, input) => {
  const set = input.closest(".lg-rating");
  paintRating(set, ratingOf(set));
  emit(set, "change", { value: ratingOf(set) });
});
// Pressing the chosen star again clears the rating.
on("click", "fieldset.lg-rating input", (e, input) => {
  const set = input.closest(".lg-rating");
  if (data(set, "value") === input.value) {
    input.checked = false;
    set.removeAttribute("data-lg-value");
    paintRating(set, 0);
    emit(set, "change", { value: 0 });
  } else set.setAttribute("data-lg-value", input.value);
});
setup("fieldset.lg-rating", (set) => ratingOf(set) && set.setAttribute("data-lg-value", String(ratingOf(set))));
D.addEventListener("mouseover", (e) => {
  const item = e.target instanceof Element && e.target.closest("fieldset.lg-rating .lg-rating__item");
  if (item) paintRating(item.closest(".lg-rating"), $$(".lg-rating__item", item.closest(".lg-rating")).indexOf(item) + 1);
});
D.addEventListener("mouseout", (e) => {
  const set = e.target instanceof Element && e.target.closest("fieldset.lg-rating");
  if (set && !(e.relatedTarget instanceof Node && set.contains(e.relatedTarget))) paintRating(set, ratingOf(set));
});

/* ---------- File upload ---------- */

const fileSize = (n) => (n >= 1048576 ? `${(n / 1048576).toFixed(1)} MB` : `${Math.max(1, Math.round(n / 1024))} kB`);
const kept = new WeakMap();

function accepts(input, file) {
  const accept = input.getAttribute("accept");
  if (!accept) return true;
  return accept.split(",").some((raw) => {
    const a = raw.trim().toLowerCase();
    if (a.startsWith(".")) return file.name.toLowerCase().endsWith(a);
    if (a.endsWith("/*")) return file.type.startsWith(a.slice(0, -1));
    return file.type === a;
  });
}

function drawUpload(box, files, problems) {
  const zone = $(".lg-upload__zone", box);
  const input = $(".lg-upload__input", box);
  kept.set(input, files);
  // The list goes back into the input, so the files are sent with the form.
  try {
    const dt = new DataTransfer();
    files.forEach((f) => dt.items.add(f));
    input.files = dt.files;
  } catch {
    /* very old browsers keep the last selection only */
  }
  $(":scope > .lg-upload__errors", box)?.remove();
  $(":scope > .lg-upload__files", box)?.remove();
  flag(zone, "data-invalid", problems.length > 0 || has(zone, "invalid"));
  attr(input, "aria-invalid", problems.length ? "true" : has(zone, "invalid") ? "true" : null);
  if (problems.length) box.appendChild(html(`<ul class="lg-upload__errors" role="alert">${problems.map((p) => `<li>${escapeHtml(p)}</li>`).join("")}</ul>`));
  if (files.length)
    box.appendChild(
      html(
        `<ul class="lg-upload__files">${files
          .map((f) => `<li class="lg-upload__file">${icon("file", 16)}<span class="lg-upload__name">${escapeHtml(f.name)}</span><span class="lg-upload__size">${fileSize(f.size)}</span><button type="button" class="lg-control__btn" aria-label="${escapeHtml(fill(L.removeFile, { name: f.name }))}">${icon("x", 14)}</button></li>`)
          .join("")}</ul>`,
      ),
    );
  emit(box, "change", { files });
}

function addFiles(box, incoming) {
  const input = $(".lg-upload__input", box);
  const maxSize = num(box, "max-size", 0);
  const maxFiles = num(box, "max-files", 0);
  const problems = [];
  const ok = incoming.filter((f) => {
    if (!accepts(input, f)) return problems.push(fill(L.fileTypeNotAllowed, { name: f.name })), false;
    if (maxSize && f.size > maxSize) return problems.push(fill(L.fileTooLarge, { name: f.name, limit: fileSize(maxSize) })), false;
    return true;
  });
  let next = input.multiple ? [...(kept.get(input) || []), ...ok] : ok.slice(0, 1);
  if (maxFiles) next = next.slice(0, maxFiles);
  drawUpload(box, next, problems);
}

setup(".lg-upload__zone[data-invalid]", (zone) => zone.setAttribute("data-lg-invalid", ""));
on("change", ".lg-upload__input", (e, input) => {
  const box = input.closest(".lg-upload");
  const picked = Array.from(input.files || []);
  // Our own write-back of the list fires no event, so this is always a fresh choice.
  addFiles(box, picked);
});
on("dragover", ".lg-upload__zone", (e, zone) => {
  e.preventDefault();
  if (!$(".lg-upload__input", zone).disabled) flag(zone, "data-over", true);
});
on("dragleave", ".lg-upload__zone", (e, zone) => flag(zone, "data-over", false));
on("drop", ".lg-upload__zone", (e, zone) => {
  e.preventDefault();
  flag(zone, "data-over", false);
  if (!$(".lg-upload__input", zone).disabled) addFiles(zone.closest(".lg-upload"), Array.from(e.dataTransfer.files));
});
on("click", ".lg-upload__file > button", (e, btn) => {
  const box = btn.closest(".lg-upload");
  const input = $(".lg-upload__input", box);
  const index = $$(".lg-upload__file", box).indexOf(btn.parentElement);
  drawUpload(box, (kept.get(input) || []).filter((_, i) => i !== index), []);
  input.focus();
});
