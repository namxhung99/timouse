"use strict";

const $ = (s) => document.querySelector(s);
const state = { config: null, platform: "macos", version: "", keys: [], status: {}, apps: [] };
let tab = "buttons";
let profile = -1; // -1 = global, otherwise index into config.profiles
let capture = null; // { done, title } while waiting for a captured input
let saveTimer = 0;
let expanded = null; // id of the row showing its gestures
let picked = null; // id of the row chosen on the mouse picture
let fresh = null; // row that was just recorded

/* ---------- translation: Vietnamese source strings, English lookup ---------- */

const EN = {
  "Nút chuột": "Buttons", "Phím và remote": "Keys & remotes", "Cuộn": "Scrolling", "Con trỏ": "Pointer", "Cài đặt": "Settings",
  "Sáng": "Light", "Tối": "Dark", "Theo máy": "System",
  "Đang bật": "Enabled", "Đang tắt": "Paused", "Mọi ứng dụng": "All apps", "Thêm ứng dụng…": "Add an app…", "Xoá cấu hình app này": "Remove this app",
  "Ứng dụng": "Application", "Kiểu chuột": "Mouse type", "3 nút": "3 buttons", "5 nút": "5 buttons", "Công thái học": "Ergonomic", "Gaming 12 nút bên": "Gaming, 12 side", "Trackball": "Trackball",
  "Ghi nút": "Record", "Ghi phím": "Record", "Mẫu": "Presets", "Mẫu bút trình chiếu": "Presenter", "Mẫu remote media": "Media remote",
  "Nhấp": "Click", "Nhấn giữ": "Long press", "Kéo lên": "Drag up", "Kéo xuống": "Drag down", "Kéo trái": "Drag left", "Kéo phải": "Drag right",
  "Giữ + lăn lên": "Hold + scroll up", "Giữ + lăn xuống": "Hold + scroll down", "Kéo để cuộn": "Drag to scroll",
  "Trái": "Left", "Phải": "Right", "Giữa": "Middle", "Lùi": "Back", "Tiến": "Forward", "Nút": "Button",
  "Nút trái": "Left button", "Nút phải": "Right button", "Nút giữa": "Middle button", "Nút Lùi": "Back button", "Nút Tiến": "Forward button", "Nút ngón cái": "Thumb button", "Nút cạnh": "Side button",
  "Gạt trái": "Tilt left", "Gạt phải": "Tilt right", "Lăn lên": "Wheel up", "Lăn xuống": "Wheel down", "Gạt hoặc vòng ngang": "Tilt or thumb wheel", "Lăn kèm phím": "Wheel with modifiers",
  "Cuộn trang": "Pans page", "Giữ nguyên": "Default", "Vừa ghi": "Just recorded", "khác": "more",
  "Giữ, kéo, lăn, phím kèm": "Hold, drag, scroll, modifiers", "Thêm thao tác": "Add gesture", "Thao tác": "Gesture", "Hành động": "Action", "Giữ kèm": "While holding",
  "Nút đã gán được tô đậm": "Mapped buttons are filled",
  "Nhiều chuột gaming gửi nút bên thành phím số. Bấm Ghi nút để bắt đúng nút.": "Many gaming mice send side buttons as number keys. Use Record to catch the real input.",
  "Windows chỉ nhận 5 nút chuột. Nút dư thường được gửi thành phím: gán ở Phím và remote.": "Windows reports only 5 mouse buttons. Extra ones usually arrive as keys: map them under Keys & remotes.",
  "Chưa gán phím nào": "No keys mapped yet", "Bấm Ghi phím rồi nhấn phím trên bàn phím, remote hoặc bút trình chiếu.": "Press Record, then a key on your keyboard, remote or presenter.",
  "Phổ biến": "Common", "Chuột": "Mouse", "Hệ thống": "System", "Media": "Media", "Trình chiếu": "Presentation", "Khác": "Other",
  "Sao chép": "Copy", "Dán": "Paste", "Cắt": "Cut", "Hoàn tác": "Undo", "Làm lại": "Redo", "Đóng tab": "Close tab", "Tab mới": "New tab", "Mở lại tab": "Reopen tab",
  "Nhấp chuột giữa": "Middle click", "Nhấp chuột trái": "Left click", "Nhấp chuột phải": "Right click", "Nhấp đúp": "Double click",
  "Quay lại trang": "Navigate back", "Trang kế": "Navigate forward", "Phóng to": "Zoom in", "Thu nhỏ": "Zoom out", "Cuộn trái": "Scroll left", "Cuộn phải": "Scroll right",
  "Mission Control": "Mission Control", "Cửa sổ của app": "App windows", "Hiện desktop": "Show desktop", "Launchpad / Start": "Launchpad / Start",
  "Desktop bên trái": "Desktop to the left", "Desktop bên phải": "Desktop to the right", "Chuyển app": "Switch app", "Khoá màn hình": "Lock screen", "Ngủ": "Sleep",
  "Chụp màn hình": "Screenshot", "Chụp một vùng": "Screenshot area", "Tra từ / Tìm kiếm": "Look up / Search",
  "Phát / Dừng": "Play / Pause", "Bài kế": "Next track", "Bài trước": "Previous track", "Tăng âm lượng": "Volume up", "Giảm âm lượng": "Volume down", "Tắt tiếng": "Mute",
  "Slide kế": "Next slide", "Slide trước": "Previous slide", "Màn hình đen": "Black screen", "Thoát trình chiếu": "End show",
  "Phím tắt tuỳ chọn…": "Custom shortcut…", "Mở app / file / URL…": "Open app / file / URL…", "Vô hiệu hoá": "Disable", "Mở": "Open", "Phím": "Key",
  "Tên app, đường dẫn hoặc https://…": "App name, path or https://…",
  "Cuộn mượt": "Smooth scrolling", "Lướt êm thay vì nhảy từng nấc.": "Glide instead of jumping notch by notch.",
  "Quãng cuộn mỗi nấc": "Distance per notch", "Độ lướt": "Glide length", "Tăng tốc khi lăn nhanh": "Acceleration on fast flicks",
  "Hướng và phím kèm": "Direction and modifiers",
  "Đảo chiều dọc": "Reverse vertical", "Đảo chiều ngang": "Reverse horizontal", "Chỉ áp dụng cho chuột, không đổi trackpad.": "Mouse wheels only, not trackpads.",
  "Shift + lăn = cuộn ngang": "Shift + wheel scrolls sideways", "Ctrl + lăn = thu phóng": "Ctrl + wheel zooms", "⌘/Win + lăn = cuộn nhanh": "⌘/Win + wheel scrolls fast", "Hệ số cuộn nhanh": "Fast scroll multiplier",
  "Dùng cài đặt cuộn riêng cho app này": "Use separate scroll settings for this app",
  "Tốc độ kéo": "Pan speed", "Đảo chiều kéo": "Invert pan", "Quán tính khi thả": "Momentum on release",
  "TiMouse điều chỉnh con trỏ": "Let TiMouse control the pointer", "Tắt mục này để giữ nguyên cài đặt của hệ điều hành.": "Leave off to keep your system settings.",
  "Gia tốc con trỏ": "Pointer acceleration", "Tốc độ": "Speed", "Trên macOS, tốc độ chỉ chỉnh được khi bật gia tốc.": "On macOS, speed applies only with acceleration on.",
  "Chung": "General", "Cấu hình": "Configuration", "Thông tin": "About",
  "Mở cùng máy tính": "Start at login", "Chạy ngầm ở thanh menu / khay hệ thống.": "Runs quietly in the menu bar / system tray.", "Thời gian nhấn giữ": "Long press delay", "Ngưỡng nhận kéo": "Drag threshold",
  "Nhập cấu hình": "Import settings", "File BetterMouse (.plist) hoặc TiMouse (.json). Nút và phím hiện tại sẽ được thay.": "BetterMouse (.plist) or TiMouse (.json). Current mappings are replaced.",
  "Chọn file…": "Choose file…", "Xuất cấu hình": "Export settings", "Lưu vào thư mục Downloads.": "Saved to your Downloads folder.", "Xuất": "Export",
  "Phím tắt khẩn cấp": "Emergency shortcut", "Bật/tắt TiMouse bất cứ lúc nào.": "Pauses or resumes TiMouse at any time.", "Mã nguồn": "Source code", "Phiên bản": "Version", "Tác giả": "Credit",
  "Chưa có quyền Trợ năng": "Accessibility permission missing", "Cấp quyền trong Cài đặt hệ thống thì các gán mới chạy.": "Grant it in System Settings so your mappings can run.", "Cấp quyền": "Grant access",
  "Đang chạy cùng lúc, dễ xung đột": "Running at the same time, likely to conflict", "Hãy thoát app đó.": "Please quit it.",
  "Đang ghi nút": "Recording", "Nhấn một nút chuột hoặc phím ngay bây giờ. Esc để dừng.": "Press a mouse button or key now. Esc stops.", "Nhấn phím hoặc nút cho hành động này": "Press the key or button to send", "Dừng": "Stop",
  "Chọn app đang chạy": "Pick a running app", "Đang tải…": "Loading…", "Đã nhập cấu hình": "Settings imported", "Huỷ": "Cancel", "Xong": "Done", "Xoá": "Remove",
};
const t = (s) => (state.config?.language === "en" && EN[s]) || s;

