"use strict";

const $ = (s) => document.querySelector(s);
const state = { config: null, platform: "macos", version: "", keys: [], status: {}, apps: [] };
let tab = "buttons";
let profile = -1; // -1 = global, otherwise index into config.profiles
let capture = null; // callback waiting for a captured input
let saveTimer = 0;

/* ---------- translation: Vietnamese source strings, English lookup ---------- */

const EN = {
  "Nút chuột": "Buttons", "Phím & Remote": "Keys & Remotes", "Cuộn": "Scrolling", "Con trỏ": "Pointer", "Cài đặt": "Settings",
  "Gán hành động cho mọi nút, thao tác giữ, kéo và lăn.": "Map any button, hold, drag or scroll gesture.",
  "Bàn phím, remote Bluetooth, bút trình chiếu, phím media.": "Keyboards, Bluetooth remotes, presenters, media keys.",
  "Mượt, đảo chiều, tăng tốc. Trackpad được giữ nguyên.": "Smooth, reverse, accelerate. Trackpads are left alone.",
  "Tốc độ và gia tốc con trỏ.": "Pointer speed and acceleration.",
  "Khởi động, sao lưu, nhập cấu hình.": "Startup, backup, import.",
  "Đang bật": "Enabled", "Đang tắt": "Paused", "Toàn hệ thống": "All apps", "＋ App": "＋ App", "Xoá app này": "Remove app",
  "＋ Bấm nút cần gán": "＋ Press a button to map", "＋ Bấm phím cần gán": "＋ Press a key to map",
  "Chưa có nút nào được gán. Bấm vào chuột bên trái hoặc nút phía trên.": "No buttons mapped yet. Click the mouse picture or the button above.",
  "Chưa có phím nào được gán.": "No keys mapped yet.",
  "Mẫu bút trình chiếu": "Presenter preset", "Mẫu remote media": "Media remote preset",
  "Nhấp": "Click", "Nhấn giữ": "Long press", "Kéo lên": "Drag up", "Kéo xuống": "Drag down", "Kéo trái": "Drag left", "Kéo phải": "Drag right",
  "Giữ + lăn lên": "Hold + scroll up", "Giữ + lăn xuống": "Hold + scroll down", "Kéo để cuộn": "Drag to scroll",
  "Trái": "Left", "Phải": "Right", "Giữa": "Middle", "Lùi": "Back", "Tiến": "Forward", "Nút": "Button",
  "Cuộn trang theo chuyển động chuột": "Scrolls the page as you move",
  "Phổ biến": "Common", "Chuột": "Mouse", "Hệ thống": "System", "Media": "Media", "Trình chiếu": "Presentation", "Khác": "Other",
  "Sao chép": "Copy", "Dán": "Paste", "Cắt": "Cut", "Hoàn tác": "Undo", "Làm lại": "Redo", "Đóng tab": "Close tab", "Tab mới": "New tab", "Mở lại tab": "Reopen tab",
  "Nhấp chuột giữa": "Middle click", "Nhấp chuột trái": "Left click", "Nhấp chuột phải": "Right click", "Nhấp đúp": "Double click", "Nút Lùi": "Back button", "Nút Tiến": "Forward button",
  "Quay lại trang": "Navigate back", "Trang kế": "Navigate forward", "Phóng to": "Zoom in", "Thu nhỏ": "Zoom out", "Cuộn trái": "Scroll left", "Cuộn phải": "Scroll right",
  "Mission Control": "Mission Control", "Cửa sổ của app": "App windows", "Hiện desktop": "Show desktop", "Launchpad / Start": "Launchpad / Start",
  "Desktop bên trái": "Desktop to the left", "Desktop bên phải": "Desktop to the right", "Chuyển app": "Switch app", "Khoá màn hình": "Lock screen", "Ngủ": "Sleep",
  "Chụp màn hình": "Screenshot", "Chụp một vùng": "Screenshot area", "Tra từ / Tìm kiếm": "Look up / Search",
  "Phát / Dừng": "Play / Pause", "Bài kế": "Next track", "Bài trước": "Previous track", "Tăng âm lượng": "Volume up", "Giảm âm lượng": "Volume down", "Tắt tiếng": "Mute",
  "Slide kế": "Next slide", "Slide trước": "Previous slide", "Màn hình đen": "Black screen", "Thoát trình chiếu": "End show",
  "Phím tắt tuỳ chọn…": "Custom shortcut…", "Mở app / file / URL…": "Open app / file / URL…", "Vô hiệu hoá": "Disable", "Phím": "Keys",
  "Tên app, đường dẫn hoặc https://…": "App name, path or https://…",
  "Cuộn mượt": "Smooth scrolling", "Lướt êm thay vì nhảy từng nấc.": "Glide instead of jumping notch by notch.",
  "Quãng cuộn mỗi nấc": "Distance per notch", "Độ lướt": "Glide length", "Tăng tốc khi lăn nhanh": "Acceleration on fast flicks",
  "Đảo chiều dọc": "Reverse vertical", "Đảo chiều ngang": "Reverse horizontal", "Chỉ áp dụng cho chuột, không đổi trackpad.": "Mouse wheels only, not trackpads.",
  "Shift + lăn = cuộn ngang": "Shift + wheel scrolls sideways", "Ctrl + lăn = thu phóng": "Ctrl + wheel zooms", "⌘/Win + lăn = cuộn nhanh": "⌘/Win + wheel scrolls fast", "Hệ số cuộn nhanh": "Fast scroll multiplier",
  "Dùng cài đặt cuộn riêng cho app này": "Use separate scroll settings for this app",
  "Kéo để cuộn (Pan)": "Drag to scroll (pan)", "Tốc độ kéo": "Pan speed", "Đảo chiều kéo": "Invert pan", "Quán tính khi thả": "Momentum on release",
  "TiMouse điều chỉnh con trỏ": "Let TiMouse control the pointer", "Tắt mục này để giữ nguyên cài đặt của hệ điều hành.": "Leave off to keep your system settings.",
  "Gia tốc con trỏ": "Pointer acceleration", "Tốc độ": "Speed", "Trên macOS, tốc độ chỉ chỉnh được khi bật gia tốc.": "On macOS, speed applies only with acceleration on.",
  "Mở cùng máy tính": "Start at login", "Chạy ngầm ở thanh menu / khay hệ thống.": "Runs quietly in the menu bar / system tray.", "Thời gian nhấn giữ": "Long press delay", "Ngưỡng nhận kéo": "Drag threshold", "Ngôn ngữ": "Language",
  "Nhập cấu hình": "Import settings", "File BetterMouse (.plist) hoặc TiMouse (.json). Nút và phím hiện tại sẽ được thay.": "BetterMouse (.plist) or TiMouse (.json). Current mappings are replaced.",
  "Chọn file…": "Choose file…", "Xuất cấu hình": "Export settings", "Lưu vào thư mục Downloads.": "Saved to your Downloads folder.", "Xuất": "Export",
  "Phím tắt khẩn cấp": "Emergency shortcut", "Bật/tắt TiMouse bất cứ lúc nào.": "Pauses or resumes TiMouse at any time.", "Mã nguồn": "Source code", "Phiên bản": "Version",
  "TiMouse cần quyền Trợ năng (Accessibility) để hoạt động.": "TiMouse needs the Accessibility permission to work.", "Cấp quyền": "Grant access",
  "Đang chạy cùng lúc, dễ xung đột:": "Also running and likely to conflict:", "Hãy thoát app đó.": "Please quit it.",
  "Nhấn nút chuột hoặc phím bất kỳ": "Press any mouse button or key", "Esc để huỷ. Chuột trái thường không gán được.": "Esc cancels. A plain left click can't be mapped.",
  "Huỷ": "Cancel", "Gạt trái": "Tilt left", "Gạt phải": "Tilt right", "Lăn lên": "Wheel up", "Lăn xuống": "Wheel down", "Tác giả": "Credit", "Hoặc chọn tay:": "Or pick one:", "Chọn app đang chạy": "Pick a running app", "Đang tải…": "Loading…", "Đã nhập cấu hình": "Settings imported", "Xong": "Done", "Xoá": "Remove",
};
const t = (s) => (state.config?.language === "en" && EN[s]) || s;

