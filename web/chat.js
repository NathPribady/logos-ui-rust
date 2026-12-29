// Conversations: the message list, the composer and its attachments, and the one-question-at-a-time form.
import { $, $$, D, L, W, attr, data, emit, escapeHtml as esc, fill, flag, has, html, icon, num, on, setup } from "./core.js";

const still = () => W.matchMedia("(prefers-reduced-motion: reduce)").matches;

/* ---------- Message list: opens at the newest message and follows new ones while the reader is at the end ---------- */

setup(".lg-chat", (root) => {
  const view = $(".lg-chat__viewport", root);
  const jump = $(".lg-chat__jump", root);
  let atEnd = data(root, "start") !== "top";
  const toEnd = (smooth) => view.scrollTo({ top: view.scrollHeight, behavior: smooth && !still() ? "smooth" : "auto" });
  if (atEnd) toEnd();
  // New or growing content keeps the end in view, but only while the reader is already there.
  if (!has(root, "no-follow")) new ResizeObserver(() => atEnd && toEnd()).observe($(".lg-chat__content", root));
  view.addEventListener("scroll", () => {
    atEnd = view.scrollHeight - view.scrollTop - view.clientHeight < 32;
    flag(jump, "data-visible", !atEnd);
  });
  jump.addEventListener("click", () => toEnd(true));
});

/* ---------- Composer ---------- */

const fieldOf = (form) => $(".lg-compose__input", form);
function syncCompose(form) {
  const field = fieldOf(form);
  // Grow with the text, up to the most rows allowed.
  field.style.height = "auto";
  const style = getComputedStyle(field);
  const line = parseFloat(style.lineHeight) || 21;
  const pad = parseFloat(style.paddingTop) + parseFloat(style.paddingBottom) || 0;
  field.style.height = `${Math.min(field.scrollHeight, line * num(form, "max-rows", 8) + pad)}px`;
  const send = $('.lg-compose__send[type="submit"]', form);
  if (send) send.disabled = field.value.trim() === "" || field.disabled;
}
setup(".lg-compose", syncCompose);
on("input", ".lg-compose__input", (e, field) => syncCompose(field.form));
on("keydown", ".lg-compose__input", (e, field) => {
  if (e.defaultPrevented || e.key !== "Enter" || e.shiftKey || e.isComposing) return;
  // A touch keyboard has no Shift+Enter, so Enter stays a new line there and the button sends.
  if (W.matchMedia("(pointer: coarse)").matches) return;
  e.preventDefault();
  field.form.requestSubmit();
});
on("submit", ".lg-compose", (e, form) => {
  const field = fieldOf(form);
  const value = field.value.trim();
  if (!value || has(form, "busy") || field.disabled) return e.preventDefault();
  // With an address the form posts as usual, unless the page takes the message itself.
  if (emit(form, "submit", { value }, true) && form.hasAttribute("action")) return;
  e.preventDefault();
  field.value = "";
  syncCompose(form);
  field.focus();
});
/** Switches a composer between its send button and its stop button, as `LogosUI.setBusy(form, true)` does. */
export function busy(form, on) {
  attr(form, "data-lg-busy", on ? "" : null);
  $(".lg-compose__send", form).replaceWith(
    html(
      on
        ? `<button type="button" class="lg-btn lg-compose__send" data-variant="secondary" data-size="icon" aria-label="${esc(L.stop)}"><span class="lg-compose__stop"></span></button>`
        : `<button type="submit" class="lg-btn lg-compose__send" data-variant="primary" data-size="icon" aria-label="${esc(L.send)}">${icon("arrowUp", 18)}</button>`,
    ),
  );
  syncCompose(form);
}
on("click", '.lg-compose__send[type="button"]', (e, btn) => emit(btn.closest(".lg-compose"), "stop", null));
// A file that is not sent yet can be taken away again.
on("click", ".lg-attachment__remove", (e, btn) => {
  const tile = btn.closest(".lg-attachment");
  const holder = tile.parentElement;
  if (!emit(tile, "remove", { name: $(".lg-attachment__name", tile).textContent }, true)) return;
  tile.remove();
  if (holder.matches(".lg-compose__attachments") && !holder.children.length) holder.remove();
});