/* ---------- DOM helpers ---------- */

function h(tag, attrs = {}, ...children) {
  const el = document.createElement(tag);
  if (tag === "button") el.type = "button";
  for (const [k, v] of Object.entries(attrs)) {
    if (v === undefined || v === null || v === false) continue;
    if (k.startsWith("on")) el.addEventListener(k.slice(2), v);
    else if (k === "class") el.className = v;
    else if (k in el && k !== "list") el[k] = v;
    else el.setAttribute(k, v);
  }
  el.append(...children.flat(Infinity).filter((c) => c !== null && c !== false && c !== undefined));
  return el;
}

const ICONS = {
  mouse: "M12 3a6 6 0 0 1 6 6v6a6 6 0 0 1-12 0V9a6 6 0 0 1 6-6zM12 3v7",
  keys: "M3 6h18v12H3zM7 10h.01M11 10h.01M15 10h.01M8 14h8",
  scroll: "M12 4v16M8 8l4-4 4 4M8 16l4 4 4-4",
  pointer: "M6 4l13 7-6 2-2 6z",
  settings: "M4 7h10M18 7h2M4 17h4M12 17h8M16 5v4M10 15v4",
  plus: "M12 5v14M5 12h14",
  shield: "M12 3l8 3v6c0 5-3.5 8-8 9-4.5-1-8-4-8-9V6z",
  dots: "M5 12h.01M12 12h.01M19 12h.01",
  chevron: "M6 9l6 6 6-6",
  check: "M5 12l5 5 9-10",
  close: "M6 6l12 12M18 6L6 18",
  warn: "M12 4l9 16H3zM12 10v4M12 17h.01",
  sun: "M12 8a4 4 0 1 0 0 8 4 4 0 0 0 0-8zM12 2v2M12 20v2M2 12h2M20 12h2M5 5l1.5 1.5M17.5 17.5L19 19M5 19l1.5-1.5M17.5 6.5L19 5",
  moon: "M20 14.5A8 8 0 0 1 9.500 4 8 8 0 1 0 20 14.5z",
  monitor: "M4 5h16v11H4zM9 20h6M12 16v4",
};
function icon(name) {
  const svg = document.createElementNS("http://www.w3.org/2000/svg", "svg");
  svg.setAttribute("viewBox", "0 0 24 24");
  svg.setAttribute("class", "i");
  svg.setAttribute("aria-hidden", "true");
  svg.innerHTML = `<path d="${ICONS[name]}"/>`;
  return svg;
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
    const was = state.status.trusted;
    state.status = m;
    if (was !== m.trusted) render(); else renderBanners();
  } else if (m.type === "captured") {
    const got = capture;
    stopCapture();
    render();
    if (got && !(m.key === "Escape" && !modsKey(m.mods))) got.done(m);
  } else if (m.type === "apps") {
    state.apps = m.apps;
    if (!$("#modal").hidden && $("#apps")) fillApps();
  } else if (m.type === "toast") {
    toast(m.text);
  } else if (m.type === "imported") {
    profile = -1;
    expanded = picked = fresh = null;
    render();
    openModal(h("h3", {}, t("Đã nhập cấu hình")),
      h("ul", {}, m.notes.map((n) => h("li", {}, n))),
      h("div", { class: "end" }, h("button", { class: "btn primary", onclick: closeModal }, t("Xong"))));
  }
};