/* ---------- tiny DOM helper ---------- */

function h(tag, attrs = {}, ...children) {
  const el = document.createElement(tag);
  for (const [k, v] of Object.entries(attrs)) {
    if (k.startsWith("on")) el.addEventListener(k.slice(2), v);
    else if (k === "class") el.className = v;
    else if (k in el && k !== "list") el[k] = v;
    else el.setAttribute(k, v);
  }
  el.append(...children.flat().filter((c) => c !== null && c !== false && c !== undefined));
  return el;
}

/* ---------- native bridge ---------- */

const send = (cmd, data = {}) => window.ipc?.postMessage(JSON.stringify({ cmd, ...data }));

function save() {
  clearTimeout(saveTimer);
  saveTimer = setTimeout(() => send("save", { config: state.config }), 150);
}
function changed() { save(); render(); }

window.native = (m) => {
  if (m.type === "state") {
    Object.assign(state, { config: m.config, platform: m.platform, version: m.version, keys: m.keys });
    if (profile >= state.config.profiles.length) profile = -1;
    render();
  } else if (m.type === "status") {
    state.status = m;
    renderBanners();
  } else if (m.type === "captured") {
    const done = capture;
    closeModal();
    if (done && !(m.key === "Escape" && !Object.values(m.mods).some(Boolean))) done(m);
  } else if (m.type === "apps") {
    state.apps = m.apps;
    if (!$("#modal").hidden && $("#apps")) fillApps();
  } else if (m.type === "toast") {
    toast(m.text);
  } else if (m.type === "imported") {
    profile = -1;
    openModal(h("h3", {}, t("Đã nhập cấu hình")),
      h("ul", {}, m.notes.map((n) => h("li", {}, n))),
      h("div", { class: "btns" }, h("button", { class: "btn primary", onclick: closeModal }, t("Xong"))));
  }
};