/* ---------- Questionnaire ---------- */

setup(".lg-questionnaire", (form) => {
  const questions = $$(":scope > .lg-questionnaire__question", form);
  const [progress, bar] = [$(".lg-questionnaire__progress > span", form), $(".lg-questionnaire__bar > span", form)];
  const [back, skip, submit] = [$("[data-lg-back]", form), $("[data-lg-skip]", form), $('.lg-questionnaire__actions [type="submit"]', form)];
  const errorId = `${data(form, "id", "lgq")}-error`;
  let at = Math.max(0, questions.findIndex((q) => !q.hidden));
  const answered = (q) => {
    const text = $(":scope > .lg-input", q);
    return text ? text.value.trim() !== "" : !!$("input:checked", q);
  };
  /** Every answer by question id: text, or a list for questions with several answers. */
  const answers = () => {
    const out = {};
    for (const q of questions) {
      const text = $(":scope > .lg-input", q);
      const boxes = $$("input", q);
      if (text) out[text.name] = text.value;
      else if (boxes[0]?.type === "radio") out[boxes[0].name] = boxes.find((b) => b.checked)?.value ?? "";
      else if (boxes[0]) out[boxes[0].name] = boxes.filter((b) => b.checked).map((b) => b.value);
    }
    return out;
  };
  const complain = (on) => {
    const q = questions[at];
    D.getElementById(errorId)?.remove();
    const ids = (q.getAttribute("aria-describedby") || "").split(" ").filter((id) => id && id !== errorId);
    if (on) {
      q.appendChild(html(`<p id="${errorId}" class="lg-questionnaire__error" role="alert">${esc(L.answerRequired)}</p>`));
      ids.push(errorId);
    }
    attr(q, "aria-describedby", ids.join(" ") || null);
    const text = $(":scope > .lg-input", q);
    if (text) attr(text, "aria-invalid", on ? "true" : null);
  };
  const show = (to, focus) => {
    complain(false);
    at = to;
    questions.forEach((q, i) => (q.hidden = i !== at));
    progress.textContent = fill(L.questionOf, { n: at + 1, total: questions.length });
    bar.style.width = `${((at + 1) / questions.length) * 100}%`;
    back.disabled = at === 0;
    if (skip) skip.hidden = !has(questions[at], "optional");
    submit.innerHTML = at === questions.length - 1 ? data(submit, "finish") : esc(data(submit, "next"));
    // Focus the new question so it is read out.
    if (focus) $("legend", questions[at]).focus();
  };
  /** Moves on, or finishes. Returns true when the form itself should now be posted. */
  const next = (skipped) => {
    const q = questions[at];
    if (!skipped && !has(q, "optional") && !answered(q)) return void complain(true);
    if (at < questions.length - 1) return void show(at + 1, true);
    return emit(form, "complete", { answers: answers() }, true) && form.hasAttribute("action");
  };
  form.addEventListener("submit", (e) => next() || e.preventDefault());
  back.addEventListener("click", () => show(at - 1, true));
  skip?.addEventListener("click", () => next(true) && form.submit());
  const tidy = () => {
    complain(false);
    for (const label of $$(".lg-questionnaire__option", questions[at])) flag(label, "data-checked", $("input", label).checked);
  };
  form.addEventListener("change", tidy);
  form.addEventListener("input", tidy);
  // The number keys choose an option.
  if (has(form, "shortcuts"))
    form.addEventListener("keydown", (e) => {
      const option = $$(".lg-questionnaire__option input", questions[at])[Number(e.key) - 1];
      if (!option || e.ctrlKey || e.metaKey || e.altKey || e.target.matches(".lg-input")) return;
      e.preventDefault();
      option.click();
    });
});