/* ---------- names ---------- */

const mac = () => state.platform === "macos";
const MOD_KEYS = ["ctrl", "alt", "shift", "cmd"];
const modLabel = (m) => (mac() ? { ctrl: "⌃", alt: "⌥", shift: "⇧", cmd: "⌘" } : { ctrl: "Ctrl", alt: "Alt", shift: "Shift", cmd: "Win" })[m];
const NO_MODS = { cmd: false, ctrl: false, alt: false, shift: false };
const mods = (...on) => ({ ...NO_MODS, ...Object.fromEntries(on.map((k) => [k, true])) });
const modsKey = (m) => MOD_KEYS.filter((k) => m?.[k]).join("+");
const WHEEL = { WheelLeft: ["Gạt trái", "◀"], WheelRight: ["Gạt phải", "▶"], WheelUp: ["Lăn lên", "▲"], WheelDown: ["Lăn xuống", "▼"] };
const keyName = (key) => (WHEEL[key] ? t(WHEEL[key][0]) : key);
const comboText = (key, m) => {
  const name = keyName(key);
  const parts = MOD_KEYS.filter((k) => m?.[k]).map(modLabel);
  return mac() ? parts.join("") + name : [...parts, name].join("+");
};
const buttonName = (b) => ({ 0: t("Trái"), 1: t("Phải"), 2: t("Giữa"), 3: t("Lùi"), 4: t("Tiến") })[b] ?? `${t("Nút")} ${b + 1}`;
const TRIGGERS = [["click", "Nhấp"], ["hold", "Nhấn giữ"], ["drag_up", "Kéo lên"], ["drag_down", "Kéo xuống"], ["drag_left", "Kéo trái"],
  ["drag_right", "Kéo phải"], ["scroll_up", "Giữ + lăn lên"], ["scroll_down", "Giữ + lăn xuống"], ["drag_scroll", "Kéo để cuộn"]];
const triggerName = (id) => t(TRIGGERS.find((x) => x[0] === id)?.[1] ?? id);

/* ---------- actions ---------- */

const keys = (key, ...m) => ({ type: "keys", key, mods: mods(...m) });
const click = (button, clicks = 1) => ({ type: "mouse", button, clicks, mods: { ...NO_MODS } });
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

function actionLabel(a) {
  if (!a) return t("Giữ nguyên");
  const hit = actionGroups().flatMap((g) => g[1]).find((p) => canon(p[1]) === canon(a));
  if (hit) return t(hit[0]);
  if (a.type === "keys") return `${t("Phím")} ${comboText(a.key, a.mods)}`;
  if (a.type === "mouse") return comboText(`${t("Chuột")} ${buttonName(a.button)}${a.clicks > 1 ? " ×" + a.clicks : ""}`, a.mods);
  if (a.type === "open") return a.target ? `${t("Mở")} ${a.target}` : t("Mở app / file / URL…");
  if (a.type === "system") return a.id;
  return t("Vô hiệu hoá");
}

/* `action` is null when the input keeps its normal behaviour; `set(null)` restores that. */
function actionPicker(fk, action, set, canKeep) {
  const groups = () => [
    canKeep && { items: [{ label: t("Giữ nguyên"), selected: !action, run: () => set(null) }] },
    ...actionGroups().map(([title, items]) => ({ title: t(title), items: items.map(([name, value]) => ({
      label: t(name), hint: value.type === "keys" && value.key.length === 1 ? comboText(value.key, value.mods) : "",
      selected: !!action && canon(value) === canon(action), run: () => set(structuredClone(value)),
    })) })),
    { title: t("Khác"), items: [
      { label: t("Phím tắt tuỳ chọn…"), run: () => startCapture((m) => {
        if (m.key && WHEEL[m.key]) return;
        set(m.key ? { type: "keys", key: m.key, mods: m.mods } : { ...click(m.button), mods: m.mods });
      }, "Nhấn phím hoặc nút cho hành động này") },
      { label: t("Mở app / file / URL…"), selected: action?.type === "open", run: () => action?.type !== "open" && set({ type: "open", target: "" }) },
      { label: t("Vô hiệu hoá"), selected: action?.type === "disabled", run: () => set({ type: "disabled" }) },
    ] },
  ].filter(Boolean);
  return dropdown({ fk, cls: "action", label: t("Hành động"), text: actionLabel(action), groups });
}

const targetInput = (fk, action) => h("input", {
  type: "text", value: action.target, "data-fk": fk, spellcheck: false,
  placeholder: t("Tên app, đường dẫn hoặc https://…"), "aria-label": t("Tên app, đường dẫn hoặc https://…"),
  oninput: (e) => { action.target = e.target.value; save(); },
  onchange: () => render(),
});

/* ---------- dropdown ---------- */

let popTrigger = null;

function closePop(refocus) {
  if (!popTrigger) return;
  $("#pop").hidden = true;
  popTrigger.setAttribute("aria-expanded", "false");
  if (refocus) popTrigger.focus({ preventScroll: true });
  popTrigger = null;
}
function openPop(trigger, groups) {
  closePop();
  const el = $("#pop");
  el.replaceChildren(...groups.flatMap((g) => [
    g.title && h("div", { class: "pop-title" }, g.title),
    ...g.items.map((it) => h("button", {
      role: "option", class: it.danger && "danger", "aria-selected": String(!!it.selected),
      onclick: () => { closePop(true); it.run(); },
    }, h("span", {}, it.label), it.hint && h("span", { class: "hint" }, it.hint), it.selected && icon("check"))),
  ]).filter(Boolean));
  el.style.cssText = "";
  el.hidden = false;
  const r = trigger.getBoundingClientRect();
  const below = innerHeight - r.bottom - 16, above = r.top - 16;
  const up = below < Math.min(el.scrollHeight, 360) && above > below;
  el.style.maxHeight = `${Math.min(360, up ? above : below)}px`;
  el.style.minWidth = `${r.width}px`;
  el.style.left = `${Math.max(8, Math.min(r.right - el.offsetWidth, innerWidth - el.offsetWidth - 8))}px`;
  el.style[up ? "bottom" : "top"] = `${up ? innerHeight - r.top + 8 : r.bottom + 8}px`;
  trigger.setAttribute("aria-expanded", "true");
  popTrigger = trigger;
  (el.querySelector('[aria-selected="true"]') || el.querySelector("button"))?.focus();
}
/* `groups` is a function so the list is only built when opened. */
function dropdown({ fk, cls = "", label, text, groups }) {
  const b = h("button", {
    class: `select ${cls}`, "data-fk": fk, "aria-haspopup": "listbox", "aria-expanded": "false",
    "aria-label": `${label}: ${text}`, title: text,
    onclick: () => (popTrigger === b ? closePop() : openPop(b, groups())),
  }, h("span", {}, text), icon("chevron"));
  return b;
}
document.addEventListener("mousedown", (e) => {
  if (popTrigger && !$("#pop").contains(e.target) && !popTrigger.contains(e.target)) closePop();
});
document.addEventListener("scroll", (e) => { if (e.target !== $("#pop")) closePop(); }, true);
window.addEventListener("resize", () => closePop());
document.addEventListener("keydown", (e) => {
  if (e.key === "Escape" && !popTrigger && !$("#modal").hidden) closeModal();
  if (!popTrigger) return;
  if (e.key === "Escape" || e.key === "Tab") { e.preventDefault(); closePop(true); }
  if (e.key === "ArrowDown" || e.key === "ArrowUp") {
    e.preventDefault();
    const items = [...$("#pop").querySelectorAll("button")];
    const step = e.key === "ArrowDown" ? 1 : -1;
    items[(items.indexOf(document.activeElement) + step + items.length) % items.length]?.focus();
  }
});

