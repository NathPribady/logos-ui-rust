export default async (page, t) => {
  await t.visit("resizable");
  const root = t.demo("sideways").locator(".lg-resizable");
  if ((await page.viewportSize()).width < 640) {
    // Below 640 pixels the panes stack and the divider is gone.
    t.eq(await root.getByRole("separator").count(), 0, "no divider on a narrow screen");
    const [first, second] = await root.locator(".lg-resizable__pane").evaluateAll((panes) => panes.map((p) => p.getBoundingClientRect().toJSON()));
    t.ok(second.top >= first.bottom - 1 && Math.abs(first.left - second.left) < 2, "the panes stack");
  } else {
    const handle = root.getByRole("separator");
    t.eq(await handle.getAttribute("aria-valuenow"), "38", "starts at 38%");
    await handle.focus();
    await page.keyboard.press("ArrowRight");
    t.eq(await handle.getAttribute("aria-valuenow"), "40", "ArrowRight grows the first pane");
    await page.keyboard.press("End");
    t.eq(await handle.getAttribute("aria-valuenow"), "85", "End jumps to the largest size");
    const box = await root.boundingBox();
    const hb = await handle.boundingBox();
    await page.mouse.move(hb.x + hb.width / 2, hb.y + hb.height / 2);
    await page.mouse.down();
    await page.mouse.move(box.x + box.width * 0.5, hb.y + 20, { steps: 4 });
    await page.mouse.up();
    t.eq(await handle.getAttribute("aria-valuenow"), "50", "dragging sets the size");
    await handle.click();
    t.eq(await handle.getAttribute("aria-valuenow"), "60", "a press without dragging moves it by 10%");
    t.eq(await root.locator(".lg-resizable__pane").first().getAttribute("tabindex"), "0", "a pane that scrolls is a tab stop");
  }
  await t.shot("resizable");
  await t.visit("code");
  await t.shot("code");
  await t.visit("icons");
  t.eq(await t.demo("allicons").locator(".icon-grid > div").count(), 56, "all 56 icons listed");
};
