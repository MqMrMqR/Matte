"use strict";
const $ = (id) => document.getElementById(id);
const glyphs = {
  workspace: "M3 4h18v16H3zM3 9h18M10 9v11",
  layouts: "M3 3h7v7H3zM14 3h7v7h-7zM3 14h7v7H3zM14 14h7v7h-7z",
  shortcuts: "M2 5h20v14H2zM6 9h.1M10 9h.1M14 9h.1M18 9h.1M6 12h.1M10 12h.1M14 12h.1M18 12h.1M8 15h8",
  preferences:
    "M3 7h3m5 0h10M3 17h10m5 0h3M6 7a2.5 2.5 0 1 0 5 0 2.5 2.5 0 1 0-5 0M13 17a2.5 2.5 0 1 0 5 0 2.5 2.5 0 1 0-5 0",
  power: "M12 2v10M6 5a9 9 0 1 0 12 0",
  moon: "M21 13A9 9 0 0 1 11 3a9.1 9.1 0 1 0 10 10Z",
  monitor: "M3 4h18v13H3zM12 17v3M7 20h10",
  move: "M12 2v20M2 12h20M9 5l3-3 3 3M9 19l3 3 3-3M5 9l-3 3 3 3M19 9l3 3-3 3",
  center: "M12 2v4m0 12v4M2 12h4m12 0h4M4 12a8 8 0 1 0 16 0 8 8 0 1 0-16 0M11 12h2",
  image: "M3 3h18v18H3zM3 17l6-6 5 5 3-3 4 4M14 8h1",
  lock: "M5 10h14v11H5zM8 10V7a4 4 0 1 1 8 0v3M12 14v3",
  unlock: "M5 10h14v11H5zM8 10V7a4 4 0 1 1 8 0",
  plus: "M4 12h16M12 4v16",
  x: "M6 6l12 12M6 18 18 6",
  copy: "M8 8h13v13H8zM4 16H3V3h13v1",
  layers: "m2 8 10-5 10 5-10 5zM2 12l10 5 10-5M2 16l10 5 10-5",
  check: "M4 13l5 5L20 6",
  edit: "M4 16 17 3l4 4L8 20l-5 1zM14 6l4 4",
  eye: "M2 12Q12-3 22 12 12 27 2 12ZM9 12a3 3 0 1 0 6 0 3 3 0 1 0-6 0",
  save: "M4 3h13l4 4v14H4zM8 3v6h8V3M8 21v-7h9v7",
};
const icon = (k) =>
  '<i><svg aria-hidden="true" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><path d="' +
  glyphs[k] +
  '"/></svg></i>';
document.querySelectorAll("[data-icon]").forEach((i) => (i.outerHTML = icon(i.dataset.icon)));
const escapeText = (s) =>
  String(s)
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;")
    .replaceAll('"', "&quot;");
const pages = ["workspace", "layouts", "shortcuts", "preferences"];
const title = (s) => s[0].toUpperCase() + s.slice(1);
$("nav").innerHTML = pages
  .map(
    (k) =>
      '<button class="navitem" title="' +
      title(k) +
      '" onclick="navigate(\'' +
      k +
      "')\">" +
      icon(k) +
      title(k) +
      "</button>",
  )
  .join("");
let state,
  draft,
  editing = null,
  page = "workspace",
  timer,
  drag,
  recording = -1,
  keys;