/* ---------- names ---------- */

const mac = () => state.platform === "macos";
const MOD_KEYS = ["ctrl", "alt", "shift", "cmd"];
const modLabel = (m) => (mac() ? { ctrl: "⌃", alt: "⌥", shift: "⇧", cmd: "⌘" } : { ctrl: "Ctrl", alt: "Alt", shift: "Shift", cmd: "Win" })[m];
const NO_MODS = { cmd: false, ctrl: false, alt: false, shift: false };
const mods = (...on) => ({ ...NO_MODS, ...Object.fromEntries(on.map((k) => [k, true])) });
const WHEEL = { WheelLeft: "Gạt trái", WheelRight: "Gạt phải", WheelUp: "Lăn lên", WheelDown: "Lăn xuống" };
const keyName = (key) => (WHEEL[key] ? t(WHEEL[key]) : key);
const comboText = (key, m) => {
  key = keyName(key);
  const parts = MOD_KEYS.filter((k) => m?.[k]).map(modLabel);
  return mac() ? parts.join("") + key : [...parts, key].join("+");
};
const buttonName = (b) => ({ 0: t("Trái"), 1: t("Phải"), 2: t("Giữa"), 3: t("Lùi"), 4: t("Tiến") })[b] ?? `${t("Nút")} ${b + 1}`;
const TRIGGERS = [["click", "Nhấp"], ["hold", "Nhấn giữ"], ["drag_up", "Kéo lên"], ["drag_down", "Kéo xuống"], ["drag_left", "Kéo trái"],
  ["drag_right", "Kéo phải"], ["scroll_up", "Giữ + lăn lên"], ["scroll_down", "Giữ + lăn xuống"], ["drag_scroll", "Kéo để cuộn"]];

/* ---------- actions ---------- */

const keys = (key, ...m) => ({ type: "keys", key, mods: mods(...m) });
const click = (button, clicks = 1) => ({ type: "mouse", button, clicks, mods: NO_MODS });
const sys = (id) => ({ type: "system", id });

function actionGroups() {
  const main = mac() ? "cmd" : "ctrl";
  return [
    ["Phổ biến", [["Sao chép", keys("C", main)], ["Dán", keys("V", main)], ["Cắt", keys("X", main)], ["Hoàn tác", keys("Z", main)],
      ["Làm lại", keys("Z", main, "shift")], ["Tab mới", keys("T", main)], ["Đóng tab", keys("W", main)], ["Mở lại tab", keys("T", main, "shift")],
      ["Quay lại trang", sys("back")], ["Trang kế", sys("forward")], ["Phóng to", sys("zoom_in")], ["Thu nhỏ", sys("zoom_out")]]],
    ["Chuột", [["Nhấp chuột trái", click(0)], ["Nhấp chuột phải", click(1)], ["Nhấp chuột giữa", click(2)], ["Nhấp đúp", click(0, 2)],
      ["Nút Lùi", click(3)], ["Nút Tiến", click(4)], ["Cuộn trái", sys("scroll_left")], ["Cuộn phải", sys("scroll_right")]]],
    ["Hệ thống", [["Mission Control", sys("mission_control")], ["Cửa sổ của app", sys("app_expose")], ["Hiện desktop", sys("show_desktop")],
      ["Launchpad / Start", sys("launchpad")], ["Desktop bên trái", sys("space_left")], ["Desktop bên phải", sys("space_right")],
      ["Chuyển app", sys("app_switch")], ["Chụp màn hình", sys("screenshot")], ["Chụp một vùng", sys("screenshot_area")],
      ["Tra từ / Tìm kiếm", sys("look_up")], ["Khoá màn hình", sys("lock_screen")], ["Ngủ", sys("sleep")]]],
    ["Media", [["Phát / Dừng", keys("MediaPlayPause")], ["Bài kế", keys("MediaNext")], ["Bài trước", keys("MediaPrev")],
      ["Tăng âm lượng", keys("VolumeUp")], ["Giảm âm lượng", keys("VolumeDown")], ["Tắt tiếng", keys("Mute")]]],
    ["Trình chiếu", [["Slide kế", keys("Right")], ["Slide trước", keys("Left")], ["Màn hình đen", keys("B")], ["Thoát trình chiếu", keys("Escape")]]],
  ];
}

