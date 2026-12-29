// Behaviour of the documentation site only. Everything the components do comes from logos-ui.js.

// "Show code" under each example.
document.addEventListener("click", (e) => {
  const btn = e.target.closest("[data-docs-code]");
  if (!btn) return;
  const code = btn.closest(".docs-example").querySelector(".docs-example__code");
  const open = btn.getAttribute("aria-expanded") !== "true";
  btn.setAttribute("aria-expanded", String(open));
  btn.textContent = open ? "Hide code" : "Show code";
  code.hidden = !open;
});

// Button page: a press shows the loading state for a moment, as a save would.
document.addEventListener("click", (e) => {
  const btn = e.target.closest("[data-docs-loading]");
  if (!btn) return;
  LogosUI.setLoading(btn, true);
  setTimeout(() => LogosUI.setLoading(btn, false), Number(btn.dataset.docsLoading));
});

// Progress page: each press moves the bar on.
document.addEventListener("click", (e) => {
  const btn = e.target.closest("[data-docs-advance]");
  if (!btn) return;
  const bar = btn.closest(".docs-example__preview").querySelector(".lg-progress");
  const now = Number(bar.getAttribute("aria-valuenow") || 0);
  LogosUI.setProgress(bar, now >= 100 ? 0 : Math.min(100, now + 15));
});

// Examples that print what a component reports: <output data-docs-echo="#id"> shows the detail of its lg:change events.
for (const out of document.querySelectorAll("[data-docs-echo]")) {
  const source = document.querySelector(out.dataset.docsEcho);
  const name = out.dataset.docsEvent || "change";
  const show = (detail) => {
    const v = detail && "value" in detail ? detail.value : detail && Object.values(detail)[0];
    out.textContent = v == null || v === "" || (Array.isArray(v) && !v.length) ? out.dataset.docsEmpty || "nothing" : Array.isArray(v) ? v.join(", ") : String(v);
  };
  source?.addEventListener(`lg:${name}`, (e) => show(e.detail));
}

// Table page: the page itself sorts the rows when a column header asks for it.
document.addEventListener("lg:sort", (e) => {
  const th = e.target;
  const table = th.closest("table");
  if (!table || th.closest(".lg-datatable") || !table.closest(".docs-example")) return;
  const { index, next } = e.detail;
  const rows = [...table.tBodies[0].rows];
  const text = (row) => row.cells[index].textContent.trim();
  rows.sort((a, b) => text(a).localeCompare(text(b), "en", { numeric: true }) * (next === "ascending" ? 1 : -1));
  table.tBodies[0].append(...rows);
  for (const head of table.tHead.rows[0].cells) {
    if (!head.hasAttribute("aria-sort")) continue;
    const sort = head === th ? next : "none";
    head.setAttribute("aria-sort", sort);
    const path = sort === "ascending" ? "M12 19V5M5 12l7-7 7 7" : sort === "descending" ? "M12 5v14M19 12l-7 7-7-7" : "m21 16-4 4-4-4M17 20V4M3 8l4-4 4 4M7 4v16";
    head.querySelector("svg path").setAttribute("d", path);
  }
});

// Timeline page: Back and Continue move the stepper, and so do its completed steps.
function moveStepper(stepper, index) {
  const total = stepper.querySelectorAll(".lg-stepper__step").length;
  const step = Math.max(0, Math.min(total - 1, index));
  stepper.dataset.docsStep = String(step);
  LogosUI.setStep(stepper, step);
  const box = stepper.closest(".docs-example__preview");
  box.querySelector('[data-docs-step="-1"]').disabled = step === 0;
  box.querySelector('[data-docs-step="1"]').disabled = step === total - 1;
}
document.addEventListener("click", (e) => {
  const btn = e.target.closest("[data-docs-step]");
  if (!btn || btn.classList.contains("lg-stepper")) return;
  const stepper = btn.closest(".docs-example__preview").querySelector(".lg-stepper");
  moveStepper(stepper, Number(stepper.dataset.docsStep) + Number(btn.dataset.docsStep));
});
document.addEventListener("lg:step", (e) => e.target.closest(".docs-example") && e.target.dataset.docsStep !== undefined && moveStepper(e.target, e.detail.index));

// Inputs page: the search form shows its query; the code field reports the finished code.
document.addEventListener("submit", (e) => {
  if (!e.target.matches("[data-docs-search]")) return;
  e.preventDefault();
  const value = e.target.querySelector("input").value;
  e.target.closest(".docs-example__preview").querySelector("p.lg-text").textContent = value ? `Last search: ${value}` : "Type and press Enter.";
});
document.addEventListener("lg:complete", (e) => {
  const status = e.target.closest(".docs-example__preview")?.querySelector('[role="status"].lg-text');
  if (status) status.textContent = `Code entered: ${e.detail.value}`;
});