function send(cmd, args = {}) {
  window.ipc.postMessage(JSON.stringify({ cmd, ...args }));
}
function toast(note) {
  $("toast").textContent = note;
  $("toast").hidden = false;
  clearTimeout(timer);
  timer = setTimeout(() => ($("toast").hidden = true), 3700);
}
function navigate(k) {
  if (recording >= 0) record(-1);
  page = k;
  recording = -1;
  pages.forEach((p, i) => {
    $(p).hidden = p !== k;
    $("nav").children[i].classList.toggle("active", p === k);
  });
  $("title").textContent = title(k);
  document.querySelector("main").scrollTop = 0;
  if (state) {
    if (k === "layouts") layouts();
    if (k === "shortcuts") shortcuts();
    if (k === "preferences") prefs();
    if (k === "workspace") draw();
  }
}
function ask(q, detail, action, callback, input = false) {
  $("question").textContent = q;
  $("detail").textContent = detail;
  $("confirm").textContent = action;
  $("name").hidden = !input;
  $("name").required = input;
  $("name").value = "";
  const dlg = $("dialog");
  dlg.returnValue = "";
  dlg.onclose = () => {
    if (dlg.returnValue === "ok") callback($("name").value);
  };
  dlg.showModal();
  if (input) $("name").focus();
  else dlg.querySelector("button").focus();
}
function receive(s) {
  const changed = JSON.stringify(s.screens) !== JSON.stringify(state?.screens);
  state = s;
  $("version").textContent = "Matte  /  " + s.version;
  $("alert").hidden = !s.failed.length;
  $("alert").textContent =
    "Shortcut unavailable — " + s.failed.join(", ") + ". Choose another under Shortcuts.";
  $("bk").textContent = s.settings.keys[1];
  $("blackout").title = "Press Esc or double-click to exit";
  if (changed) {
    $("screen").innerHTML = s.screens
      .map((_, i) => '<option value="' + i + '">Display ' + (i + 1) + "</option>")
      .join("");
  }
  if (s.error) toast(s.error);
  if (s.reply?.chord && recording >= 0) {
    keys[recording] = s.reply.chord;
    record(-1);
  }
  if (s.reply?.note) toast(s.reply.note);
  if (
    changed ||
    !draft ||
    (!s.error && ["apply", "restore", "import", "clear", "close", "ready"].includes(s.cmd)) ||
    (editing !== null && ["sync", "key", "lock"].includes(s.cmd))
  )
    resetDraft();
  if (s.reply?.path) draft.image = s.reply.path;
  if (s.reply?.edit != null) editMask(s.reply.edit);
  if (s.cmd === "restore" && !s.error) navigate("workspace");
  if (page === "preferences" && ["import", "prefs"].includes(s.cmd)) prefs();
  if (page === "preferences" && s.cmd === "startup") $("startup").checked = s.startup;
  if (page === "shortcuts" && s.cmd === "prefs" && !s.error) shortcuts();
  if (page === "layouts") layouts();
  list();
  draw();
}
window.addEventListener("blur", () => {
  if (recording >= 0) record(-1);
});
const colors = ["#000000", "#35353a", "#f5f3ee", "#203553", "#703349"];
colors.forEach((c) => {
  const b = document.createElement("button");
  b.className = "swatch";
  b.style.background = c;
  b.title = c;
  b.onclick = () => {
    draft.color = c;
    clearImage();
  };
  $("palette").insertBefore(b, $("palette").querySelector("label"));
});
function clearImage() {
  draft.image = "";
  draw();
}
function screenRect() {
  return state.screens[+$("screen").value] || state.screens[0];
}
function resetDraft() {
  editing = null;
  draft = { ...state.settings.default };
  centerMask();
}
function centerMask() {
  const [x, y, w, h] = screenRect();
  draft.x = x + Math.round((w - draft.width) / 2);
  draft.y = y + Math.round((h - draft.height) / 2);
  draw();
}
function editMask(i) {
  editing = i;
  draft = { ...state.masks[i] };
  $("screen").value = Math.max(
    0,
    state.screens.findIndex(
      ([x, y, w, h]) =>
        draft.x + draft.width / 2 >= x &&
        draft.y + draft.height / 2 >= y &&
        draft.x + draft.width / 2 < x + w &&
        draft.y + draft.height / 2 < y + h,
    ),
  );
  navigate("workspace");
}
function submitMask() {
  send(editing === null ? "new" : "apply", {
    screen: +$("screen").value,
    mask: draft,
    placed: true,
    index: editing,
  });
}
function draw() {
  if (!draft || !state.screens.length) return;
  const [x, y, w, h] = screenRect(),
    stage = $("stage"),
    scale = Math.min(stage.clientWidth / w, stage.clientHeight / h);
  const style = (m) =>
    "left:" +
    ((m.x - x) / w) * 100 +
    "%;top:" +
    ((m.y - y) / h) * 100 +
    "%;width:" +
    (m.width / w) * 100 +
    "%;height:" +
    (m.height / h) * 100 +
    "%;";
  draft.width = Math.min(w, draft.width);
  draft.height = Math.min(h, draft.height);
  draft.x = Math.max(x, Math.min(x + w - draft.width, Math.round(draft.x)));
  draft.y = Math.max(y, Math.min(y + h - draft.height, Math.round(draft.y)));
  $("display").style.cssText = "width:" + w * scale + "px;height:" + h * scale + "px";
  $("resolution").textContent = w + " × " + h;
  $("coords").textContent = "X " + draft.x + "   Y " + draft.y;
  $("sample").style.cssText = style(draft);
  $("fill").style.background = draft.image
    ? "repeating-linear-gradient(45deg,#222,#222 6px,#444 6px,#444 12px)"
    : draft.color;
  $("fill").style.opacity = draft.opacity / 100;
  $("ghosts").innerHTML = state.hidden
    ? ""
    : state.masks
        .map((m, i) =>
          i === editing
            ? ""
            : '<div class="ghost" style="' +
              style(m) +
              "background:" +
              m.color +
              ";opacity:" +
              m.opacity / 100 +
              '"></div>',
        )
        .join("");
  for (const k of ["width", "height", "opacity", "color"])
    if (document.activeElement !== $(k)) $(k).value = draft[k];
  $("locked").checked = draft.locked;
  $("value").value = draft.opacity + "%";
  [...document.querySelectorAll(".swatch,.custom")].forEach((b, i) =>
    b.classList.toggle(
      "on",
      !draft.image && (colors.indexOf(draft.color) === i || (i === 5 && !colors.includes(draft.color))),
    ),
  );
  $("image").innerHTML = icon(draft.image ? "x" : "image");
  $("image").title = draft.image ? "Remove image — " + draft.image : "Choose image";
  $("cancel").hidden = editing === null;
  $("mode").textContent = editing === null ? "New mask" : "Mask " + (editing + 1);
  $("create").innerHTML =
    editing === null ? icon("plus") + "Create mask" : icon("check") + "Apply changes";
}
$("screen").onchange = centerMask;
for (const k of ["width", "height"])
  $(k).onchange = (e) => {
    draft[k] = Math.round(Math.max(32, Math.min(+e.target.value, screenRect()[k === "width" ? 2 : 3])));
    e.target.value = draft[k];
    draw();
  };