/* ---------- capture, modal, toast ---------- */

function startCapture(done, title = "Đang ghi nút") {
  stopCapture();
  closePop();
  capture = { done, title };
  send("capture", { on: true });
  render();
}
function stopCapture() {
  if (capture) send("capture", { on: false });
  capture = null;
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
  let got;
  if (e.type === "keydown") {
    const key = e.code === "Escape" ? "Escape" : domKey(e.code);
    if (!key) return;
    got = { key, button: null, mods: m };
  } else {
    if (DOM_BUTTON[e.button] === undefined) return; // plain left click drives the window
    got = { key: null, button: DOM_BUTTON[e.button], mods: m };
  }
  e.preventDefault();
  e.stopPropagation();
  window.native({ type: "captured", ...got });
}
for (const type of ["keydown", "mousedown"]) document.addEventListener(type, record, true);
for (const type of ["mouseup", "auxclick"]) document.addEventListener(type, (e) => { if (e.button > 0) e.preventDefault(); }, true);

function openModal(...content) {
  closePop();
  stopCapture();
  $("#modal").replaceChildren(h("div", { class: "dialog", role: "dialog", "aria-modal": "true" }, content));
  $("#modal").hidden = false;
  $("#modal").querySelector("button")?.focus();
}
function closeModal() { $("#modal").hidden = true; }
function toast(text) {
  const el = $("#toast");
  el.textContent = text;
  el.hidden = false;
  clearTimeout(el.timer);
  el.timer = setTimeout(() => (el.hidden = true), 3500);
}

/* ---------- buttons page ---------- */

const current = () => (profile < 0 ? state.config.global : state.config.profiles[profile]);

const SIDE = Array.from({ length: 12 }, (_, i) => i + 5);
const TYPES = {
  3: ["3 nút", [2, 1]],
  5: ["5 nút", [2, 3, 4, 1]],
  mx: ["Công thái học", [2, 3, 4, 5, "WheelLeft", "WheelRight", 1]],
  mmo: ["Gaming 12 nút bên", [2, 3, 4, ...SIDE, "WheelLeft", "WheelRight", 1]],
  ball: ["Trackball", [2, 3, 4, 1]],
};
const mouseType = () => (TYPES[state.config.mouse_type] ? state.config.mouse_type : "5");

const buttonRow = (button) => ({ id: `b${button}`, button });
const wheelRow = (key, m) => ({ id: `w:${key}:${modsKey(m)}`, key, mods: { ...m } });

/* Every button of the chosen mouse, plus anything mapped or recorded beyond it. */
function rowList() {
  const list = TYPES[mouseType()][1]
    .filter((x) => mac() || typeof x !== "number" || x < 5)
    .map((x) => (typeof x === "number" ? buttonRow(x) : wheelRow(x, NO_MODS)));
  const have = new Set(list.map((r) => r.id));
  const add = (r) => { if (!have.has(r.id)) { have.add(r.id); list.push(r); } };
  current().buttons.forEach((r) => add(buttonRow(r.button)));
  current().keys.filter((r) => WHEEL[r.key]).forEach((r) => add(wheelRow(r.key, r.mods)));
  if (fresh) {
    add(fresh);
    list.sort((a, b) => (b.id === fresh.id) - (a.id === fresh.id));
  }
  return list;
}

const isSide = (b) => mouseType() === "mmo" && SIDE.includes(b);
function rowName(r) {
  if (r.key) return comboText(r.key, r.mods);
  if (mouseType() === "mx" && r.button === 5) return t("Nút ngón cái");
  if (isSide(r.button)) return `${t("Nút cạnh")} ${r.button - 4}`;
  return [t("Nút trái"), t("Nút phải"), t("Nút giữa"), t("Nút Lùi"), t("Nút Tiến")][r.button] ?? `${t("Nút")} ${r.button + 1}`;
}
function rowCap(r) {
  if (r.key) return WHEEL[r.key][1];
  if (isSide(r.button)) return String(r.button - 4);
  return r.button < 5 ? buttonName(r.button) : String(r.button + 1);
}

function setTrigger(rule, trigger) {
  rule.trigger = trigger;
  if (trigger === "drag_scroll") rule.action = { type: "disabled" };
  else if (rule.action.type === "disabled") rule.action = sys("mission_control");
  changed();
}
function freeTriggers(button, m) {
  const used = current().buttons.filter((r) => r.button === button && modsKey(r.mods) === modsKey(m)).map((r) => r.trigger);
  return TRIGGERS.map((x) => x[0]).filter((x) => !used.includes(x));
}
function addGesture(button) {
  const trigger = freeTriggers(button, NO_MODS)[0];
  if (!trigger) return;
  const action = trigger === "click" ? click(button) : trigger === "drag_scroll" ? { type: "disabled" } : sys("mission_control");
  current().buttons.push({ button, mods: { ...NO_MODS }, trigger, action });
  changed();
}
const removeFrom = (list, item) => { list.splice(list.indexOf(item), 1); changed(); };