/* Compare actions regardless of property order. */
const canon = (v) => JSON.stringify(v, (_, x) => (x && typeof x === "object" && !Array.isArray(x)
  ? Object.fromEntries(Object.entries(x).sort()) : x));

function actionPicker(rule) {
  const groups = actionGroups();
  const flat = groups.flatMap((g) => g[1]);
  const a = rule.action;
  const current = flat.findIndex((p) => canon(p[1]) === canon(a));
  const select = h("select", { "aria-label": "action" });
  if (current < 0 && a.type === "keys") select.append(h("option", { value: "same", selected: true }, `${t("Phím")}: ${comboText(a.key, a.mods)}`));
  if (current < 0 && a.type === "mouse") select.append(h("option", { value: "same", selected: true },
    comboText(`${t("Chuột")} ${buttonName(a.button)}${a.clicks > 1 ? " ×" + a.clicks : ""}`, a.mods)));
  if (current < 0 && a.type === "system") select.append(h("option", { value: "same", selected: true }, a.id));
  let i = 0;
  for (const [label, items] of groups) {
    select.append(h("optgroup", { label: t(label) }, items.map(([name]) => {
      const n = i++;
      return h("option", { value: String(n), selected: n === current }, t(name));
    })));
  }
  select.append(h("optgroup", { label: t("Khác") },
    h("option", { value: "custom" }, t("Phím tắt tuỳ chọn…")),
    h("option", { value: "open", selected: a.type === "open" }, t("Mở app / file / URL…")),
    h("option", { value: "disabled", selected: a.type === "disabled" }, t("Vô hiệu hoá"))));
  select.addEventListener("change", () => {
    const v = select.value;
    if (v === "custom") {
      render();
      startCapture((m) => {
        rule.action = m.key ? { type: "keys", key: m.key, mods: m.mods } : { ...click(m.button), mods: m.mods };
        changed();
      });
    } else {
      if (v === "open") rule.action = { type: "open", target: "" };
      else if (v === "disabled") rule.action = { type: "disabled" };
      else if (v !== "same") rule.action = structuredClone(flat[Number(v)][1]);
      changed();
    }
  });
  return [select, a.type === "open" && h("input", {
    type: "text", value: a.target, placeholder: t("Tên app, đường dẫn hoặc https://…"), spellcheck: false,
    oninput: (e) => { rule.action.target = e.target.value; save(); },
  })];
}

/* ---------- capture and modal ---------- */

function openModal(...content) {
  $("#modal").replaceChildren(h("div", { class: "dialog", role: "dialog" }, content));
  $("#modal").hidden = false;
}
/* The native hook records from anywhere; the window records as well, so mapping
   works before the permission is granted. The hook swallows what it takes. */
const DOM_BUTTON = { 1: 2, 2: 1, 3: 3, 4: 4 };
const DOM_KEYS = { ArrowLeft: "Left", ArrowRight: "Right", ArrowUp: "Up", ArrowDown: "Down", BracketLeft: "LeftBracket", BracketRight: "RightBracket", Backquote: "Grave", NumpadEnter: "Enter" };
function domKey(code) {
  if (/^(Key|Digit)/.test(code)) return code.replace(/^(Key|Digit)/, "");
  if (/^Numpad\d$/.test(code)) return "Num" + code.slice(6);
  if (/^(Shift|Control|Alt|Meta|CapsLock)/.test(code)) return null;
  return DOM_KEYS[code] || (state.keys.includes(code) ? code : null);
}
function record(e) {
  if (!capture) return;
  const m = { cmd: e.metaKey, ctrl: e.ctrlKey, alt: e.altKey, shift: e.shiftKey };
  const got = e.type === "keydown" ? { key: domKey(e.code), button: null, mods: m }
    : { key: null, button: DOM_BUTTON[e.button], mods: m };
  if (got.key === null && got.button === undefined) return;
  if (e.type === "keydown" && got.key === null) return;
  e.preventDefault();
  e.stopPropagation();
  window.native({ type: "captured", ...got });
}
for (const type of ["keydown", "mousedown"]) document.addEventListener(type, record, true);
for (const type of ["mouseup", "auxclick"]) document.addEventListener(type, (e) => { if (e.button > 0) e.preventDefault(); }, true);