$("opacity").oninput = (e) => {
  draft.opacity = +e.target.value;
  draw();
};
$("locked").onchange = (e) => (draft.locked = e.target.checked);
$("color").oninput = (e) => {
  draft.color = e.target.value;
  clearImage();
};
$("sample").onpointerdown = (e) => {
  e.currentTarget.setPointerCapture(e.pointerId);
  drag = { x: e.clientX, y: e.clientY, m: { ...draft } };
};
$("sample").onlostpointercapture = () => (drag = null);
$("sample").onpointermove = (e) => {
  if (!drag) return;
  const scale = screenRect()[2] / $("display").clientWidth;
  draft.x = drag.m.x + (e.clientX - drag.x) * scale;
  draft.y = drag.m.y + (e.clientY - drag.y) * scale;
  draw();
};
$("sample").onkeydown = (e) => {
  const d = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] }[e.key];
  if (d) {
    e.preventDefault();
    draft.x += d[0] * (e.shiftKey ? 10 : 1);
    draft.y += d[1] * (e.shiftKey ? 10 : 1);
    draw();
  }
};
new ResizeObserver(draw).observe($("stage"));
function list() {
  const n = state.masks.length;
  $("count").textContent = n;
  $("actions").innerHTML = n
    ? "<button onclick=\"send('hide')\">" +
      icon("eye") +
      (state.hidden ? "Show all" : "Hide all") +
      '</button><button onclick="saveLayout()">' +
      icon("save") +
      'Save layout</button><button onclick="clearAll()">Clear</button>'
    : "";
  $("masks").innerHTML =
    state.masks
      .map(
        (m, i) =>
          '<div class="row"><div class="chip" style="background:' +
          m.color +
          '">' +
          (m.image ? icon("image") : "") +
          "</div><div><strong>Mask " +
          (i + 1) +
          "</strong> " +
          (state.hidden ? " · Hidden" : "") +
          '<div class="meta">' +
          m.width +
          " × " +
          m.height +
          " · " +
          m.opacity +
          '%</div></div><div class="right"><button title="Toggle click through" onclick="send(\'lock\',{index:' +
          i +
          '})">' +
          icon(m.locked ? "lock" : "unlock") +
          (m.locked ? "Locked" : "Unlocked") +
          '</button><button title="Edit" onclick="editMask(' +
          i +
          ')">' +
          icon("edit") +
          'Edit</button><button class="icon" title="Duplicate" onclick="send(\'duplicate\',{index:' +
          i +
          '})">' +
          icon("copy") +
          '</button><button class="icon" title="Close mask" onclick="send(\'close\',{index:' +
          i +
          '})">' +
          icon("x") +
          "</button></div></div>",
      )
      .join("") ||
    '<div class="empty">' +
      icon("layers") +
      "<div><strong>No active masks</strong><p>Create a mask above or press <kbd>" +
      escapeText(state.settings.keys[0]) +
      "</kbd></p></div></div>";
}
function saveLayout() {
  ask(
    "Save layout",
    "Save every active mask, including position and lock state.",
    "Save",
    (name) => send("save", { name }),
    true,
  );
}
function clearAll() {
  ask("Clear all masks?", "Saved layouts will stay available.", "Clear", () => send("clear"));
}
function restore(id) {
  const fn = () => send("restore", { id });
  if (state.masks.length) ask("Load layout?", "This replaces all active masks.", "Load", fn);
  else fn();
}
function removeLayout(id) {
  ask("Delete layout?", state.settings.layouts[id].name, "Delete", () => send("delete", { id }));
}
function layouts() {
  $("layouts").innerHTML =
    '<div class="line intro"><p>Keep positions, colors and lock states together.</p><button class="accent right" onclick="saveLayout()" ' +
    (state.masks.length ? "" : "disabled") +
    ">Save current layout</button></div>" +
    (state.settings.layouts
      .map(
        (l, i) =>
          '<div class="row">' +
          icon("layers") +
          "<div><strong>" +
          escapeText(l.name) +
          "</strong><p>" +
          l.masks.length +
          " mask" +
          (l.masks.length === 1 ? "" : "s") +
          '</p></div><div class="right"><button onclick="restore(' +
          i +
          ')">Load</button><button class="icon" title="Delete layout" onclick="removeLayout(' +
          i +
          ')">' +
          icon("x") +
          "</button></div></div>",
      )
      .join("") ||
      '<div class="empty">' +
        icon("layouts") +
        "Create a mask in Workspace to save your first layout.</div>");
}
function shortcuts() {
  keys = [...state.settings.keys];
  recording = -1;
  $("shortcuts").innerHTML =
    '<p class="intro">Select a shortcut and press a new combination. Use Esc to cancel recording.</p><div class="box">' +
    [
      "Create mask",
      "Toggle blackout",
      "Close last mask",
      "Lock or edit last mask",
      "Open Matte",
      "Hide or show all masks",
    ]
      .map(
        (name, i) =>
          '<div class="line">' +
          name +
          '<button class="rec" onclick="record(' +
          i +
          ')"></button></div>',
      )
      .join("") +
    '</div><div class="line"><button onclick="resetKeys()">Restore defaults</button><button class="accent right" onclick="saveKeys()">Save shortcuts</button></div>';
  record(-1);
}
function record(i) {
  if (i >= 0 !== recording >= 0) send("record", { enable: i >= 0 });
  recording = i;
  document.querySelectorAll(".rec").forEach((b, j) => {
    b.textContent = i === j ? "Press keys…" : keys[j];
    b.classList.toggle("focus", i === j);
  });
}
function resetKeys() {
  keys = [..."OFELSH"].map((c) => "Ctrl+Alt+Shift+" + c);
  record(-1);
}
function saveKeys() {
  record(-1);
  send("prefs", { settings: { ...state.settings, keys } });
}
window.addEventListener(
  "keydown",
  (e) => {
    if (recording < 0) return;
    e.preventDefault();
    e.stopPropagation();
    if (e.key === "Escape") return record(-1);
    const k = e.code.replace(/^(Key|Digit)/, "");
    if (!/^([A-Z0-9]|F([1-9]|1[0-9]|2[0-4]))$/.test(k)) return;
    const mods = [
      e.ctrlKey && "Ctrl",
      e.altKey && "Alt",
      e.shiftKey && "Shift",
      e.metaKey && "Win",
    ].filter(Boolean);
    if (!mods.length) return toast("Include a modifier such as Ctrl or Alt.");
    keys[recording] = [...mods, k].join("+");
    record(-1);
  },
  true,
);
function prefs() {
  const s = state.settings;
  const toggle = (k, label, on, extra = "") =>
    '<label class="line">' +
    label +
    '<input type="checkbox" id="' +
    k +
    '" ' +
    (on ? "checked" : "") +
    " " +
    extra +
    "></label>";
  $("preferences").innerHTML =
    '<div class="box"><h2>Blackout</h2><p>Press Esc, double-click or right-click to exit. Turn off full coverage to blank only the display under the pointer.</p>' +
    toggle("all", "Cover all displays", s.all) +
    toggle("cursor", "Hide pointer", s.cursor) +
    '<label class="line">Timer in minutes (0 for no timer)<input id="minutes" type="number" min="0" max="1440" value="' +
    s.minutes +
    '"></label></div>' +
    '<div class="box"><h2>System tray</h2><p>Close or minimize to keep Matte running in the tray. Launch at sign-in always starts in the tray.</p>' +
    toggle(
      "startup",
      "Launch at sign-in",
      state.startup,
      "onchange=\"send('startup',{enable:this.checked})\"",
    ) +
    toggle("minimized", "Start minimized when opened manually", s.minimized) +
    "</div>" +
    '<div class="box"><h2>Shortcut exclusions</h2><div class="line">Ignore shortcuts when these apps are<select class="field" id="running"><option>Focused</option><option ' +
    (s.running ? "selected" : "") +
    '>Running</option></select></div><input type="text" id="blocked" aria-label="Excluded executables" placeholder="game.exe, editor.exe"></div>' +
    '<div class="line"><button onclick="legacy()">Import from NoirShield</button><button class="accent right" onclick="savePrefs()">Save preferences</button></div>';
  $("blocked").value = s.blocked;
}
function savePrefs() {
  const s = { ...state.settings };
  for (const k of ["all", "cursor", "minimized"]) s[k] = $(k).checked;
  s.minutes = +$("minutes").value;
  if (!Number.isInteger(s.minutes) || s.minutes < 0 || s.minutes > 1440)
    return toast("Enter 0–1440 minutes.");
  s.blocked = $("blocked").value;
  s.running = $("running").selectedIndex === 1;
  send("prefs", { settings: s });
}
function legacy() {
  ask(
    "Import preferences?",
    "Replace mask defaults, shortcuts, exclusions and display preferences from NoirShield. Saved layouts and sign-in settings stay unchanged.",
    "Import",
    () => send("import"),
  );
}
let seed = 271;
const random = () => {
  seed = (seed * 16807) % 2147483647;
  return seed / 2147483647;
};
let trees = "";
for (let x = 0; x <= 800; x += 3 + random() * 6) {
  const y = 405 - 64 * Math.pow(Math.abs(x - 420) / 420, 2) + 8 * Math.sin(x / 37),
    h = (8 + random() * 41) * (1 + Math.abs(x - 420) / 400);
  trees +=
    "M" +
    x +
    " " +
    (y - h) +
    "l" +
    -h * 0.16 +
    " " +
    h +
    "h" +
    h * 0.32 +
    "zM" +
    (x - 6) +
    " " +
    (y - 6) +
    "h12v120H" +
    (x - 6) +
    "Z";
}
$("pines").setAttribute("d", trees);
navigate("workspace");
send("ready");
