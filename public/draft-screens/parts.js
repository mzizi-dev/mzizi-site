// components/registry/n7-shell/shell-parts.ts
var ready = /* @__PURE__ */ new WeakSet();
function fresh(selector) {
  const found = [...document.querySelectorAll(selector)].filter(
    (part) => !ready.has(part)
  );
  for (const part of found) ready.add(part);
  return found;
}
function nextTab(off2, at, key, { vertical = false, rtl = false } = {}) {
  const on = off2.flatMap((no, i) => no ? [] : [i]);
  if (on.length === 0) return void 0;
  const forward = vertical ? "ArrowDown" : rtl ? "ArrowLeft" : "ArrowRight";
  const back = vertical ? "ArrowUp" : rtl ? "ArrowRight" : "ArrowLeft";
  if (key === "Home") return on[0];
  if (key === "End") return on.at(-1);
  if (key === forward) return on.find((i) => i > at) ?? on[0];
  if (key === back) return on.findLast((i) => i < at) ?? on.at(-1);
  return void 0;
}
var TAB_ROWS = ':is([data-slot="tab-nav"], [data-slot="profile-tab-list"], [data-slot="settings-nav"], [data-slot="tabs-list"])';
var TAB = '[data-slot="tab-nav-item"], [data-slot="profile-tab"], [data-slot="settings-nav-item"], [data-slot="tabs-trigger"]';
var CHOSEN = '[aria-current="page"], [aria-selected="true"]';
var rem = () => Number.parseFloat(getComputedStyle(document.documentElement).fontSize) || 16;
function place(row, tab) {
  const box = row.getBoundingClientRect();
  const pad = getComputedStyle(row);
  const all = [...row.querySelectorAll(TAB)].map(
    (one) => one.getBoundingClientRect()
  );
  const first = Math.min(...all.map((one) => one.left)) - (Number.parseFloat(pad.paddingLeft) || 0) - box.left;
  const last = Math.max(...all.map((one) => one.right)) + (Number.parseFloat(pad.paddingRight) || 0) - box.right;
  if (last - first < 0.5) return { by: 0, missed: 0 };
  const inset = tab ? Number.parseFloat(getComputedStyle(tab).paddingLeft) || 0 : 0;
  const fade = 1.75 * rem();
  const at = tab?.getBoundingClientRect();
  const near = Math.min(Math.max(8, (last - first) * 0.03), (last - first) / 2);
  const keep = (by) => by > last - near ? last : by < first + near ? first : by;
  const middle = keep(
    at ? at.left + at.width / 2 - (box.left + box.width / 2) : first
  );
  if (last - first < 4) return { by: middle, missed: 1 };
  let best = { by: middle, missed: 3 };
  for (let step = 0; step <= box.width / 2; step += 4) {
    for (const by of at ? [keep(middle - step), keep(middle + step)] : [middle]) {
      const left = box.left + by;
      const right = box.right + by;
      const more = { left: by > first + 1, right: by < last - 1 };
      if (at && step > 0 && (at.left < left + (more.left ? fade : 0) || at.right > right - (more.right ? fade : 0)))
        continue;
      const cut = (edge, side) => all.some((one) => {
        const [near2, far] = side === 1 ? [one.left + inset, one.right - inset] : [-one.right + inset, -one.left - inset];
        return near2 < edge * side - fade * 0.75 && far > edge * side - fade * 0.25;
      });
      const missed = Number(more.left && !cut(left, -1)) + Number(more.right && !cut(right, 1));
      if (missed < best.missed) best = { by, missed };
      if (missed === 0) return best;
    }
  }
  return best;
}
function bring(row, tab) {
  row.scrollLeft += place(row, tab).by;
}
var fitted = /* @__PURE__ */ new WeakMap();
function fit(row, again = false) {
  const now = `${row.clientWidth} ${rem()}`;
  if (!again && fitted.get(row) === now) return;
  fitted.set(row, now);
  row.dataset.row = rem() < 28 ? "scroll" : "wrap";
  const chosen = row.querySelector(CHOSEN);
  let best = { room: 0, missed: 3 };
  for (const room of [0, 1, -1, 2, -2, 3, -3, 4, -4, 5, -5, 6, 7, 8]) {
    if (best.missed === 0) break;
    row.style.setProperty("--tab-room", `${room}px`);
    const { missed } = place(row, chosen);
    if (missed < best.missed) best = { room, missed };
  }
  if (best.missed > 0) row.dataset.row = "wrap";
  if (best.room && best.missed === 0)
    row.style.setProperty("--tab-room", `${best.room}px`);
  else row.style.removeProperty("--tab-room");
  bring(row, chosen);
}
var lettering = false;
function setupTabRows() {
  for (const row of fresh(TAB_ROWS)) {
    fit(row);
    if (typeof ResizeObserver !== "undefined")
      new ResizeObserver(() => fit(row)).observe(row);
    row.addEventListener("focusin", (e) => {
      const tab = e.target.closest(TAB);
      if (tab?.matches(":focus-visible")) bring(row, tab);
    });
  }
  if (lettering) return;
  lettering = true;
  document.fonts?.addEventListener("loadingdone", () => {
    for (const row of document.querySelectorAll(TAB_ROWS))
      fit(row, true);
  });
}
var off = (tab) => tab.getAttribute("aria-disabled") === "true";
function setupTabs() {
  setupTabRows();
  for (const root of fresh('[data-slot="tabs"][data-link]')) {
    const list = root.querySelector('[role="tablist"]');
    if (!list) continue;
    const tabs = [...list.querySelectorAll('[role="tab"]')];
    const panel = (tab) => document.getElementById(tab.getAttribute("aria-controls") ?? "");
    const here = (tab) => panel(tab) !== null;
    const show = (chosen) => {
      for (const tab of tabs) {
        const on = tab === chosen;
        tab.setAttribute("aria-selected", String(on));
        tab.dataset.state = on ? "active" : "inactive";
        tab.tabIndex = on ? 0 : -1;
        const its = panel(tab);
        if (its) its.hidden = !on;
      }
      bring(list, chosen);
      const href = chosen.href;
      const param = root.dataset.link;
      if (!href || !param) return;
      const from = new URL(href);
      const to = new URL(location.href);
      to.searchParams.set(param, from.searchParams.get(param) ?? "");
      to.hash = from.hash;
      history.replaceState(history.state, "", to);
    };
    for (const tab of tabs)
      tab.tabIndex = tab.getAttribute("aria-selected") === "true" ? 0 : -1;
    list.addEventListener("click", (e) => {
      const tab = e.target.closest('[role="tab"]');
      if (!tab || e.metaKey || e.ctrlKey || e.shiftKey || e.altKey || off(tab) || !here(tab))
        return;
      e.preventDefault();
      show(tab);
    });
    list.addEventListener("keydown", (e) => {
      const at = tabs.indexOf(e.target);
      if (at < 0 || e.metaKey || e.ctrlKey || e.altKey) return;
      if (e.key === " ") {
        e.preventDefault();
        tabs[at].click();
        return;
      }
      const to = nextTab(
        tabs.map((tab) => off(tab)),
        at,
        e.key,
        {
          vertical: list.getAttribute("aria-orientation") === "vertical",
          rtl: getComputedStyle(list).direction === "rtl"
        }
      );
      if (to === void 0) return;
      e.preventDefault();
      const next = tabs[to];
      next.focus();
      if (here(next)) show(next);
    });
  }
}

// ../../../tmp/w/gen/entry.ts
setupTabs();