function closeModal() {
  if (capture) send("capture", { on: false });
  capture = null;
  $("#modal").hidden = true;
}
function startCapture(done) {
  capture = done;
  send("capture", { on: true });
  const manual = (b) => () => { const cb = capture; closeModal(); cb({ button: b, key: null, mods: { ...NO_MODS } }); };
  openModal(
    h("div", { class: "pulse" }),
    h("h3", {}, t("Nhấn nút chuột hoặc phím bất kỳ")),
    h("p", { class: "muted" }, t("Esc để huỷ. Chuột trái thường không gán được.")),
    h("p", { class: "muted", style: "margin-top:14px" }, t("Hoặc chọn tay:")),
    h("div", { class: "btns" }, [1, 2, 3, 4, 5].map((b) => h("button", { class: "btn", onclick: manual(b) }, buttonName(b)))),
    h("div", { class: "btns" }, h("button", { class: "btn ghost", onclick: closeModal }, t("Huỷ"))),
  );
}
function toast(text) {
  const el = $("#toast");
  el.textContent = text;
  el.hidden = false;
  clearTimeout(el.timer);
  el.timer = setTimeout(() => (el.hidden = true), 3500);
}

/* ---------- pages ---------- */

const current = () => (profile < 0 ? state.config.global : state.config.profiles[profile]);

function addCaptured(m) {
  if (m.key) {
    let rule = current().keys.find((r) => r.key === m.key && canon(r.mods) === canon(m.mods));
    if (!rule) current().keys.push((rule = { key: m.key, mods: m.mods, action: { type: "disabled" } }));
    // Until an action is chosen, keep the key doing what it already does.
    if (rule.action.type === "disabled") rule.action = { type: "keys", key: m.key, mods: m.mods };
    tab = "keys";
  } else {
    addButton(m.button, m.mods);
    tab = "buttons";
  }
  changed();
}

function addButton(button, m = { ...NO_MODS }) {
  const used = current().buttons.filter((r) => r.button === button && canon(r.mods) === canon(m)).map((r) => r.trigger);
  const trigger = ["click", "hold", "drag_up", "drag_down", "drag_left", "drag_right", "scroll_up", "scroll_down"].find((x) => !used.includes(x));
  if (!trigger) return;
  // Start by doing what the button already does, so recording changes nothing by itself.
  const action = click(button);
  current().buttons.push({ button, mods: m, trigger, action });
}

function modToggles(rule) {
  return h("div", { class: "mods" }, MOD_KEYS.map((k) => h("button", {
    class: rule.mods[k] ? "on" : "", "aria-pressed": String(!!rule.mods[k]),
    onclick: () => { rule.mods[k] = !rule.mods[k]; changed(); },
  }, modLabel(k))));
}

const remove = (list, i) => h("button", { class: "btn ghost", title: t("Xoá"), "aria-label": t("Xoá"), onclick: () => { list.splice(i, 1); changed(); } }, "✕");

function mouseArt() {
  const used = new Set(current().buttons.map((r) => r.button));
  const NS = "http://www.w3.org/2000/svg";
  const el = (tag, attrs) => {
    const e = document.createElementNS(NS, tag);
    Object.entries(attrs).forEach(([k, v]) => e.setAttribute(k, v));
    return e;
  };
  const svg = el("svg", { viewBox: "0 0 120 190" });
  svg.append(el("rect", { class: "body", x: 14, y: 6, width: 92, height: 178, rx: 46 }));
  const parts = [
    [1, "path", { d: "M66 12 C88 16 100 34 100 58 L100 76 L66 76 Z" }],
    [2, "rect", { x: 52, y: 26, width: 16, height: 36, rx: 8 }],
    [4, "rect", { x: 6, y: 78, width: 16, height: 30, rx: 7 }],
    [3, "rect", { x: 6, y: 114, width: 16, height: 30, rx: 7 }],
  ];
  svg.append(el("path", { d: "M54 12 C32 16 20 34 20 58 L20 76 L54 76 L54 66 C46 62 46 26 54 22 Z", fill: "none", stroke: "currentColor", opacity: ".25" }));
  for (const [button, tag, attrs] of parts) {
    const p = el(tag, { ...attrs, class: "part" + (used.has(button) ? " used" : "") });
    const title = el("title", {});
    title.textContent = buttonName(button);
    p.append(title);
    p.addEventListener("click", () => { addButton(button); changed(); });
    svg.append(p);
  }
  return svg;
}

