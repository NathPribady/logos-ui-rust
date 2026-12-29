// Actions and feedback that the other files do not reach: buttons, copying and sharing, uploads, alerts, progress, avatars.
export default async (page, t) => {
  await t.visit("button");
  const save = t.demo("states").locator("[data-docs-loading]");
  await save.click();
  t.eq(await save.getAttribute("aria-busy"), "true", "a loading button is busy");
  t.ok((await save.innerText()).includes("Save changes"), "and keeps its label");
  t.eq(await save.locator(".lg-spinner").count(), 1, "with a spinner");
  await page.waitForTimeout(1900);
  t.eq(await save.getAttribute("aria-busy"), null, "then it is ready again");
  const link = t.demo("states").locator("a.lg-btn").first();
  t.ok(!!(await link.getAttribute("href")), "a button with an address is a link");

  await t.visit("share");
  await page.context().grantPermissions(["clipboard-read", "clipboard-write"]).catch(() => {});
  const copy = t.demo("copy").locator(".lg-btn").first();
  const before = await copy.innerHTML();
  await copy.click();
  await page.waitForTimeout(200);
  t.ok((await copy.innerHTML()) !== before, "the copy button changes to its confirmation");
  t.ok((await t.demo("copy").locator('[role="status"], [aria-live]').allInnerTexts()).join(" ").includes("Copied"), "and announces Copied");
  await page.waitForTimeout(2300);
  t.eq(await copy.innerHTML(), before, "after two seconds it is itself again");
  const share = t.demo("share").locator(".lg-btn").first();
  await share.click();
  await page.waitForSelector('[role="menu"]:visible');
  const items = await page.locator('[role="menu"]:visible [role="menuitem"]').allInnerTexts();
  t.ok(items.length >= 3 && items.some((i) => /copy link/i.test(i)), `the share menu lists its destinations (${items.map((i) => i.trim()).join(", ")})`);
  await page.keyboard.press("Escape");
  await page.waitForTimeout(250);
  t.eq(await page.evaluate(() => document.activeElement?.textContent?.trim()), (await share.innerText()).trim(), "Escape returns focus to the share button");

  await t.visit("file-upload");
  const zone = t.demo("basic");
  const input = zone.locator('input[type="file"]');
  const file = (name, mimeType, size = 1200) => ({ name, mimeType, buffer: Buffer.alloc(size, 1) });
  await input.setInputFiles([file("harbour.jpg", "image/jpeg"), file("report.pdf", "application/pdf", 4096)]);
  await page.waitForTimeout(150);
  const listed = await zone.locator(".lg-upload__file, .lg-upload__list li").allInnerTexts();
  t.eq(listed.length, 2, "chosen files are listed");
  t.ok(/harbour\.jpg/.test(listed[0]) && /kB|KB|bytes|B/.test(listed[0]), `with their size (${listed[0].replace(/\s+/g, " ").trim()})`);
  await zone.locator('button[aria-label*="harbour.jpg"]').click();
  await page.waitForTimeout(100);
  t.eq(await zone.locator(".lg-upload__file, .lg-upload__list li").count(), 1, "a file can be removed");
  await input.setInputFiles([file("notes.txt", "text/plain")]);
  await page.waitForTimeout(150);
  const alert = await zone.locator('[role="alert"]').allInnerTexts();
  t.ok(alert.join(" ").includes("notes.txt"), `a file of the wrong type is refused by name (${alert.join(" ").replace(/\s+/g, " ").trim().slice(0, 80)})`);

  await t.visit("alert");
  const alerts = t.demo("alerts");
  const count = await alerts.locator(".lg-alert").count();
  await alerts.locator(".lg-alert__close, .lg-alert button[aria-label]").first().click();
  await page.waitForTimeout(250);
  t.eq(await alerts.locator(".lg-alert:visible").count(), count - 1, "an alert can be dismissed");
  const banners = t.demo("banners");
  const shown = await banners.locator(".lg-banner:visible").count();
  await banners.locator(".lg-banner button[aria-label]").first().click();
  await page.waitForTimeout(250);
  t.eq(await banners.locator(".lg-banner:visible").count(), shown - 1, "a banner can be dismissed");

  await t.visit("progress");
  const bars = t.demo("bars");
  const bar = bars.locator('[role="progressbar"][aria-valuenow]').first();
  const was = Number(await bar.getAttribute("aria-valuenow"));
  await bars.locator("[data-docs-advance]").click();
  await page.waitForTimeout(150);
  t.ok(Number(await bar.getAttribute("aria-valuenow")) > was, "LogosUI.setProgress moves a bar and its value");

  await t.visit("badge");
  await page.waitForTimeout(300);
  const avatars = t.demo("avatars").locator(".lg-avatar");
  t.ok((await avatars.count()) >= 3, "avatars are shown");
  const fallbacks = await t.demo("avatars").locator('.lg-avatar[role="img"]').count();
  t.ok(fallbacks >= 1, "an avatar without a picture is an image named after the person");

  await t.visit("pattern-record");
  const record = t.demo("recordpage");
  const play = record.locator(".lg-audio button").first();
  t.ok(/play/i.test((await play.getAttribute("aria-label")) ?? ""), "the audio player starts paused");
  const tabs = record.locator('.lg-cite [role="tab"]');
  await tabs.nth(1).click();
  await page.waitForTimeout(100);
  t.ok((await record.locator(".lg-cite [role=\"tabpanel\"]:visible").innerText()).includes("Audio recording, 1961"), "the citation switches style");

  await t.visit("pattern-dashboard");
  const dash = t.demo("dashboard");
  await page.waitForSelector(".lg-chart__plot svg");
  t.ok((await dash.locator(".lg-chart__plot svg path, .lg-chart__plot svg polyline").count()) >= 2, "the trend is drawn");
  t.eq(await dash.locator(".lg-datatable tbody tr:visible").count(), 5, "the table shows five rows");
  t.ok((await dash.locator(".lg-datatable tbody tr:visible").first().innerText()).includes("1991"), "newest first");
  t.eq(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth), true, "no sideways scroll");
};
