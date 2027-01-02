// ../../../tmp/w/gen/js/app-nav.ts
async function copyFrom(id) {
  const from = document.getElementById(id);
  if (!from) return false;
  const field = from instanceof HTMLInputElement || from instanceof HTMLTextAreaElement ? from : null;
  try {
    await navigator.clipboard.writeText(
      field ? field.value : (from.textContent ?? "").trim()
    );
    return true;
  } catch {
    if (field) {
      field.focus();
      field.select();
    } else {
      window.getSelection()?.selectAllChildren(from);
    }
    return false;
  }
}

// ../../../tmp/w/gen/js/shell-parts.ts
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
function setupSidePanels() {
  for (const panel of fresh('[data-slot="mzizi-side-panel"]')) {
    const heard = new AbortController();
    const { signal } = heard;
    const isSheet = () => panel.offsetWidth >= document.documentElement.clientWidth;
    const isOpen = () => panel.matches(":popover-open");
    const over = '[popover], dialog, [aria-live], [role="dialog"], [role="alertdialog"], [role="menu"], [role="listbox"], [role="status"], [role="alert"]';
    const under = [];
    const hide = (el) => {
      if (!(el instanceof HTMLElement) || el.inert || el.matches(over)) return;
      if (el.querySelector(over)) {
        for (const child of el.children) hide(child);
        return;
      }
      el.inert = true;
      under.push(el);
    };
    const gone = new MutationObserver(() => {
      if (!panel.isConnected) uncover();
    });
    const uncover = () => {
      gone.disconnect();
      for (const el of under.splice(0)) el.inert = false;
    };
    const cover = () => {
      const sheet = isOpen() && isSheet();
      if (sheet === under.length > 0) return;
      uncover();
      if (!sheet) return;
      for (let at = panel; at.parentElement && at !== document.body; at = at.parentElement) {
        for (const beside of at.parentElement.children) if (beside !== at) hide(beside);
      }
      gone.observe(document.documentElement, { childList: true, subtree: true });
    };
    let opener = null;
    panel.addEventListener("beforetoggle", (e) => {
      if (e.newState === "open") opener = document.activeElement;
      else {
        const covered = under.length > 0;
        uncover();
        const at = document.activeElement;
        if ((panel.contains(at) || covered && at === document.body) && opener instanceof HTMLElement) opener.focus();
      }
    });
    panel.addEventListener("toggle", () => {
      cover();
      if (isOpen() && isSheet()) panel.querySelector('[data-slot="side-panel-close"]')?.focus();
    });
    window.addEventListener("resize", cover, { signal });
    const wide = panel.querySelector('[data-slot="side-panel-wide"]');
    if (wide) {
      wide.hidden = false;
      wide.addEventListener("click", () => {
        wide.setAttribute("aria-pressed", String(panel.toggleAttribute("data-wide")));
      });
    }
    document.addEventListener("keydown", (e) => {
      if (!panel.isConnected) return heard.abort();
      if (e.key !== "Escape" || e.defaultPrevented || e.isComposing || !isOpen()) return;
      if (e.target instanceof HTMLInputElement && e.target.type === "search" && e.target.value) return;
      if (document.querySelector("[popover=auto]:popover-open") || document.querySelector("dialog[open]")) return;
      if (isSheet() || panel.contains(document.activeElement)) panel.hidePopover();
    }, { signal });
    document.addEventListener(
      "click",
      (e) => {
        if (!panel.isConnected) return heard.abort();
        if (!isOpen() || !isSheet() || panel.contains(e.target)) return;
        if (e.target.closest(over)) return;
        e.preventDefault();
        e.stopPropagation();
        panel.hidePopover();
      },
      { capture: true, signal }
    );
  }
}