function buttonsPage() {
  const list = current().buttons;
  const rows = list.map((rule, i) => h("div", { class: "rule" },
    h("div", { class: "from" },
      h("div", { class: "line" }, h("span", { class: "chip" }, buttonName(rule.button)), modToggles(rule)),
      h("select", { "aria-label": "trigger", onchange: (e) => {
        rule.trigger = e.target.value;
        if (rule.trigger === "drag_scroll") rule.action = { type: "disabled" };
        else if (rule.action.type === "disabled") rule.action = sys("mission_control");
        changed();
      } }, TRIGGERS.map(([v, n]) => h("option", { value: v, selected: v === rule.trigger }, t(n))))),
    h("div", { class: "arrow" }, "→"),
    h("div", { class: "to" }, rule.trigger === "drag_scroll" ? h("span", { class: "muted" }, t("Cuộn trang theo chuyển động chuột")) : actionPicker(rule)),
    remove(list, i)));
  return [
    h("div", { class: "toolbar" }, h("button", { class: "btn primary", onclick: () => startCapture(addCaptured) }, t("＋ Bấm nút cần gán"))),
    h("div", { class: "split" },
      h("div", { class: "card mouse" }, mouseArt()),
      h("div", { class: "card" }, rows.length ? rows : h("div", { class: "empty" }, t("Chưa có nút nào được gán. Bấm vào chuột bên trái hoặc nút phía trên.")))),
  ];
}

function preset(pairs) {
  for (const [key, action] of pairs) {
    const list = current().keys;
    if (!list.some((r) => r.key === key && canon(r.mods) === canon(NO_MODS))) list.push({ key, mods: { ...NO_MODS }, action });
  }
  changed();
}

function keysPage() {
  const list = current().keys;
  const rows = list.map((rule, i) => h("div", { class: "rule" },
    h("div", { class: "from" },
      h("div", { class: "line" }, h("button", { class: "chip", onclick: () => startCapture((m) => {
        if (!m.key) return addCaptured(m);
        Object.assign(rule, { key: m.key, mods: m.mods });
        changed();
      }) }, keyName(rule.key))),
      modToggles(rule)),
    h("div", { class: "arrow" }, "→"),
    h("div", { class: "to" }, actionPicker(rule)),
    remove(list, i)));
  return [
    h("div", { class: "toolbar" },
      h("button", { class: "btn primary", onclick: () => startCapture(addCaptured) }, t("＋ Bấm phím cần gán")),
      h("button", { class: "btn", onclick: () => preset([["PageDown", keys("Right")], ["PageUp", keys("Left")]]) }, t("Mẫu bút trình chiếu")),
      h("button", { class: "btn", onclick: () => preset([["MediaNext", keys("Right")], ["MediaPrev", keys("Left")], ["MediaPlayPause", keys("Space")]]) }, t("Mẫu remote media"))),
    h("div", { class: "card" }, rows.length ? rows : h("div", { class: "empty" }, t("Chưa có phím nào được gán."))),
  ];
}

function row(label, hint, control) {
  return h("div", { class: "row" }, h("div", {}, h("h3", {}, t(label)), hint && h("p", { class: "muted" }, t(hint))), control);
}
const toggle = (obj, key, label, hint, after) => row(label, hint,
  h("input", { type: "checkbox", class: "switch", checked: obj[key], "aria-label": t(label), onchange: (e) => { obj[key] = e.target.checked; after ? after() : changed(); } }));
function slider(obj, key, label, hint, min, max, step, format) {
  const out = h("output", {}, format(obj[key]));
  return row(label, hint, h("div", { class: "slider" },
    h("input", { type: "range", min, max, step, value: obj[key], "aria-label": t(label), oninput: (e) => { obj[key] = Number(e.target.value); out.textContent = format(obj[key]); save(); } }),
    out));
}

function scrollPage() {
  const c = state.config;
  const out = [];
  let s = c.scroll;
  if (profile >= 0) {
    const p = current();
    out.push(h("div", { class: "card" }, row("Dùng cài đặt cuộn riêng cho app này", null, h("input", {
      type: "checkbox", class: "switch", checked: !!p.scroll,
      onchange: (e) => { p.scroll = e.target.checked ? structuredClone(c.scroll) : null; changed(); },
    }))));
    if (!p.scroll) return out;
    s = p.scroll;
  }
  out.push(h("div", { class: "card" },
    toggle(s, "smooth", "Cuộn mượt", "Lướt êm thay vì nhảy từng nấc."),
    s.smooth && [
      slider(s, "step", "Quãng cuộn mỗi nấc", null, 20, 160, 5, (v) => `${v} px`),
      slider(s, "duration_ms", "Độ lướt", null, 80, 800, 20, (v) => `${v} ms`),
      slider(s, "acceleration", "Tăng tốc khi lăn nhanh", null, 0, 1, 0.05, (v) => `${Math.round(v * 100)}%`),
    ]));
  out.push(h("div", { class: "card" },
    toggle(s, "reverse_vertical", "Đảo chiều dọc", "Chỉ áp dụng cho chuột, không đổi trackpad."),
    toggle(s, "reverse_horizontal", "Đảo chiều ngang"),
    toggle(s, "shift_horizontal", "Shift + lăn = cuộn ngang"),
    toggle(s, "ctrl_zoom", "Ctrl + lăn = thu phóng"),
    toggle(s, "cmd_fast", "⌘/Win + lăn = cuộn nhanh"),
    s.cmd_fast && slider(s, "fast_multiplier", "Hệ số cuộn nhanh", null, 1.5, 8, 0.1, (v) => `×${v.toFixed(1)}`)));
  if (profile < 0) {
    out.push(h("div", { class: "card" },
      slider(c.pan, "speed", "Tốc độ kéo", "Kéo để cuộn (Pan)", 0.5, 4, 0.1, (v) => `×${v.toFixed(1)}`),
      toggle(c.pan, "invert", "Đảo chiều kéo"),
      toggle(c.pan, "inertia", "Quán tính khi thả")));
  }
  return out;
}

