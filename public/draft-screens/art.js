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
  for (let step2 = 0; step2 <= box.width / 2; step2 += 4) {
    for (const by of at ? [keep(middle - step2), keep(middle + step2)] : [middle]) {
      const left = box.left + by;
      const right = box.right + by;
      const more = { left: by > first + 1, right: by < last - 1 };
      if (at && step2 > 0 && (at.left < left + (more.left ? fade : 0) || at.right > right - (more.right ? fade : 0)))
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
    const show2 = (chosen) => {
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
      show2(tab);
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
      if (here(next)) show2(next);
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
  const show2 = root.querySelector(
    '[data-slot="artifact-show"]'
  );
  const stage = show2?.querySelector('[data-slot="show-stage"]');
  const slides = [
    ...root.querySelectorAll(
      '[data-slot="artifact-slides"] > [data-slot="slide"]'
    )
  ];
  if (!button || !show2 || !stage || slides.length === 0) return;
  button.hidden = false;
  const count = show2.querySelector('[data-slot="show-count"]');
  const press = (does) => show2.querySelector(`[data-show="${does}"]`);
  let at = 0;
  const turn = (to) => {
    at = to;
    const slide = slides[at].cloneNode(true);
    slide.setAttribute("role", "presentation");
    stage.replaceChildren(slide);
    stage.scrollTop = 0;
    if (count)
      count.textContent = (show2.dataset.said ?? "{n} / {all}").replace("{n}", String(at + 1)).replace("{all}", String(slides.length));
    const [back, next] = [press("back"), press("next")];
    if (back) back.disabled = at === 0;
    if (next) next.disabled = at === slides.length - 1;
    const on = document.activeElement;
    if (!on || !show2.contains(on) || on.matches(":disabled"))
      (next?.disabled ? back : next)?.focus();
  };
  button.addEventListener("click", () => {
    show2.showModal();
    turn(0);
    show2.requestFullscreen?.().catch(() => {
    });
  });
  press("back")?.addEventListener("click", () => turn(Math.max(0, at - 1)));
  press("next")?.addEventListener(
    "click",
    () => turn(Math.min(slides.length - 1, at + 1))
  );
  press("end")?.addEventListener("click", () => show2.close());
  show2.addEventListener("keydown", (e) => {
    if (e.metaKey || e.ctrlKey || e.altKey) return;
    if (e.key === " " && e.target instanceof HTMLButtonElement) return;
    const to = nextSlide(at, slides.length, e.key);
    if (to === null) return;
    e.preventDefault();
    turn(to);
  });
  show2.addEventListener("close", () => {
    if (document.fullscreenElement === show2)
      document.exitFullscreen().catch(() => {
      });
    stage.replaceChildren();
    button.focus();
  });
  show2.addEventListener("fullscreenchange", () => {
    if (document.fullscreenElement !== show2 && show2.open) show2.close();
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

// ../../../tmp/w/gen/js/mzizi-core.ts
function step(core, part, input) {
  return call(core, part, input);
}
function call(core, part, input) {
  const name = new TextEncoder().encode(part);
  const text = new TextEncoder().encode(JSON.stringify(input));
  const len = name.length + text.length;
  const at = core.alloc(len);
  const into = new Uint8Array(core.memory.buffer, at, len);
  into.set(name);
  into.set(text, name.length);
  const out = core.step(at, len, name.length);
  const size = new DataView(core.memory.buffer).getUint32(out, true);
  const answer = JSON.parse(
    new TextDecoder().decode(new Uint8Array(core.memory.buffer, out + 4, size))
  );
  core.done();
  if (answer.error) throw new Error(`${part}: ${answer.error}`);
  return answer;
}
function read(view, path) {
  if (path[0] === "!") return !read(view, path.slice(1));
  return path.split(".").reduce(
    (at, key) => at?.[key],
    view
  );
}
function show(root, view) {
  for (const element of root.querySelectorAll("[data-bind]"))
    for (const pair of element.dataset.bind.split(" ")) {
      const [name, path] = pair.split(":");
      const value = read(view, path);
      if (name === "text") {
        const text = String(value ?? "");
        if (element.textContent !== text) element.textContent = text;
      } else if (name === "checked" && Array.isArray(value))
        element.checked = value.includes(
          element.value
        );
      else if (typeof value === "boolean" && name in element)
        element[name] = value;
      else if (typeof value === "boolean" && !name.includes("-"))
        element.toggleAttribute(name, value);
      else if (name === "value")
        element.value = String(value ?? "");
      else if (value == null) element.removeAttribute(name);
      else element.setAttribute(name, String(value));
    }
}
var loaded = /* @__PURE__ */ new Map();
function load(src) {
  let core = loaded.get(src);
  if (!core) {
    core = fetch(src).then((answer) => {
      if (!answer.ok) throw new Error(`${src}: ${answer.status}`);
      return answer.arrayBuffer();
    }).then((bytes) => WebAssembly.instantiate(bytes)).then(({ instance }) => instance.exports);
    core.catch(() => loaded.delete(src));
    loaded.set(src, core);
  }
  return core;
}
var EVENTS = ["click", "input", "change", "submit"];
function run(root, core) {
  const part = root.dataset.core;
  const props = JSON.parse(root.dataset.coreProps ?? "{}");
  let state;
  let clock;
  let since = 0;
  const act = (action) => {
    if (action) pause();
    const answer = step(core, part, { props, state, action });
    state = answer.state;
    show(root, { ...answer.view, say: answer.say });
    go(answer.view.next);
    return answer;
  };
  const go = (next) => {
    if (typeof next !== "number" || document.hidden || root.matches(":hover, :focus-within"))
      return;
    since = Date.now();
    clock = setTimeout(pause, next, true);
  };
  const pause = (on = false) => {
    if (clock === void 0) return;
    clearTimeout(clock);
    clock = void 0;
    const answer = step(core, part, {
      props,
      state,
      action: { do: "pass", value: String(Date.now() - since) }
    });
    state = answer.state;
    if (!on) return;
    show(root, { ...answer.view, say: answer.say });
    go(answer.view.next);
  };
  const perform = (action) => {
    const held = document.activeElement;
    const answer = act(action);
    stay(root, held);
    return !!answer.event && root.dispatchEvent(
      new CustomEvent(`mzizi:${answer.event}`, {
        bubbles: true,
        cancelable: true,
        detail: answer.state
      })
    );
  };
  if (typeof act().view.next === "number" || root.hasAttribute("data-clock")) {
    for (const type of ["pointerenter", "focusin"])
      root.addEventListener(type, () => pause());
    const on = () => setTimeout(() => clock === void 0 && act());
    for (const type of ["pointerleave", "focusout"])
      root.addEventListener(type, on);
    document.addEventListener(
      "visibilitychange",
      () => document.hidden ? pause() : on()
    );
  }
  root.addEventListener(
    "mzizi:do",
    (event) => act(event.detail)
  );
  for (const element of root.querySelectorAll("[data-live]")) {
    element.hidden = false;
    element.removeAttribute("data-live");
  }
  for (const type of EVENTS)
    root.addEventListener(type, (event) => {
      const from = event.target.closest(
        `[data-on-${type}]`
      );
      if (!from) return;
      const go2 = perform({
        do: from.getAttribute(`data-on-${type}`),
        value: from.value
      });
      if (type === "submit" && !go2) event.preventDefault();
      if (type === "click" && from.type === "submit") event.preventDefault();
    });
  root.addEventListener("keydown", (event) => {
    const { target, key } = event;
    if (event.defaultPrevented || event.altKey || event.ctrlKey || event.metaKey || event.shiftKey)
      return;
    if (target.closest("input, select, textarea, [contenteditable]"))
      return;
    for (const button of root.querySelectorAll("[data-key]"))
      if (button.dataset.key === key && !button.disabled) {
        event.preventDefault();
        perform({ do: button.dataset.onClick });
        return;
      }
  });
  const swipe = root.dataset.onSwipe;
  if (swipe) setupSwipe(root, (by) => perform({ do: swipe, value: by }));
}
function stay(root, held) {
  const away = held && root.contains(held) && held.closest("[inert]");
  if (!away) return;
  for (const beside of away.parentElement.children)
    if (!beside.hasAttribute("inert"))
      return beside.querySelector("a[href], button, input, [tabindex]")?.focus();
}
var DRAG_FROM = 8;
function setupSwipe(root, done) {
  let drag;
  let skipClick = false;
  const end = (counts) => {
    const now = drag;
    drag = void 0;
    if (!now?.moving) return;
    delete root.dataset.dragging;
    now.card.style.removeProperty("transform");
    if (!counts) return;
    const before = now.card.hasAttribute("inert");
    done(Math.round(now.by));
    skipClick = now.onCard || now.card.hasAttribute("inert") !== before;
  };
  root.addEventListener("pointerdown", (event) => {
    skipClick = false;
    const onCard = !!event.target.closest("[data-swipe]");
    if (!event.isPrimary || event.button !== 0 || !onCard && event.pointerType === "mouse")
      return;
    const card = root.querySelector("[data-swipe]:not([inert])");
    if (card)
      drag = { card, from: event.clientX, by: 0, moving: false, onCard };
  });
  root.addEventListener("pointermove", (event) => {
    if (!drag || !event.isPrimary) return;
    if (event.pointerType === "mouse" && event.buttons === 0) return end(false);
    drag.by = event.clientX - drag.from;
    if (!drag.moving) {
      if (Math.abs(drag.by) < DRAG_FROM) return;
      drag.moving = true;
      root.dataset.dragging = "";
      if (drag.onCard) root.setPointerCapture?.(event.pointerId);
    }
    drag.card.style.transform = `translateX(${drag.by}px)`;
  });
  root.addEventListener("pointerup", () => end(true));
  root.addEventListener("pointercancel", () => end(false));
  root.addEventListener("dragstart", (event) => event.preventDefault());
  root.addEventListener(
    "click",
    (event) => {
      if (!skipClick) return;
      skipClick = false;
      event.preventDefault();
      event.stopPropagation();
    },
    true
  );
}
var ready3 = /* @__PURE__ */ new WeakSet();
var quiet = false;
function setupTooltips() {
  if (quiet) return;
  quiet = true;
  document.addEventListener("keydown", (event) => {
    if (event.key !== "Escape") return;
    for (const tip of document.querySelectorAll(
      '[data-slot="tooltip"]'
    ))
      if (tip.matches(":hover, :focus-within")) tip.dataset.quiet = "";
  });
  const back = (event) => {
    const tip = event.target.closest?.(
      "[data-quiet]"
    );
    const to = event.relatedTarget;
    if (tip && !tip.contains(to)) delete tip.dataset.quiet;
  };
  document.addEventListener("pointerout", back);
  document.addEventListener("focusout", back);
}
function setupCore() {
  setupTooltips();
  for (const root of document.querySelectorAll(
    "[data-core][data-core-src]"
  )) {
    if (ready3.has(root)) continue;
    ready3.add(root);
    let started = false;
    const waiting = /* @__PURE__ */ new Set();
    const note = (event) => {
      const field = event.target.closest(
        "[data-on-change]"
      );
      if (field) waiting.add(field);
    };
    const told = [];
    const hear = (event) => {
      told.push(event.detail);
      start();
    };
    const start = () => {
      if (started) return;
      started = true;
      load(root.dataset.coreSrc).then(
        (core) => {
          root.removeEventListener("change", note);
          root.removeEventListener("mzizi:do", hear);
          for (const field of root.querySelectorAll(
            "[data-on-change]"
          ))
            if (field.type === "checkbox" ? field.checked !== field.defaultChecked : field.type === "radio" ? field.checked && !field.defaultChecked : field.value !== field.defaultValue)
              waiting.add(field);
          const held = [...waiting].filter(
            (f) => f.type !== "checkbox" || f.checked !== f.defaultChecked
          ).map((field) => [field, field.value]);
          run(root, core);
          for (const [field, value] of held) {
            if (field.type === "checkbox")
              field.checked = !field.defaultChecked;
            else if (field.type === "radio") field.checked = true;
            else field.value = value;
            field.dispatchEvent(new Event("change", { bubbles: true }));
          }
          for (const detail of told)
            root.dispatchEvent(new CustomEvent("mzizi:do", { detail }));
        },
        () => started = false
      );
    };
    root.addEventListener("change", note);
    root.addEventListener("mzizi:do", hear);
    for (const type of ["pointerdown", "focusin"])
      root.addEventListener(type, start, { passive: true });
    const { saveData } = navigator.connection ?? {};
    if (!saveData) {
      const quiet2 = () => (window.requestIdleCallback ?? setTimeout)(start);
      if (document.readyState === "complete") quiet2();
      else addEventListener("load", quiet2, { once: true });
    }
  }
}

// ../../../tmp/w/gen/js/seating-parts.ts
var ready4 = /* @__PURE__ */ new WeakSet();
function setupSeating() {
  for (const plan of document.querySelectorAll(
    '[data-slot="mzizi-seating-plan"]'
  )) {
    const frame = plan.querySelector(
      '[data-slot="seating-frame"]'
    );
    if (!frame || ready4.has(plan)) continue;
    ready4.add(plan);
    setupKeys(frame);
    setupWhole(plan, frame);
  }
}
function setupKeys(frame) {
  const seats = [
    ...frame.querySelectorAll('input[name="seat"]')
  ];
  if (!seats.length) return;
  const rows = [];
  let last = null;
  for (const seat of seats) {
    const row = seat.closest("tr");
    if (row !== last) rows.push([]);
    rows.at(-1).push(seat);
    last = row;
    seat.tabIndex = -1;
  }
  let here = seats.find((seat) => seat.checked) ?? seats[0];
  here.tabIndex = 0;
  frame.addEventListener("focusin", (event) => {
    const seat = event.target;
    if (seat.name !== "seat") return;
    here.tabIndex = -1;
    here = seat;
    here.tabIndex = 0;
  });
  frame.addEventListener("keydown", (event) => {
    if (event.altKey || event.ctrlKey || event.metaKey || event.shiftKey)
      return;
    const seat = event.target;
    const at = rows.findIndex((row2) => row2.includes(seat));
    if (at < 0) return;
    const row = rows[at];
    const n = row.indexOf(seat);
    const middle = (one) => {
      const { left, width } = one.getBoundingClientRect();
      return left + width / 2;
    };
    const near = (to) => to?.reduce(
      (best, one) => Math.abs(middle(one) - middle(seat)) < Math.abs(middle(best) - middle(seat)) ? one : best
    );
    const moves = {
      ArrowLeft: () => row[n - 1],
      ArrowRight: () => row[n + 1],
      ArrowUp: () => near(rows[at - 1]),
      ArrowDown: () => near(rows[at + 1]),
      Home: () => row[0],
      End: () => row.at(-1)
    };
    const move = moves[event.key];
    if (!move) return;
    event.preventDefault();
    move()?.focus();
  });
}
function setupWhole(plan, frame) {
  const button = plan.querySelector("[data-whole]");
  const across = (to) => {
    frame.scrollLeft = to - frame.clientWidth / 2;
  };
  const middle = () => across(frame.scrollWidth / 2);
  middle();
  if (!button) return;
  const all = () => plan.hasAttribute("data-all");
  const whole = (on) => {
    plan.toggleAttribute("data-all", on);
    button.setAttribute("aria-pressed", String(on));
  };
  const fits = () => {
    if (!all()) button.hidden = frame.scrollWidth <= frame.clientWidth + 1;
  };
  const show2 = (seat) => seat.scrollIntoView?.({ block: "nearest", inline: "center" });
  fits();
  const mine = frame.querySelector("input:checked")?.parentElement;
  if (!button.hidden) {
    if (mine)
      across(
        frame.scrollLeft + mine.getBoundingClientRect().left - frame.getBoundingClientRect().left
      );
    else whole(true);
  }
  if (typeof ResizeObserver === "function")
    new ResizeObserver(fits).observe(frame);
  button.addEventListener("click", () => {
    whole(!all());
    if (!all()) middle();
  });
  frame.addEventListener("focusin", (event) => {
    if (!all()) return;
    whole(false);
    show2(event.target);
  });
  frame.addEventListener("click", (event) => {
    if (!all() || !event.detail) return;
    event.preventDefault();
    const hall = frame.firstElementChild;
    const before = hall.getBoundingClientRect();
    const x = (event.clientX - before.left) / before.width;
    const y = (event.clientY - before.top) / before.height;
    whole(false);
    across(x * frame.scrollWidth);
    const after = hall.getBoundingClientRect();
    window.scrollBy({ top: after.top + y * after.height - event.clientY });
  });
}

// ../../../tmp/w/gen/js/entry.ts
setupTabs();
setupSidePanels();
setupArtifacts();
var q = new URLSearchParams(location.search);
if (!q.has("shut")) document.querySelector("[data-holds=artifact]")?.showPopover();
if (q.has("wide")) document.querySelector('[data-slot="side-panel-wide"]')?.click();
if (q.has("show")) document.querySelector('[data-does="present"]')?.click();
setupCore();
setupSeating();