const modToggles = (fk, rule) => h("div", { class: "mods", role: "group", "aria-label": t("Giữ kèm") },
  MOD_KEYS.map((k) => h("button", {
    "data-fk": `${fk}-${k}`, "aria-pressed": String(!!rule.mods[k]),
    onclick: () => { rule.mods[k] = !rule.mods[k]; changed(); },
  }, modLabel(k))));

function gesturePanel(row) {
  const rules = current().buttons.filter((r) => r.button === row.button);
  return h("div", { class: "panel" },
    rules.map((rule, i) => {
      const fk = `g-${row.id}-${i}`;
      const free = freeTriggers(row.button, rule.mods);
      return h("div", { class: "rule" },
        h("div", { class: "top" },
          dropdown({ fk: `${fk}-t`, label: t("Thao tác"), text: triggerName(rule.trigger), groups: () => [{ items:
            TRIGGERS.filter(([id]) => id === rule.trigger || free.includes(id)).map(([id, name]) => ({ label: t(name), selected: id === rule.trigger, run: () => setTrigger(rule, id) })) }] }),
          rule.trigger === "drag_scroll" ? h("span", { class: "static" }, t("Cuộn trang"))
            : actionPicker(`${fk}-a`, rule.action, (a) => { rule.action = a; changed(); }, false),
          h("button", { class: "icon-btn danger", "data-fk": `${fk}-x`, title: t("Xoá"), "aria-label": t("Xoá"), onclick: () => removeFrom(current().buttons, rule) }, icon("close"))),
        rule.action.type === "open" && targetInput(`${fk}-o`, rule.action),
        h("div", { class: "top" }, h("span", { class: "sub" }, t("Giữ kèm")), modToggles(fk, rule)));
    }),
    freeTriggers(row.button, NO_MODS).length > 0 && h("button", { class: "btn", "data-fk": `g-${row.id}-add`, onclick: () => addGesture(row.button) }, icon("plus"), t("Thêm thao tác")));
}

/* One line per physical input, with its main action editable in place. */
function inputLine(row) {
  const isWheel = !!row.key;
  const list = isWheel ? current().keys : current().buttons;
  const rules = isWheel
    ? list.filter((r) => r.key === row.key && modsKey(r.mods) === modsKey(row.mods))
    : list.filter((r) => r.button === row.button);
  const primary = (isWheel ? rules[0] : rules.find((r) => r.trigger === "click" && !modsKey(r.mods)) || rules[0]) || null;
  const canKeep = !primary || isWheel || (primary.trigger === "click" && !modsKey(primary.mods));
  const set = (action) => {
    if (!action) { if (primary) removeFrom(list, primary); return; }
    if (primary) primary.action = action;
    else if (isWheel) list.push({ key: row.key, mods: { ...row.mods }, action });
    else list.push({ button: row.button, mods: { ...NO_MODS }, trigger: "click", action });
    changed();
  };

  const how = [];
  if (fresh?.id === row.id) how.push(t("Vừa ghi"));
  else if (isWheel) how.push(t(/Left|Right/.test(row.key) && !modsKey(row.mods) ? "Gạt hoặc vòng ngang" : "Lăn kèm phím"));
  else how.push((primary && modsKey(primary.mods) ? MOD_KEYS.filter((k) => primary.mods[k]).map(modLabel).join(" ") + " " : "") + triggerName(primary?.trigger ?? "click"));
  if (!isWheel && rules.length > 1) how.push(`+${rules.length - 1} ${t("khác")}`);

  const isOpen = expanded === row.id;
  const line = h("div", { class: `line${fresh?.id === row.id || picked === row.id || isOpen ? " current" : ""}`, "data-id": row.id },
    h("span", { class: "kbd" }, rowCap(row)),
    h("div", { class: "grow" }, h("b", {}, rowName(row)), h("div", { class: "sub" }, how.join(" · "))),
    primary?.trigger === "drag_scroll" ? h("span", { class: "static" }, t("Cuộn trang"))
      : actionPicker(`a-${row.id}`, primary?.action ?? null, set, canKeep),
    isWheel ? h("span", { class: "icon-btn" }) : h("button", {
      class: "icon-btn", "data-fk": `m-${row.id}`, "aria-expanded": String(isOpen),
      title: t("Giữ, kéo, lăn, phím kèm"), "aria-label": t("Giữ, kéo, lăn, phím kèm"),
      onclick: () => { expanded = isOpen ? null : row.id; picked = null; render(); },
    }, icon("dots")));
  return [
    line,
    !isOpen && primary?.action.type === "open" && h("div", { class: "extra" }, targetInput(`o-${row.id}`, primary.action)),
    isOpen && gesturePanel(row),
  ];
}

function mouseArt() {
  const type = mouseType();
  const used = new Set([...current().buttons.map((r) => `b${r.button}`), ...current().keys.filter((r) => WHEEL[r.key]).map(() => "w")]);
  const chosen = expanded || picked || fresh?.id || "";
  const part = (id) => {
    const wheel = id === "w";
    const on = used.has(id) ? " on" : "";
    const sel = (wheel ? chosen.startsWith("w:") : chosen === id) ? " sel" : "";
    return `class="p${on}${sel}" data-row="${wheel ? "w:WheelLeft:" : id}"`;
  };
  let art = `<rect class="shell" x="36" y="14" width="128" height="272" rx="64"/>
    <path class="p" d="M94 22c-36 2-52 30-52 64v30h52z"/>
    <path ${part("b1")} d="M106 22c36 2 52 30 52 64v30h-52z"/>
    <rect ${part("b2")} x="90" y="44" width="20" height="50" rx="10"/>`;
  if (type !== "3") art += `<rect ${part("b4")} x="24" y="110" width="16" height="42" rx="8"/><rect ${part("b3")} x="24" y="158" width="16" height="42" rx="8"/>`;
  if (type === "mx") {
    art += `<g ${part("w")}><rect x="50" y="128" width="14" height="44" rx="6"/><path fill="none" d="M50 139h14M50 150h14M50 161h14"/></g>`;
    if (mac()) art += `<rect ${part("b5")} x="14" y="206" width="30" height="40" rx="12"/><text x="29" y="230">6</text>`;
  }
  if (type === "mmo" && mac()) {
    art += SIDE.map((b, i) => {
      const x = 46 + (i % 3) * 22, y = 126 + Math.floor(i / 3) * 24;
      return `<rect ${part(`b${b}`)} x="${x}" y="${y}" width="19" height="20" rx="5"/><text x="${x + 9.5}" y="${y + 14}">${i + 1}</text>`;
    }).join("");
  }
  if (type === "ball") art += `<circle class="p" cx="66" cy="172" r="30"/>`;
  const svg = document.createElementNS("http://www.w3.org/2000/svg", "svg");
  svg.setAttribute("viewBox", "0 0 200 300");
  svg.setAttribute("aria-hidden", "true");
  svg.innerHTML = art;
  svg.addEventListener("click", (e) => {
    const id = e.target.closest("[data-row]")?.dataset.row;
    if (!id) return;
    picked = id;
    expanded = null;
    render();
    $(`.line[data-id="${id}"]`)?.scrollIntoView({ block: "nearest" });
  });
  return svg;
}