function pointerPage() {
  const p = state.config.pointer;
  return [h("div", { class: "card" },
    toggle(p, "enabled", "TiMouse điều chỉnh con trỏ", "Tắt mục này để giữ nguyên cài đặt của hệ điều hành."),
    p.enabled && [
      toggle(p, "acceleration", "Gia tốc con trỏ"),
      slider(p, "speed", "Tốc độ", mac() ? "Trên macOS, tốc độ chỉ chỉnh được khi bật gia tốc." : null, 0, 1, 0.05, (v) => `${Math.round(v * 100)}%`),
    ])];
}

function settingsPage() {
  const c = state.config;
  return [
    h("div", { class: "card" },
      toggle(c, "launch_at_login", "Mở cùng máy tính", "Chạy ngầm ở thanh menu / khay hệ thống."),
      slider(c, "long_press_ms", "Thời gian nhấn giữ", null, 200, 1200, 50, (v) => `${v} ms`),
      slider(c, "drag_threshold", "Ngưỡng nhận kéo", null, 2, 20, 1, (v) => `${v} px`),
      row("Ngôn ngữ", null, h("select", { onchange: (e) => { c.language = e.target.value; changed(); } },
        [["vi", "Tiếng Việt"], ["en", "English"]].map(([v, n]) => h("option", { value: v, selected: c.language === v }, n))))),
    h("div", { class: "card" },
      row("Nhập cấu hình", "File BetterMouse (.plist) hoặc TiMouse (.json). Nút và phím hiện tại sẽ được thay.", h("button", { class: "btn primary", onclick: () => $("#file").click() }, t("Chọn file…"))),
      row("Xuất cấu hình", "Lưu vào thư mục Downloads.", h("button", { class: "btn", onclick: () => send("export") }, t("Xuất")))),
    h("div", { class: "card" },
      row("Phím tắt khẩn cấp", "Bật/tắt TiMouse bất cứ lúc nào.", h("span", { class: "chip" }, comboText("M", mods("ctrl", "alt", "cmd")))),
      row("Mã nguồn", null, h("button", { class: "btn", onclick: () => send("open_url", { url: "https://github.com/namxhung99/timouse" }) }, "GitHub")),
      row("Phiên bản", null, h("span", { class: "muted" }, state.version)),
      row("Tác giả", null, h("span", { class: "muted" }, "Nam Hùng"))),
  ];
}

/* ---------- app profiles ---------- */

function fillApps() {
  const taken = new Set(state.config.profiles.flatMap((p) => p.apps));
  $("#apps").replaceChildren(...state.apps.filter((a) => !taken.has(a.id)).map((a) => h("button", { class: "btn", onclick: () => {
    state.config.profiles.push({ name: a.name, apps: [a.id], buttons: [], keys: [], scroll: null });
    profile = state.config.profiles.length - 1;
    closeModal();
    changed();
  } }, a.name)));
}

function profileBar() {
  if (!["buttons", "keys", "scroll"].includes(tab)) return [];
  const select = h("select", { "aria-label": "profile", onchange: (e) => { profile = Number(e.target.value); render(); } },
    h("option", { value: "-1", selected: profile < 0 }, t("Toàn hệ thống")),
    state.config.profiles.map((p, i) => h("option", { value: String(i), selected: i === profile }, p.name)));
  return [select,
    h("button", { class: "btn", onclick: () => {
      openModal(h("h3", {}, t("Chọn app đang chạy")), h("div", { class: "btns", id: "apps" }, t("Đang tải…")),
        h("div", { class: "btns" }, h("button", { class: "btn ghost", onclick: closeModal }, t("Huỷ"))));
      send("apps");
    } }, t("＋ App")),
    profile >= 0 && h("button", { class: "btn ghost", onclick: () => { state.config.profiles.splice(profile, 1); profile = -1; changed(); } }, t("Xoá app này"))];
}

/* ---------- shell ---------- */