// ../../../tmp/w/gen/js/artifact-parts.ts
var ready2 = /* @__PURE__ */ new WeakSet();
function nextSlide(at, all, key) {
  const to = {
    ArrowRight: at + 1,
    ArrowDown: at + 1,
    PageDown: at + 1,
    " ": at + 1,
    ArrowLeft: at - 1,
    ArrowUp: at - 1,
    PageUp: at - 1,
    Home: 0,
    End: all - 1
  }[key];
  return to === void 0 ? null : Math.max(0, Math.min(all - 1, to));
}
function setupCopy(root) {
  const button = root.querySelector("[data-copies]");
  const said = root.querySelector('[data-slot="artifact-said"]');
  if (!button) return;
  button.hidden = false;
  let clear;
  button.addEventListener("click", async () => {
    const ok = await copyFrom(button.dataset.copies ?? "");
    if (!said) return;
    said.textContent = (ok ? said.dataset.copied : said.dataset.failed) ?? "";
    clearTimeout(clear);
    clear = setTimeout(() => said.textContent = "", 5e3);
  });
}
function setupShow(root) {
  const button = root.querySelector(
    'button[data-does="present"][hidden]'
  );
  const show = root.querySelector(
    '[data-slot="artifact-show"]'
  );
  const stage = show?.querySelector('[data-slot="show-stage"]');
  const slides = [
    ...root.querySelectorAll(
      '[data-slot="artifact-slides"] > [data-slot="slide"]'
    )
  ];
  if (!button || !show || !stage || slides.length === 0) return;
  button.hidden = false;
  const count = show.querySelector('[data-slot="show-count"]');
  const press = (does) => show.querySelector(`[data-show="${does}"]`);
  let at = 0;
  const turn = (to) => {
    at = to;
    const slide = slides[at].cloneNode(true);
    slide.setAttribute("role", "presentation");
    stage.replaceChildren(slide);
    stage.scrollTop = 0;
    if (count)
      count.textContent = (show.dataset.said ?? "{n} / {all}").replace("{n}", String(at + 1)).replace("{all}", String(slides.length));
    const [back, next] = [press("back"), press("next")];
    if (back) back.disabled = at === 0;
    if (next) next.disabled = at === slides.length - 1;
    const on = document.activeElement;
    if (!on || !show.contains(on) || on.matches(":disabled"))
      (next?.disabled ? back : next)?.focus();
  };
  button.addEventListener("click", () => {
    show.showModal();
    turn(0);
    show.requestFullscreen?.().catch(() => {
    });
  });
  press("back")?.addEventListener("click", () => turn(Math.max(0, at - 1)));
  press("next")?.addEventListener(
    "click",
    () => turn(Math.min(slides.length - 1, at + 1))
  );
  press("end")?.addEventListener("click", () => show.close());
  show.addEventListener("keydown", (e) => {
    if (e.metaKey || e.ctrlKey || e.altKey) return;
    if (e.key === " " && e.target instanceof HTMLButtonElement) return;
    const to = nextSlide(at, slides.length, e.key);
    if (to === null) return;
    e.preventDefault();
    turn(to);
  });
  show.addEventListener("close", () => {
    if (document.fullscreenElement === show)
      document.exitFullscreen().catch(() => {
      });
    stage.replaceChildren();
    button.focus();
  });
  show.addEventListener("fullscreenchange", () => {
    if (document.fullscreenElement !== show && show.open) show.close();
  });
}
function setupArtifacts() {
  for (const root of document.querySelectorAll(
    '[data-slot="mzizi-artifact"]'
  )) {
    if (ready2.has(root)) continue;
    ready2.add(root);
    setupCopy(root);
    setupShow(root);
  }
}

// ../../../tmp/w/gen/js/entry.ts
setupTabs();
setupSidePanels();
setupArtifacts();
var q = new URLSearchParams(location.search);
if (!q.has("shut")) document.querySelector("[data-holds=artifact]")?.showPopover();
if (q.has("wide")) document.querySelector('[data-slot="side-panel-wide"]')?.click();
if (q.has("show")) document.querySelector('[data-does="present"]')?.click();