function buttonsPage() {
  const type = mouseType();
  const note = !mac() && (type === "mx" || type === "mmo") ? "Windows chỉ nhận 5 nút chuột. Nút dư thường được gửi thành phím: gán ở Phím và remote."
    : type === "mmo" ? "Nhiều chuột gaming gửi nút bên thành phím số. Bấm Ghi nút để bắt đúng nút." : "Nút đã gán được tô đậm";
  return [h("div", { class: "a-grid" },
    h("div", { class: "card pic" }, mouseArt(), h("span", { class: "sub" }, t(note))),
    h("div", { class: "card rows", "data-scroll": `rows-${type}-${profile}` }, rowList().map(inputLine)))];
}

/* ---------- keys page ---------- */

const scrollColumn = (name, ...children) => h("div", { class: "scroll", "data-scroll": `${name}-${profile}` }, h("div", { class: "column" }, children));

function keysPage() {
  const list = current().keys.filter((r) => !WHEEL[r.key]);
  if (!list.length) {
    return [scrollColumn("keys", h("div", { class: "card empty" }, h("span", { class: "ico" }, icon("keys")),
      h("b", {}, t("Chưa gán phím nào")), h("span", { class: "sub" }, t("Bấm Ghi phím rồi nhấn phím trên bàn phím, remote hoặc bút trình chiếu."))))];
  }
  return [scrollColumn("keys", h("div", { class: "card" }, list.map((rule, i) => {
    const fk = `k-${i}`;
    return [
      h("div", { class: "line" },
        h("button", { class: "kbd", "data-fk": `${fk}-key`, title: t("Ghi phím"), onclick: () => startCapture((m) => {
          if (!m.key || WHEEL[m.key]) return addCaptured(m);
          Object.assign(rule, { key: m.key, mods: m.mods });
          changed();
        }) }, keyName(rule.key)),
        h("div", { class: "grow" }, modToggles(fk, rule)),
        actionPicker(`${fk}-a`, rule.action, (a) => { rule.action = a; changed(); }, false),
        h("button", { class: "icon-btn danger", "data-fk": `${fk}-x`, title: t("Xoá"), "aria-label": t("Xoá"), onclick: () => removeFrom(current().keys, rule) }, icon("close"))),
      rule.action.type === "open" && h("div", { class: "extra" }, targetInput(`${fk}-o`, rule.action)),
    ];
  })))];
}

function addCaptured(m) {
  expanded = picked = fresh = null;
  if (m.key && !WHEEL[m.key]) {
    tab = "keys";
    if (!current().keys.some((r) => r.key === m.key && modsKey(r.mods) === modsKey(m.mods))) {
      // Until an action is chosen, keep the key doing what it already does.
      current().keys.push({ key: m.key, mods: m.mods, action: { type: "keys", key: m.key, mods: m.mods } });
    }
    return changed();
  }
  tab = "buttons";
  if (m.key) {
    fresh = wheelRow(m.key, m.mods);
    return render();
  }
  fresh = buttonRow(m.button);
  if (modsKey(m.mods)) {
    expanded = fresh.id;
    if (!current().buttons.some((r) => r.button === m.button && modsKey(r.mods) === modsKey(m.mods))) {
      current().buttons.push({ button: m.button, mods: m.mods, trigger: "click", action: { ...click(m.button), mods: { ...m.mods } } });
      save();
    }
  }
  render();
  const rows = $(".rows");
  if (rows) rows.scrollTop = 0;
}

function addPreset(pairs) {
  for (const [key, action] of pairs) {
    const list = current().keys;
    if (!list.some((r) => r.key === key && !modsKey(r.mods))) list.push({ key, mods: { ...NO_MODS }, action });
  }
  changed();
}

/* ---------- scroll, pointer, settings ---------- */

function setting(label, hint, control) {
  return h("div", { class: "line setting" }, h("div", { class: "label" }, h("div", {}, t(label)), hint && h("div", { class: "sub" }, t(hint))), control);
}
const switchButton = (fk, label, on, flip) => h("button", {
  class: "switch", role: "switch", "data-fk": fk, "aria-checked": String(!!on), "aria-label": t(label), onclick: flip,
});
const toggle = (obj, key, label, hint) => setting(label, hint, switchButton(`s-${key}`, label, obj[key], () => { obj[key] = !obj[key]; changed(); }));
function slider(obj, key, label, hint, min, max, step, format) {
  const out = h("output", {}, format(obj[key]));
  const fill = (el) => el.style.setProperty("--fill", `${((el.value - min) / (max - min)) * 100}%`);
  const input = h("input", { type: "range", min, max, step, value: obj[key], "data-fk": `r-${key}`, "aria-label": t(label), oninput: () => {
    obj[key] = Number(input.value);
    out.textContent = format(obj[key]);
    fill(input);
    save();
  } });
  input.value = obj[key];
  fill(input);
  return setting(label, hint, h("div", { class: "slider" }, input, out));
}
const section = (title, ...rows) => h("div", {}, title && h("h2", {}, t(title)), h("div", { class: "card" }, rows));