const TABS = {
  buttons: ["Nút chuột", "Gán hành động cho mọi nút, thao tác giữ, kéo và lăn.", buttonsPage, "M12 3a6 6 0 0 1 6 6v6a6 6 0 0 1-12 0V9a6 6 0 0 1 6-6zM12 3v7"],
  keys: ["Phím & Remote", "Bàn phím, remote Bluetooth, bút trình chiếu, phím media.", keysPage, "M3 7h18v10H3zM7 11h.01M11 11h.01M15 11h.01M8 14h8"],
  scroll: ["Cuộn", "Mượt, đảo chiều, tăng tốc. Trackpad được giữ nguyên.", scrollPage, "M12 4v16M8 8l4-4 4 4M8 16l4 4 4-4"],
  pointer: ["Con trỏ", "Tốc độ và gia tốc con trỏ.", pointerPage, "M6 4l13 7-6 2-2 6z"],
  settings: ["Cài đặt", "Khởi động, sao lưu, nhập cấu hình.", settingsPage, "M4 7h10M18 7h2M4 17h4M12 17h8M16 5v4M10 15v4"],
};

function renderBanners() {
  if (!state.config) return;
  const s = state.status;
  const out = [];
  if (s.trusted === false) {
    out.push(h("div", { class: "banner" }, h("span", {}, t("TiMouse cần quyền Trợ năng (Accessibility) để hoạt động.")),
      h("button", { class: "btn primary", onclick: () => send("permission") }, t("Cấp quyền"))));
  }
  if (s.conflicts?.length) {
    out.push(h("div", { class: "banner" }, h("span", {}, `${t("Đang chạy cùng lúc, dễ xung đột:")} ${s.conflicts.join(", ")}. ${t("Hãy thoát app đó.")}`)));
  }
  $("#banners").replaceChildren(...out);
}

function render() {
  const c = state.config;
  if (!c) return;
  document.documentElement.lang = c.language;
  const [title, subtitle, page] = TABS[tab];
  $("#nav").replaceChildren(...Object.entries(TABS).map(([id, [name, , , icon]]) => {
    const b = h("button", { class: id === tab ? "on" : "", onclick: () => { tab = id; $("main").scrollTop = 0; render(); } });
    b.innerHTML = `<svg viewBox="0 0 24 24"><path d="${icon}"/></svg>`;
    b.append(t(name));
    return b;
  }));
  $("#title").textContent = t(title);
  $("#subtitle").textContent = t(subtitle);
  $("#lang").replaceChildren(...[["vi", "VI"], ["en", "EN"]].map(([v, n]) =>
    h("button", { class: c.language === v ? "on" : "", "aria-pressed": String(c.language === v), onclick: () => { c.language = v; changed(); } }, n)));
  $("#master").checked = c.enabled;
  $("#master-label").textContent = t(c.enabled ? "Đang bật" : "Đang tắt");
  $("#profiles").replaceChildren(...profileBar().filter(Boolean));
  $("#page").replaceChildren(...page().filter(Boolean));
  renderBanners();
}

$("#master").addEventListener("change", (e) => { state.config.enabled = e.target.checked; changed(); });
$("#file").addEventListener("change", async (e) => {
  const file = e.target.files[0];
  e.target.value = "";
  if (file) send("import", { bytes: Array.from(new Uint8Array(await file.arrayBuffer())) });
});
document.addEventListener("contextmenu", (e) => e.preventDefault());
send("ready");

/* Running in a normal browser (UI development): show sample data. */
if (!window.ipc) {
  window.native({
    type: "state", platform: "macos", version: "dev", keys: [],
    config: {
      version: 1, enabled: true, language: "vi", launch_at_login: false, long_press_ms: 450, drag_threshold: 4,
      scroll: { reverse_vertical: false, reverse_horizontal: false, smooth: true, step: 60, duration_ms: 260, acceleration: 0.4, shift_horizontal: true, ctrl_zoom: true, cmd_fast: true, fast_multiplier: 3.2 },
      pan: { invert: false, inertia: true, speed: 1.5 }, pointer: { enabled: false, speed: 0.5, acceleration: true },
      global: { name: "", apps: [], scroll: null, keys: [{ key: "PageDown", mods: NO_MODS, action: keys("Right") }],
        buttons: [
          { button: 2, mods: NO_MODS, trigger: "click", action: { type: "open", target: "z" } },
          { button: 3, mods: NO_MODS, trigger: "click", action: click(2) },
          { button: 4, mods: NO_MODS, trigger: "click", action: keys("4", "cmd", "shift") },
          { button: 1, mods: NO_MODS, trigger: "drag_scroll", action: { type: "disabled" } },
        ] },
      profiles: [],
    },
  });
  window.native({ type: "status", trusted: false, conflicts: ["BetterMouse"] });
}
