#![windows_subsystem = "windows"]
mod model;
mod motion;
mod shortcuts;
use motion::Motion;
mod native;
use model::*;
use native::*;
use raw_window_handle::{HandleError, HasWindowHandle, Win32WindowHandle, WindowHandle};
use serde_json::{json, Value};
use std::{fs, num::NonZeroIsize, path::PathBuf, ptr::null_mut};
use winreg::{enums::HKEY_CURRENT_USER, RegKey};
use wry::{WebViewBuilder, WebViewBuilderExtWindows};

struct Host(HWND);
impl HasWindowHandle for Host {
    fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
        let raw = Win32WindowHandle::new(
            NonZeroIsize::new(self.0 as isize).ok_or(HandleError::Unavailable)?,
        );
        // The host window lives until after the WebView has been dropped.
        Ok(unsafe { WindowHandle::borrow_raw(raw.into()) })
    }
}
const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
fn startup() -> bool {
    RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey(RUN)
        .and_then(|k| k.get_value::<String, _>("Matte"))
        .is_ok()
}
fn set_startup(enabled: bool) -> std::io::Result<()> {
    let (k, _) = RegKey::predef(HKEY_CURRENT_USER).create_subkey(RUN)?;
    if enabled {
        k.set_value(
            "Matte",
            &format!(r#""{}" --tray"#, std::env::current_exe()?.display()),
        )
    } else if startup() {
        k.delete_value("Matte")
    } else {
        Ok(())
    }
}
struct App {
    h: HWND,
    file: PathBuf,
    settings: Settings,
    masks: Vec<Window>,
    blackout: Vec<Window>,
    hidden: bool,
    failed: Vec<String>,
    last: HWND,
    recording: bool,
    motion: Motion,
}
impl App {
    fn save(&mut self, s: Settings) -> Fallible<()> {
        s.validate()?;
        let change = s.keys != self.settings.keys;
        if change {
            let failed = hotkeys(self.h, &s);
            if !failed.is_empty() {
                self.failed = hotkeys(self.h, &self.settings);
                return Err(format!("Unavailable shortcut(s) — {}", failed.join(", ")));
            }
        }
        if let Err(e) = s.save(&self.file) {
            if change {
                self.failed = hotkeys(self.h, &self.settings);
            }
            return Err(e);
        }
        if change {
            self.failed.clear();
        }
        self.settings = s;
        Ok(())
    }
    fn snapshot(&self) -> Vec<Mask> {
        self.masks.iter().map(|m| m.spec.clone()).collect()
    }
    fn hide(&mut self, on: bool) {
        self.hidden = on;
        for win in &self.masks {
            self.motion.show(win, !on, self.settings.animate_masks)
        }
    }
    fn add(&mut self, m: Mask) -> Fallible<()> {
        if self.masks.len() >= LIMIT {
            return Err("Up to 32 masks can be open.".into());
        }
        let win = Window::create(m, None)?;
        if self.hidden {
            self.hide(false)
        }
        self.motion.show(&win, true, self.settings.animate_masks);
        self.masks.push(win);
        Ok(())
    }
    fn end(&mut self) {
        unsafe {
            if self.blackout.is_empty() {
                return;
            }
            KillTimer(self.h, 8);
            UnregisterHotKey(self.h, 8);
            self.motion.retire(
                std::mem::take(&mut self.blackout),
                self.settings.animate_blackout,
            );
            if IsWindow(self.last) != 0 {
                SetForegroundWindow(self.last);
            }
        }
    }
    fn black(&mut self) -> Fallible<()> {
        unsafe {
            if !self.blackout.is_empty() {
                self.end();
                return Ok(());
            }
            let pt = pointer();
            let screens = if self.settings.all {
                displays()
            } else {
                vec![nearest(pt.x, pt.y)]
            };
            let mut wins = vec![];
            for (x, y, width, height) in screens {
                wins.push(Window::create(
                    Mask {
                        x,
                        y,
                        width,
                        height,
                        ..Mask::default()
                    },
                    Some(self.settings.cursor),
                )?)
            }
            if wins.is_empty() {
                return Err("No display found.".into());
            }
            if self.settings.minutes > 0
                && SetTimer(self.h, 8, self.settings.minutes as u32 * 60000, None) == 0
            {
                return Err("Could not start timer.".into());
            }
            self.last = GetForegroundWindow();
            RegisterHotKey(self.h, 8, MOD_NOREPEAT, VK_ESCAPE as _);
            for win in &wins {
                self.motion.show(win, true, self.settings.animate_blackout)
            }
            SetForegroundWindow(wins[0].h);
            if self.settings.cursor {
                SetCursor(null_mut());
            }
            self.blackout = wins;
            Ok(())
        }
    }
    fn command(&mut self, v: Value) -> Fallible<Value> {
        for m in &mut self.masks {
            m.sync()
        }
        let mut cmd = v["cmd"].as_str().unwrap_or_default();
        let id = v["id"].as_u64().unwrap_or(0) as usize;
        let mut index = v["index"]
            .as_u64()
            .map(|i| i as usize)
            .unwrap_or_else(|| self.masks.len().saturating_sub(1));
        if let Some(h) = v["window"].as_u64().filter(|_| cmd != "end") {
            index = self
                .masks
                .iter()
                .position(|w| w.h as u64 == h)
                .ok_or("Mask already closed.")?
        }
        if cmd == "key" {
            if id == 8 || (id == 2 && !self.blackout.is_empty()) {
                self.end();
                return Ok(Value::Null);
            }
            if self.recording && (1..=6).contains(&id) && unsafe { GetForegroundWindow() == self.h }
            {
                if v["mouse"] == true {
                    return Ok(Value::Null);
                }
                return Ok(json!({"chord":self.settings.keys[id-1]}));
            }
            if blocked(&self.settings) {
                return Ok(Value::Null);
            }
            cmd = ["", "new", "black", "close", "lock", "open", "hide"]
                .get(id)
                .copied()
                .unwrap_or_default();
        }
        let mut s = self.settings.clone();
        let mut reply = Value::Null;
        if !self.blackout.is_empty()
            && !matches!(cmd, "end" | "black" | "quit" | "display" | "open")
        {
            return Ok(reply);
        }
        match cmd {
            "tutorial" => {
                s.tutorial_seen = true;
                self.save(s)?;
            }
            "record" => self.recording = v["enable"] == true,
            "ready" | "sync" => {}
            "display" => {
                self.end();
                for w in &mut self.masks {
                    let mut m = w.spec.clone();
                    m.fit(nearest(m.x + m.width / 2, m.y + m.height / 2));
                    w.apply(m)?;
                }
            }
            "open" => {
                self.end();
                show(self.h)
            }
            "quit" => {
                self.end();
                unsafe {
                    PostQuitMessage(0);
                }
            }
            "black" => self.black()?,
            "end" => self.end(),
            "new" => {
                let mut m = if v["mask"].is_object() {
                    serde_json::from_value(v["mask"].clone()).map_err(|e| e.to_string())?
                } else {
                    s.default.clone()
                };
                m.validate()?;
                let pt = pointer();
                let a = displays()
                    .get(v["screen"].as_u64().unwrap_or(u64::MAX) as usize)
                    .copied()
                    .unwrap_or_else(|| nearest(pt.x, pt.y));
                if v["placed"] != true {
                    let offset = (self.masks.len() % 6) as i32 * 24;
                    m.x = a.0 + (a.2 - m.width) / 2 + offset;
                    m.y = a.1 + (a.3 - m.height) / 2 + offset;
                }
                m.fit(a);
                self.add(m)?;
            }
            "hide" => self.hide(!self.hidden),
            "clear" => {
                self.motion.retire(
                    std::mem::take(&mut self.masks),
                    self.settings.animate_masks.unless_hidden(self.hidden),
                );
                self.hidden = false;
            }
            "close" => {
                if index < self.masks.len() {
                    self.motion.retire(
                        vec![self.masks.remove(index)],
                        self.settings.animate_masks.unless_hidden(self.hidden),
                    );
                }
                if self.masks.is_empty() {
                    self.hidden = false;
                }
            }
            "edit" => {
                show(self.h);
                reply = json!({"edit":index});
            }
            "lock" | "apply" | "image" | "solid" | "half" | "full" | "duplicate" => {
                let Some(win) = self.masks.get_mut(index) else {
                    return Ok(reply);
                };
                let mut m = win.spec.clone();
                match cmd {
                    "lock" => m.locked = !m.locked,
                    "image" => {
                        if let Some(path) = pick(win.h) {
                            m.image = path
                        } else {
                            return Ok(reply);
                        }
                    }
                    "solid" => {
                        m.color = "#000000".into();
                        m.image.clear()
                    }
                    "half" => m.opacity = 50,
                    "full" => m.opacity = 100,
                    "duplicate" => {
                        m.x += 24;
                        m.y += 24;
                        m.fit(nearest(m.x, m.y));
                        self.add(m)?;
                        return Ok(reply);
                    }
                    _ => {
                        m = serde_json::from_value(v["mask"].clone()).map_err(|e| e.to_string())?
                    }
                }
                win.apply(m)?;
            }
            "pick" => {
                if let Some(path) = pick(self.h) {
                    reply = json!({"path":path})
                }
            }
            "default" => {
                s.default = serde_json::from_value(v["mask"].clone()).map_err(|e| e.to_string())?;
                self.save(s)?;
                reply = json!({"note":"Defaults saved"})
            }
            "prefs" => {
                let mut new: Settings =
                    serde_json::from_value(v["settings"].clone()).map_err(|e| e.to_string())?;
                new.layouts = s.layouts;
                new.default = s.default;
                new.tutorial_seen = s.tutorial_seen;
                self.save(new)?;
                reply = json!({"note":"Settings saved"})
            }
            "startup" => set_startup(v["enable"] == true).map_err(|e| e.to_string())?,
            "import" => {
                let legacy = self
                    .file
                    .parent()
                    .and_then(|p| p.parent())
                    .ok_or("No local profile.")?
                    .join("NoirShield/settings.json");
                s.import(
                    &fs::read_to_string(legacy)
                        .map_err(|_| "Could not read NoirShield settings.")?,
                )?;
                let changed = s.keys != self.settings.keys;
                let conflicts = changed && !hotkeys(self.h, &s).is_empty();
                if changed {
                    self.failed = hotkeys(self.h, &self.settings);
                }
                if conflicts {
                    s.keys = self.settings.keys.clone();
                }
                self.save(s)?;
                reply = json!({"note":if conflicts{"Imported preferences. Kept current shortcuts due to a conflict."}else{"Preferences imported"}})
            }
            "save" => {
                let name = v["name"].as_str().unwrap_or("").trim();
                if name.is_empty() || name.chars().count() > 48 {
                    return Err("Enter a name up to 48 characters.".into());
                }
                if s.layouts.iter().any(|l| l.name.eq_ignore_ascii_case(name)) {
                    return Err("That layout name is taken.".into());
                }
                s.layouts.push(Layout {
                    name: name.into(),
                    masks: self.snapshot(),
                });
                self.save(s)?;
                reply = json!({"note":"Layout saved"})
            }
            "delete" if id < s.layouts.len() => {
                s.layouts.remove(id);
                self.save(s)?;
            }
            "restore" if id < s.layouts.len() => {
                let mut wins = vec![];
                for mut m in s.layouts[id].masks.clone() {
                    m.fit(nearest(m.x + m.width / 2, m.y + m.height / 2));
                    wins.push(Window::create(m, None)?)
                }
                self.motion.retire(
                    std::mem::replace(&mut self.masks, wins),
                    self.settings.animate_masks.unless_hidden(self.hidden),
                );
                self.hide(false);
            }
            _ => return Err("Unknown command.".into()),
        }
        Ok(reply)
    }
}
fn run() -> Fallible<()> {
    let h = init()?;
    if h.is_null() {
        return Ok(());
    }
    let dir =
        PathBuf::from(std::env::var_os("LOCALAPPDATA").ok_or("No local profile")?).join("Matte");
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let file = dir.join("settings.json");
    let settings =
        Settings::load(&file).map_err(|e| format!("Cannot open {}\n{e}", file.display()))?;
    let host = Host(h);
    let mut context = wry::WebContext::new(Some(dir.join("WebView")));
    let page = include_str!("../ui/index.html")
        .replace("/*CSS*/", include_str!("../ui/style.css"))
        .replace("/*JS*/", include_str!("../ui/app.js"))
        .replace("<!--MARK-->", include_str!("../assets/mark.svg"));
    // WebView2 uses an internal URI for NavigateToString. Only the initial page may load.
    let first_navigation = std::cell::Cell::new(true);
    let view = WebViewBuilder::new_with_web_context(&mut context)
        .with_background_color((21, 21, 23, 255))
        .with_html(page)
        .with_navigation_handler(move |_| first_navigation.replace(false))
        .with_new_window_req_handler(|_, _| wry::NewWindowResponse::Deny)
        .with_browser_accelerator_keys(false)
        .with_back_forward_navigation_gestures(false)
        .with_default_context_menus(false)
        .with_ipc_handler(|req| {
            if let Ok(event) = serde_json::from_str(req.body()) {
                send(event)
            }
        })
        .build(&host)
        .map_err(|e| {
            format!("Unable to open the control panel. Check Microsoft Edge WebView2 Runtime.\n{e}")
        })?;
    let failed = hotkeys(h, &settings);
    let mut app = App {
        h,
        file,
        settings,
        masks: vec![],
        blackout: vec![],
        hidden: false,
        failed,
        last: null_mut(),
        recording: false,
        motion: Motion::default(),
    };
    if !tray(h, true) {
        return Err("Windows could not create the Matte tray icon.".into());
    }
    if !app.failed.is_empty()
        || !(app.settings.minimized || std::env::args().any(|a| a == "--tray"))
    {
        show(h)
    }
    unsafe {
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            if msg.message == WM_TIMER && msg.hwnd == h && msg.wParam == 9 {
                if !app.motion.tick(app.masks.iter().chain(app.blackout.iter())) {
                    KillTimer(h, 9);
                }
            } else if msg.message == WAKE && msg.hwnd == h {
                while let Some(event) = next() {
                    let cmd = event["cmd"].clone();
                    let result = app.command(event);
                    if app.motion.pending() && SetTimer(h, 9, 15, None) == 0 {
                        app.motion
                            .finish(app.masks.iter().chain(app.blackout.iter()));
                    }
                    let state = json!({"settings":app.settings,"masks":app.snapshot(),"hidden":app.hidden,"failed":app.failed,"startup":startup(),"screens":displays(),"version":env!("CARGO_PKG_VERSION"),"cmd":cmd,"reply":result.as_ref().ok(),"error":result.as_ref().err()});
                    let _ = view.evaluate_script(&format!("window.receive?.({state})"));
                }
            } else {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
        tray(h, false);
        drop(app);
        drop(view);
        DestroyWindow(h);
    }
    Ok(())
}
fn main() {
    if let Err(e) = run() {
        unsafe {
            MessageBoxW(null_mut(), wide(&e).as_ptr(), TITLE, MB_ICONERROR);
        }
    }
}