function scrollPage() {
  const c = state.config;
  const out = [];
  let s = c.scroll;
  if (profile >= 0) {
    const p = current();
    const label = "Dùng cài đặt cuộn riêng cho app này";
    out.push(section(null, setting(label, null, switchButton("s-own", label, p.scroll, () => { p.scroll = p.scroll ? null : structuredClone(c.scroll); changed(); }))));
    if (!p.scroll) return [scrollColumn("scroll", out)];
    s = p.scroll;
  }
  out.push(section("Cuộn mượt",
    toggle(s, "smooth", "Cuộn mượt", "Lướt êm thay vì nhảy từng nấc."),
    s.smooth && [
      slider(s, "step", "Quãng cuộn mỗi nấc", null, 20, 160, 5, (v) => `${v} px`),
      slider(s, "duration_ms", "Độ lướt", null, 80, 800, 20, (v) => `${v} ms`),
      slider(s, "acceleration", "Tăng tốc khi lăn nhanh", null, 0, 1, 0.05, (v) => `${Math.round(v * 100)}%`),
    ]));
  out.push(section("Hướng và phím kèm",
    toggle(s, "reverse_vertical", "Đảo chiều dọc", "Chỉ áp dụng cho chuột, không đổi trackpad."),
    toggle(s, "reverse_horizontal", "Đảo chiều ngang"),
    toggle(s, "shift_horizontal", "Shift + lăn = cuộn ngang"),
    toggle(s, "ctrl_zoom", "Ctrl + lăn = thu phóng"),
    toggle(s, "cmd_fast", "⌘/Win + lăn = cuộn nhanh"),
    s.cmd_fast && slider(s, "fast_multiplier", "Hệ số cuộn nhanh", null, 1.5, 8, 0.1, (v) => `×${v.toFixed(1)}`)));
  if (profile < 0) {
    out.push(section("Kéo để cuộn",
      slider(c.pan, "speed", "Tốc độ kéo", null, 0.5, 4, 0.1, (v) => `×${v.toFixed(1)}`),
      toggle(c.pan, "invert", "Đảo chiều kéo"),
      toggle(c.pan, "inertia", "Quán tính khi thả")));
  }
  return [scrollColumn("scroll", out)];
}

function pointerPage() {
  const p = state.config.pointer;
  return [scrollColumn("pointer", section(null,
    toggle(p, "enabled", "TiMouse điều chỉnh con trỏ", "Tắt mục này để giữ nguyên cài đặt của hệ điều hành."),
    p.enabled && [
      toggle(p, "acceleration", "Gia tốc con trỏ"),
      slider(p, "speed", "Tốc độ", mac() ? "Trên macOS, tốc độ chỉ chỉnh được khi bật gia tốc." : null, 0, 1, 0.05, (v) => `${Math.round(v * 100)}%`),
    ]))];
}

function settingsPage() {
  const c = state.config;
  const button = (fk, text, run) => h("button", { class: "btn", "data-fk": fk, onclick: run }, text);
  return [scrollColumn("settings",
    section("Chung",
      toggle(c, "launch_at_login", "Mở cùng máy tính", "Chạy ngầm ở thanh menu / khay hệ thống."),
      slider(c, "long_press_ms", "Thời gian nhấn giữ", null, 200, 1200, 50, (v) => `${v} ms`),
      slider(c, "drag_threshold", "Ngưỡng nhận kéo", null, 2, 20, 1, (v) => `${v} px`)),
    section("Cấu hình",
      setting("Nhập cấu hình", "File BetterMouse (.plist) hoặc TiMouse (.json). Nút và phím hiện tại sẽ được thay.", button("import", t("Chọn file…"), () => $("#file").click())),
      setting("Xuất cấu hình", "Lưu vào thư mục Downloads.", button("export", t("Xuất"), () => send("export")))),
    section("Thông tin",
      setting("Phím tắt khẩn cấp", "Bật/tắt TiMouse bất cứ lúc nào.", h("span", { class: "kbd" }, comboText("M", mods("ctrl", "alt", "cmd")))),
      setting("Mã nguồn", null, button("github", "GitHub", () => send("open_url", { url: "https://github.com/namxhung99/timouse" }))),
      setting("Phiên bản", null, h("span", { class: "sub" }, state.version)),
      setting("Tác giả", null, h("span", { class: "sub" }, "Nam Hùng"))))];
}

/* ---------- app profiles ---------- */

function fillApps() {
  const taken = new Set(state.config.profiles.flatMap((p) => p.apps));
  $("#apps").replaceChildren(...state.apps.filter((a) => !taken.has(a.id)).map((a) => h("button", { onclick: () => {
    state.config.profiles.push({ name: a.name, apps: [a.id], buttons: [], keys: [], scroll: null });
    profile = state.config.profiles.length - 1;
    closeModal();
    changed();
  } }, a.name)));
}
function pickApp() {
  openModal(h("h3", {}, t("Chọn app đang chạy")), h("div", { class: "list", id: "apps" }, t("Đang tải…")),
    h("div", { class: "end" }, h("button", { class: "btn", onclick: closeModal }, t("Huỷ"))));
  send("apps");
}
function selectProfile(i) {
  stopCapture();
  profile = i;
  expanded = picked = fresh = null;
  render();
}
function appDropdown() {
  const profiles = state.config.profiles;
  return dropdown({ fk: "app", label: t("Ứng dụng"), text: profile < 0 ? t("Mọi ứng dụng") : profiles[profile].name, groups: () => [
    { items: [{ label: t("Mọi ứng dụng"), selected: profile < 0, run: () => selectProfile(-1) },
      ...profiles.map((p, i) => ({ label: p.name, selected: i === profile, run: () => selectProfile(i) }))] },
    { title: t("Khác"), items: [{ label: t("Thêm ứng dụng…"), run: pickApp },
      profile >= 0 && { label: t("Xoá cấu hình app này"), danger: true, run: () => { profiles.splice(profile, 1); profile = -1; save(); selectProfile(-1); } }].filter(Boolean) },
  ] });
}

/* ---------- theme ---------- */

const THEMES = [["light", "Sáng", "sun"], ["dark", "Tối", "moon"], ["system", "Theo máy", "monitor"]];
const systemDark = window.matchMedia("(prefers-color-scheme: dark)");

function applyTheme() {
  const theme = state.config?.theme ?? "system";
  const isDark = theme === "dark" || (theme !== "light" && systemDark.matches);
  document.documentElement.dataset.theme = isDark ? "dark" : "light";
}
systemDark.addEventListener("change", applyTheme);
applyTheme();

/* ---------- shell ---------- */

const TABS = {
  buttons: ["Nút chuột", "mouse", buttonsPage],
  keys: ["Phím và remote", "keys", keysPage],
  scroll: ["Cuộn", "scroll", scrollPage],
  pointer: ["Con trỏ", "pointer", pointerPage],
  settings: ["Cài đặt", "settings", settingsPage],
};