// Checkbox page: a parent box that ticks or clears the boxes below it.
document.addEventListener("change", (e) => {
  const box = e.target.closest(".docs-example__preview");
  const parent = box?.querySelector("[data-docs-check-all]");
  if (!parent || e.target.type !== "checkbox") return;
  const children = [...parent.closest("label").nextElementSibling.querySelectorAll("input")];
  if (e.target === parent) children.forEach((c) => (c.checked = parent.checked));
  else if (!children.includes(e.target)) return;
  const on = children.filter((c) => c.checked).length;
  parent.checked = on === children.length;
  parent.indeterminate = on > 0 && on < children.length;
});

// Share page: a copy button whose text is decided at the moment it is pressed.
for (const type of ["pointerdown", "keydown"]) {
  document.addEventListener(type, (e) => e.target.closest?.("[data-docs-now]")?.setAttribute("data-lg-copy", new Date().toISOString()), true);
}

// Rating and combobox pages: print the value a control reports.
document.addEventListener("lg:change", (e) => {
  const note = e.target.closest(".docs-example__preview")?.querySelector(".lg-text");
  if (!note) return;
  if (e.target.matches(".lg-rating")) note.textContent = e.detail.value ? `${e.detail.value} of 5` : "Not rated";
  else if (e.target.matches(".lg-combobox")) note.textContent = `Value: ${e.detail.value ?? "none"}`;
});

// Combobox page: a search answered "by the server". A timer stands in for the request.
let remoteTimer;
document.addEventListener("lg:input", (e) => {
  const box = e.target;
  const source = box.querySelector?.("[data-docs-remote]");
  if (!source) return;
  const text = e.detail.text.trim().toLowerCase();
  clearTimeout(remoteTimer);
  if (!text) return LogosUI.setOptions(box, [], { emptyText: "Start typing a title" });
  LogosUI.setOptions(box, [], { loading: true, emptyText: "No records match" });
  remoteTimer = setTimeout(() => {
    const hits = JSON.parse(source.dataset.docsRemote).filter((r) => r.label.toLowerCase().includes(text));
    LogosUI.setOptions(box, hits, { emptyText: "No records match" });
  }, 400);
});

// Field page: the validated form shows a toast instead of going anywhere.
document.addEventListener("submit", (e) => {
  if (!e.target.matches("[data-docs-form]")) return;
  e.preventDefault();
  LogosUI.toast.success(`Request sent for ${new FormData(e.target).get("name")}`);
});

// Dialog page: a confirmation with work to finish before it closes.
document.addEventListener("lg:confirm", (e) => {
  if (!e.target.closest(".docs-example")) return;
  e.preventDefault();
  const button = e.target.querySelector("[data-lg-confirm]");
  LogosUI.setLoading(button, true);
  setTimeout(() => {
    LogosUI.setLoading(button, false);
    LogosUI.close(e.target);
    LogosUI.toast("Reading list deleted");
  }, 900);
});

// Toast page.
document.addEventListener("click", (e) => {
  const kind = e.target.closest("[data-docs-toast]")?.dataset.docsToast;
  if (kind === "undo") LogosUI.toast({ title: "Record removed from the list", action: { label: "Undo", onClick: () => LogosUI.toast("Restored") } });
  else if (kind === "promise") LogosUI.toast.promise(new Promise((resolve) => setTimeout(resolve, 1800)), { loading: "Preparing your download", success: "Download ready", error: "Could not prepare the download" });
  else if (kind === "dismiss") LogosUI.toast.dismiss();
});

// Command page: show what was chosen; one item switches the theme.
document.addEventListener("lg:select", (e) => {
  const command = e.target.closest(".lg-command");
  if (!command || !command.closest(".docs-example")) return;
  const label = e.detail.label;
  if (label.startsWith("Switch to the")) {
    const next = label.includes("dark") ? "dark" : "light";
    LogosUI.setTheme(next);
    e.target.querySelector(".lg-option__label").textContent = `Switch to the ${next === "dark" ? "light" : "dark"} theme`;
  } else LogosUI.toast(command.closest("[data-lg-layer]") ? `Opening ${label}` : `Chosen: ${label}`);
});

// Tree page: print the chosen row.
document.addEventListener("lg:select", (e) => {
  if (!e.target.matches(".lg-tree")) return;
  const note = e.target.closest(".docs-example__preview")?.querySelector(".lg-text");
  if (note) note.textContent = `Selected: ${e.detail.id}`;
});

// Date picker page: print the chosen date in words.
document.addEventListener("lg:change", (e) => {
  if (!e.target.matches(".lg-datepicker")) return;
  const note = e.target.closest(".docs-example__preview")?.querySelector('[role="status"].lg-text');
  if (note) note.textContent = e.detail.value ? new Intl.DateTimeFormat("en-GB", { weekday: "long", day: "numeric", month: "long", year: "numeric", timeZone: "UTC" }).format(new Date(e.detail.value)) : "No date chosen";
});

// Data table page: a bulk action that reports what it would do.
document.addEventListener("lg:action", (e) => {
  if (e.target.matches(".lg-datatable")) LogosUI.toast(`${e.detail.ids.length} records added to your list`);
});

// Pagination page: nothing to fetch here, so the pagination is simply moved to the page that was asked for.
document.addEventListener("lg:page", (e) => {
  const note = e.target.closest(".docs-example__preview")?.querySelector('[role="status"].lg-text');
  if (e.target.closest(".lg-datatable") || !(note || e.target.closest(".docs-lang"))) return;
  LogosUI.setPage(e.target, e.detail.page);
  if (note) note.textContent = `Page ${e.detail.page} of 24`;
});

// Map page: print what was pressed, and move a map from buttons.
const noteOf = (el) => el.closest(".docs-example__preview")?.querySelector('.lg-text[role="status"], p.lg-text');
document.addEventListener("lg:point", (e) => noteOf(e.target) && (noteOf(e.target).textContent = e.detail.label ?? ""));
document.addEventListener("lg:bubble", (e) => noteOf(e.target) && (noteOf(e.target).textContent = `Chosen: ${e.detail.label.split(":")[0]}`));
document.addEventListener("lg:area", (e) => noteOf(e.target) && (noteOf(e.target).textContent = e.detail.label ?? ""));
document.addEventListener("lg:view", (e) => {
  const box = e.target.closest(".docs-example__preview");
  if (box?.querySelector("[data-docs-fly]")) noteOf(e.target).textContent = `Centre ${e.detail.center[0].toFixed(2)}, ${e.detail.center[1].toFixed(2)} at zoom ${e.detail.zoom.toFixed(1)}`;
});
document.addEventListener("click", async (e) => {
  const btn = e.target.closest("[data-docs-fly], [data-docs-fit]");
  if (!btn) return;
  const map = await LogosUI.map(btn.closest(".docs-example__preview").querySelector(".lg-map"));
  const n = (btn.dataset.docsFly ?? btn.dataset.docsFit).split(",").map(Number);
  if (btn.dataset.docsFly) map.flyTo({ center: n, zoom: 9 });
  else map.fitBounds([[n[0], n[1]], [n[2], n[3]]]);
});

// Region map page: print the chosen country.
document.addEventListener("lg:select", (e) => {
  if (!e.target.matches(".lg-geo") || !noteOf(e.target)) return;
  const region = e.detail.id && e.target.querySelector(`[data-lg-id="${e.detail.id}"]`);
  noteOf(e.target).textContent = region ? `${region.dataset.lgName}: ${region.dataset.lgText ?? "no"} libraries` : "Nothing selected";
});

// Chat page. The messages added here come from <template>s the page wrote, so they are the library's own markup.
const stamp = (box, name) => box.querySelector(`template[data-docs-chat="${name}"]`).content.firstElementChild.cloneNode(true);
let replyTimer;
document.addEventListener("lg:submit", (e) => {
  const form = e.target;
  const box = form.closest(".docs-example__preview");
  const log = box?.querySelector(".lg-chat__content");
  if (!log) {
    // The composer on its own: say what was sent.
    const note = box?.querySelector('[role="status"].lg-text');
    if (note) note.textContent = `Sent: ${e.detail.value}`;
    return;
  }
  const mine = stamp(box, "mine");
  mine.querySelector(".lg-bubble").textContent = e.detail.value;
  const typing = stamp(box, "typing");
  log.append(mine, typing);
  log.parentElement.setAttribute("aria-busy", "true");
  LogosUI.setBusy(form, true);
  const done = (reply) => {
    clearTimeout(replyTimer);
    typing.remove();
    if (reply) log.append(stamp(box, "reply"));
    log.parentElement.removeAttribute("aria-busy");
    LogosUI.setBusy(form, false);
  };
  replyTimer = setTimeout(() => done(true), 1200);
  form.addEventListener("lg:stop", () => done(false), { once: true });
});
document.addEventListener("click", (e) => {
  const attach = e.target.closest("[data-docs-attach]");
  if (!attach) return;
  const box = attach.closest(".docs-example__preview");
  const form = box.querySelector(".lg-compose");
  if ([...form.querySelectorAll(".lg-attachment__name")].some((n) => n.textContent === "letter.pdf")) return;
  let holder = form.querySelector(".lg-compose__attachments");
  if (!holder) form.prepend((holder = Object.assign(document.createElement("div"), { className: "lg-compose__attachments" })));
  holder.append(stamp(box, "file"));
});