function headerTools() {
  const isMissing = state.status.trusted === false; // then "Grant access" is the one primary button
  const recordButton = (text) => h("button", { class: isMissing ? "btn" : "btn primary", "data-fk": "record", onclick: () => startCapture(addCaptured) }, icon("plus"), t(text));
  if (tab === "buttons") {
    const type = mouseType();
    return [
      dropdown({ fk: "type", label: t("Kiểu chuột"), text: t(TYPES[type][0]), groups: () => [{ items: Object.entries(TYPES).map(([id, [name]]) => ({
        label: t(name), selected: id === type, run: () => { state.config.mouse_type = id; expanded = picked = fresh = null; changed(); },
      })) }] }),
      appDropdown(), recordButton("Ghi nút")];
  }
  if (tab === "keys") {
    return [
      dropdown({ fk: "preset", label: t("Mẫu"), text: t("Mẫu"), groups: () => [{ items: [
        { label: t("Mẫu bút trình chiếu"), run: () => addPreset([["PageDown", keys("Right")], ["PageUp", keys("Left")]]) },
        { label: t("Mẫu remote media"), run: () => addPreset([["MediaNext", keys("Right")], ["MediaPrev", keys("Left")], ["MediaPlayPause", keys("Space")]]) },
      ] }] }),
      appDropdown(), recordButton("Ghi phím")];
  }
  return tab === "scroll" ? [appDropdown()] : [];
}

let bannerKey = "";
function renderBanners() {
  if (!state.config) return;
  const s = state.status;
  const key = JSON.stringify([s.trusted, s.conflicts, capture?.title, state.config.language]);
  if (key === bannerKey) return; // status polls must not steal focus
  bannerKey = key;
  const notice = (cls, lead, title, text, action) => h("div", { class: `card notice ${cls}` },
    lead, h("div", { class: "grow" }, h("b", {}, title), h("span", { class: cls === "warn" ? "" : "sub" }, text)), action);
  const out = [];
  if (capture) {
    out.push(notice("rec", h("span", { class: "dot" }), t(capture.title), t("Nhấn một nút chuột hoặc phím ngay bây giờ. Esc để dừng."),
      h("button", { class: "btn", onclick: () => { stopCapture(); render(); } }, t("Dừng"))));
  }
  if (s.trusted === false) {
    out.push(notice("", icon("shield"), t("Chưa có quyền Trợ năng"), t("Cấp quyền trong Cài đặt hệ thống thì các gán mới chạy."),
      h("button", { class: "btn primary", onclick: () => send("permission") }, t("Cấp quyền"))));
  }
  if (s.conflicts?.length) {
    out.push(notice("warn", icon("warn"), `${t("Đang chạy cùng lúc, dễ xung đột")}: ${s.conflicts.join(", ")}`, t("Hãy thoát app đó.")));
  }
  $("#banners").replaceChildren(...out);
}

function render() {
  const c = state.config;
  if (!c) return;
  closePop();
  const focused = document.activeElement?.dataset?.fk;
  const scrolled = [...document.querySelectorAll("#page [data-scroll]")].map((e) => [e.dataset.scroll, e.scrollTop]);
  document.documentElement.lang = c.language;
  applyTheme();
  $("#theme").replaceChildren(...THEMES.map(([id, name, glyph]) => h("button", {
    "data-fk": `theme-${id}`, "aria-pressed": String((c.theme ?? "system") === id), title: t(name), "aria-label": t(name),
    onclick: () => { c.theme = id; changed(); },
  }, icon(glyph))));
  const [title, , page] = TABS[tab];
  $("#nav").replaceChildren(...Object.entries(TABS).map(([id, [name, glyph]]) => h("button", {
    "data-fk": `tab-${id}`, "aria-current": id === tab && "page",
    onclick: () => { stopCapture(); tab = id; expanded = picked = fresh = null; render(); },
  }, icon(glyph), t(name))));
  $("#title").textContent = t(title);
  $("#lang").replaceChildren(...[["vi", "VI"], ["en", "EN"]].map(([v, n]) =>
    h("button", { "data-fk": `lang-${v}`, "aria-pressed": String(c.language === v), onclick: () => { c.language = v; changed(); } }, n)));
  $("#master").setAttribute("aria-checked", String(c.enabled));
  $("#master-label").textContent = t(c.enabled ? "Đang bật" : "Đang tắt");
  $("#tools").replaceChildren(...headerTools());
  $("#page").replaceChildren(...page().filter(Boolean));
  renderBanners();
  for (const [name, top] of scrolled) {
    const el = $(`#page [data-scroll="${name}"]`);
    if (el) el.scrollTop = top;
  }
  if (focused) $(`[data-fk="${focused}"]`)?.focus({ preventScroll: true });
}

$("#master").addEventListener("click", () => { state.config.enabled = !state.config.enabled; changed(); });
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
    type: "state", platform: "macos", version: "dev",
    keys: ["PageUp", "PageDown", "MediaNext", "MediaPrev", "MediaPlayPause", "Space", "Enter", "Escape"],
    config: {
      version: 1, enabled: true, language: "vi", theme: "system", mouse_type: "5", launch_at_login: true, long_press_ms: 450, drag_threshold: 4,
      scroll: { reverse_vertical: false, reverse_horizontal: false, smooth: true, step: 60, duration_ms: 260, acceleration: 0.4, shift_horizontal: true, ctrl_zoom: true, cmd_fast: true, fast_multiplier: 3.2 },
      pan: { invert: false, inertia: true, speed: 1.5 }, pointer: { enabled: false, speed: 0.5, acceleration: true },
      global: { name: "", apps: [], scroll: null, keys: [{ key: "PageDown", mods: { ...NO_MODS }, action: keys("Right") }],
        buttons: [
          { button: 3, mods: { ...NO_MODS }, trigger: "click", action: sys("launchpad") },
          { button: 4, mods: { ...NO_MODS }, trigger: "click", action: sys("screenshot_area") },
          { button: 1, mods: { ...NO_MODS }, trigger: "drag_scroll", action: { type: "disabled" } },
        ] },
      profiles: [],
    },
  });
  window.native({ type: "status", trusted: false, conflicts: ["BetterMouse"] });
}