// Trace page: a list whose steps finish one by one.
document.addEventListener("click", (e) => {
  const btn = e.target.closest("[data-docs-live-step]");
  if (!btn) return;
  const box = btn.closest(".docs-example__preview");
  const trace = box.querySelector("[data-docs-live]");
  const steps = [...trace.children];
  const at = btn.dataset.docsLiveStep === "reset" ? 0 : Math.min(steps.length, Number(trace.dataset.docsLive) + 1);
  trace.dataset.docsLive = String(at);
  const marks = [...box.querySelector("[data-docs-live-marks]").content.children];
  steps.forEach((step, i) => {
    const mark = marks[i < at ? 0 : i === at ? 1 : 2];
    step.dataset.status = mark.dataset.status;
    step.toggleAttribute("aria-busy", i === at);
    if (i === at) step.setAttribute("aria-busy", "true");
    step.querySelector(".lg-trace__icon").innerHTML = mark.querySelector(".lg-trace__icon").innerHTML;
    step.querySelector(".lg-sr-only").textContent = mark.querySelector(".lg-sr-only").textContent;
  });
  box.querySelector('[data-docs-live-step="next"]').disabled = at >= steps.length;
});

// Questionnaire page: the finished form is replaced by its answers.
document.addEventListener("lg:complete", (e) => {
  const form = e.target;
  const source = form.closest(".docs-example__preview")?.querySelector("[data-docs-result]");
  if (!source) return;
  const result = source.content.firstElementChild.cloneNode(true);
  const { purpose, material, notes } = e.detail.answers;
  const values = [purpose, material.join(", "), notes || "None"];
  result.querySelectorAll("dd").forEach((dd, i) => (dd.textContent = values[i]));
  form.replaceWith(result);
  // Move focus to the result, or keyboard users are left at the top of the page.
  result.focus();
});

// Colours page: measure each swatch against its background, in the theme on screen.
function measureSwatches() {
  const lum = (colour) => {
    const [r = 0, g = 0, b = 0] = (colour.match(/[\d.]+/g) ?? []).slice(0, 3).map((v) => {
      const s = Number(v) / 255;
      return s <= 0.03928 ? s / 12.92 : ((s + 0.055) / 1.055) ** 2.4;
    });
    return 0.2126 * r + 0.7152 * g + 0.0722 * b;
  };
  for (const swatch of document.querySelectorAll(".swatch[data-docs-on]")) {
    const chip = swatch.querySelector(".swatch__chip");
    const probe = Object.assign(document.createElement("span"), { style: `color:var(${swatch.dataset.docsOn})` });
    chip.appendChild(probe);
    const [x, y] = [lum(getComputedStyle(chip).backgroundColor), lum(getComputedStyle(probe).color)];
    probe.remove();
    const ratio = (Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05);
    const note = swatch.querySelector(".swatch__ratio") ?? swatch.appendChild(Object.assign(document.createElement("span"), { className: "swatch__ratio" }));
    note.textContent = `${ratio.toFixed(1)} : 1 on ${swatch.dataset.docsOn.replace("--lg-", "")}`;
  }
}
measureSwatches();
document.addEventListener("lg:theme", () => requestAnimationFrame(measureSwatches));

// Theming page: the control shows the theme in use and changes it.
for (const control of document.querySelectorAll("[data-docs-theme]")) {
  const show = () => control.querySelector(`[data-value="${document.documentElement.dataset.theme || "auto"}"]`)?.click();
  show();
  document.addEventListener("lg:theme", show);
  control.addEventListener("lg:change", (e) => e.detail.value !== document.documentElement.dataset.theme && LogosUI.setTheme(e.detail.value));
}

// Localization page: show the version in the chosen language and hand its labels to the script.
function showLanguage(control, tag) {
  // The labels this site itself was written with step aside: an id can be used once.
  document.querySelectorAll("#lg-locale").forEach((own) => own.removeAttribute("id"));
  for (const version of control.parentElement.querySelectorAll(".docs-lang")) {
    const on = version.lang.startsWith(tag);
    version.hidden = !on;
    version.querySelector("[data-docs-labels]").id = on ? "lg-locale" : "";
  }
  LogosUI.init();
}
for (const control of document.querySelectorAll("[data-docs-language]")) {
  showLanguage(control, control.querySelector('[aria-checked="true"]').dataset.value);
  control.addEventListener("lg:change", (e) => showLanguage(control, e.detail.value));
}

// The working examples that filter the sample archive have a script of their own.
if (document.querySelector("[data-docs-records]")) import("./archive.js");
