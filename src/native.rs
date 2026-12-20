//! Win32 calls are confined to the UI thread. Window procedures only enqueue
//! commands, so nested modal loops cannot borrow the controller recursively.
use crate::model::*;
use crate::shortcuts::{mouse_action, Binding};
use serde_json::{json, Value};
use std::{
    cell::{Cell, RefCell},
    collections::{HashMap, VecDeque},
    ptr::{null, null_mut},
};
use windows_sys::Win32::UI::Input::*;
pub use windows_sys::{
    core::w,
    Win32::{
        Foundation::*,
        Graphics::{Dwm::*, Gdi::*},
        System::{Diagnostics::ToolHelp::*, LibraryLoader::*, Threading::*},
        UI::{
            Controls::Dialogs::*, HiDpi::*, Input::KeyboardAndMouse::*, Shell::*,
            WindowsAndMessaging::*,
        },
    },
};
pub const WAKE: u32 = WM_APP + 1;
const TRAY: u32 = WM_APP + 2;
pub const TITLE: *const u16 = w!("Matte");
pub const CLASS: *const u16 = w!("Matte.Control.v1");
thread_local! {
    static MOUSE:RefCell<Vec<Binding>>=const {RefCell::new(Vec::new())};
    static ROOT:Cell<HWND>=const{Cell::new(null_mut())};
    static TASKBAR:Cell<u32>=const{Cell::new(0)};
    static QUEUE:RefCell<VecDeque<Value>>=const{RefCell::new(VecDeque::new())};
    static PAINT:RefCell<HashMap<usize,Surface>>=RefCell::new(HashMap::new());
}
pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
fn string(s: &[u16]) -> String {
    String::from_utf16_lossy(s.split(|v| *v == 0).next().unwrap_or_default())
}
pub fn send(v: Value) {
    QUEUE.with_borrow_mut(|q| q.push_back(v));
    unsafe {
        PostMessageW(ROOT.get(), WAKE, 0, 0);
    }
}
pub fn next() -> Option<Value> {
    QUEUE.with_borrow_mut(|q| q.pop_front())
}
pub fn show(h: HWND) {
    unsafe {
        ShowWindow(
            h,
            if IsIconic(h) != 0 {
                SW_RESTORE
            } else {
                SW_SHOW
            },
        );
        SetForegroundWindow(h);
    }
}
pub fn bounds(h: HWND) -> RECT {
    unsafe {
        let mut r = RECT::default();
        GetWindowRect(h, &mut r);
        r
    }
}
pub type Area = (i32, i32, i32, i32);
pub fn displays() -> Vec<Area> {
    unsafe extern "system" fn add(_: HMONITOR, _: HDC, r: *mut RECT, p: LPARAM) -> i32 {
        let r = *r;
        (*(p as *mut Vec<Area>)).push((r.left, r.top, r.right - r.left, r.bottom - r.top));
        1
    }
    let mut v = Vec::new();
    unsafe {
        EnumDisplayMonitors(null_mut(), null(), Some(add), &mut v as *mut _ as isize);
    }
    v.sort_by_key(|&(x, y, _, _)| (x != 0 || y != 0, x, y));
    v
}
pub fn pointer() -> POINT {
    let mut pt = POINT::default();
    unsafe {
        GetCursorPos(&mut pt);
    }
    pt
}
pub fn nearest(x: i32, y: i32) -> Area {
    unsafe {
        let mut info = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as _,
            ..Default::default()
        };
        GetMonitorInfoW(
            MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONEAREST),
            &mut info,
        );
        let r = info.rcMonitor;
        (r.left, r.top, r.right - r.left, r.bottom - r.top)
    }
}
pub fn blocked(s: &Settings) -> bool {
    unsafe {
        if s.blocked.trim().is_empty() {
            return false;
        }
        if s.running {
            let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
            if snap == INVALID_HANDLE_VALUE {
                return false;
            }
            let mut p = PROCESSENTRY32W {
                dwSize: std::mem::size_of::<PROCESSENTRY32W>() as _,
                ..Default::default()
            };
            let mut more = Process32FirstW(snap, &mut p);
            while more != 0 && !s.matches(&string(&p.szExeFile)) {
                more = Process32NextW(snap, &mut p);
            }
            CloseHandle(snap);
            more != 0
        } else {
            let mut pid = 0;
            GetWindowThreadProcessId(GetForegroundWindow(), &mut pid);
            let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
            if h.is_null() {
                return false;
            }
            let mut buf = [0; 32768];
            let mut n = buf.len() as u32;
            let ok = QueryFullProcessImageNameW(h, 0, buf.as_mut_ptr(), &mut n);
            CloseHandle(h);
            ok != 0 && s.matches(string(&buf).rsplit('\\').next().unwrap_or_default())
        }
    }
}
pub fn pick(h: HWND) -> Option<String> {
    unsafe {
        let mut path = [0; 32768];
        let filter = wide("Pictures\0*.png;*.jpg;*.jpeg;*.webp;*.bmp\0");
        let mut dlg = OPENFILENAMEW {
            lStructSize: std::mem::size_of::<OPENFILENAMEW>() as _,
            hwndOwner: h,
            lpstrFilter: filter.as_ptr(),
            lpstrFile: path.as_mut_ptr(),
            nMaxFile: path.len() as _,
            Flags: OFN_FILEMUSTEXIST | OFN_NOCHANGEDIR | OFN_EXPLORER,
            ..Default::default()
        };
        (GetOpenFileNameW(&mut dlg) != 0).then(|| string(&path))
    }
}
// Subscribe only while a mouse shortcut exists. Ignore motion and release packets.
unsafe fn mouse_event(l: LPARAM) {
    let mut input = RAWINPUT::default();
    let mut bytes = size_of::<RAWINPUT>() as u32;
    if GetRawInputData(
        l as _,
        RID_INPUT,
        &mut input as *mut _ as _,
        &mut bytes,
        size_of::<RAWINPUTHEADER>() as _,
    ) != size_of::<RAWINPUT>() as u32
        || input.header.dwType != RIM_TYPEMOUSE
    {
        return;
    }
    let flags = input.data.mouse.Anonymous.Anonymous.usButtonFlags as u32;
    for (flag, button) in [
        (RI_MOUSE_BUTTON_4_DOWN, 4),
        (RI_MOUSE_BUTTON_5_DOWN, 5),
        (RI_MOUSE_MIDDLE_BUTTON_DOWN, 3),
    ] {
        if flags & flag == 0 {
            continue;
        }
        let down = |k: u32| GetAsyncKeyState(k as i32) < 0;
        let mods = down(18) as u32
            | (down(17) as u32) << 1
            | (down(16) as u32) << 2
            | ((down(91) || down(92)) as u32) << 3;
        if let Some(id) = MOUSE.with_borrow(|b| mouse_action(b, button, mods, down)) {
            send(json!({"cmd":"key","id":id,"mouse":true}))
        }
    }
}
pub fn hotkeys(h: HWND, settings: &Settings) -> Vec<String> {
    unsafe {
        for i in 1..=6 {
            UnregisterHotKey(h, i);
        }
        let mut failed = vec![];
        let bindings: Vec<_> = settings
            .keys
            .iter()
            .map(|s| shortcut(s).unwrap_or_default())
            .collect();
        let active = bindings.iter().any(|b| b.2 != 0);
        let was_active = MOUSE.with_borrow(|b| b.iter().any(|k| k.2 != 0));
        let device = RAWINPUTDEVICE {
            usUsagePage: 1,
            usUsage: 2,
            dwFlags: if active {
                RIDEV_INPUTSINK
            } else {
                RIDEV_REMOVE
            },
            hwndTarget: if active { h } else { null_mut() },
        };
        let mouse_ok = active == was_active
            || RegisterRawInputDevices(&device, 1, size_of::<RAWINPUTDEVICE>() as _) != 0;
        if mouse_ok {
            MOUSE.with_borrow_mut(|b| *b = bindings);
        }

        for (i, k) in settings.keys.iter().enumerate() {
            if let Ok((mods, key, mouse)) = shortcut(k) {
                if (mouse != 0 && mouse_ok)
                    || (mouse == 0
                        && RegisterHotKey(h, i as i32 + 1, mods | MOD_NOREPEAT, key) != 0)
                {
                    continue;
                }
            }
            failed.push(k.clone())
        }
        failed
    }
}
pub fn tray(h: HWND, add: bool) -> bool {
    unsafe {
        let mut data = NOTIFYICONDATAW {
            cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as _,
            hWnd: h,
            uID: 1,
            uFlags: NIF_MESSAGE | NIF_TIP | NIF_ICON,
            uCallbackMessage: TRAY,
            hIcon: LoadIconW(GetModuleHandleW(null()), 1 as _),
            ..Default::default()
        };
        data.szTip[..6].copy_from_slice(&wide("Matte"));
        Shell_NotifyIconW(if add { NIM_ADD } else { NIM_DELETE }, &data) != 0
    }
}
fn menu(h: HWND, items: &[&str]) -> u32 {
    unsafe {
        let m = CreatePopupMenu();
        for (i, label) in items.iter().enumerate() {
            AppendMenuW(m, MF_STRING, i + 1, wide(label).as_ptr());
        }
        let p = pointer();
        SetForegroundWindow(h);
        let choice = TrackPopupMenu(m, TPM_RETURNCMD | TPM_RIGHTBUTTON, p.x, p.y, 0, h, null());
        DestroyMenu(m);
        PostMessageW(h, WM_NULL, 0, 0);
        choice as _
    }
}
unsafe extern "system" fn control(h: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match msg {
        WM_CLOSE => {
            ShowWindow(h, SW_HIDE);
            return 0;
        }
        WM_SIZE if w == SIZE_MINIMIZED as usize => {
            ShowWindow(h, SW_HIDE);
        }
        WM_GETMINMAXINFO => {
            let scale = GetDpiForWindow(h).max(96) as i32;
            (*(l as *mut MINMAXINFO)).ptMinTrackSize = POINT {
                x: 760 * scale / 96,
                y: 560 * scale / 96,
            };
            return 0;
        }
        WM_DPICHANGED => {
            let r = *(l as *const RECT);
            SetWindowPos(
                h,
                null_mut(),
                r.left,
                r.top,
                r.right - r.left,
                r.bottom - r.top,
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
            return 0;
        }
        WM_TIMER if w == 8 => send(json!({"cmd":"end"})),
        WM_DISPLAYCHANGE => send(json!({"cmd":"display"})),
        WM_INPUT => mouse_event(l),
        WM_HOTKEY => send(json!({"cmd":"key","id":w})),
        TRAY if l as u32 == WM_LBUTTONUP => show(h),
        TRAY if l as u32 == WM_RBUTTONUP => {
            let choice = menu(
                h,
                &[
                    "Open Matte",
                    "New mask",
                    "Blackout",
                    "Lock / edit last",
                    "Hide / show masks",
                    "Close last",
                    "Quit Matte",
                ],
            );
            if choice > 0 {
                send(
                    json!({"cmd":(["","open","new","black","lock","hide","close","quit"][choice as usize])}),
                )
            }
        }
        _ if msg != 0 && msg == TASKBAR.get() && !tray(h, true) => show(h),
        _ => {}
    }
    DefWindowProcW(h, msg, w, l)
}
pub fn init() -> Fallible<HWND> {
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let old = FindWindowW(CLASS, null());
        if !old.is_null() {
            show(old);
            return Ok(null_mut());
        }
        let instance = GetModuleHandleW(null());
        let mut wc = WNDCLASSW {
            hInstance: instance,
            lpszClassName: CLASS,
            lpfnWndProc: Some(control),
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            hIcon: LoadIconW(instance, 1 as _),
            hbrBackground: GetStockObject(BLACK_BRUSH) as _,
            ..Default::default()
        };
        RegisterClassW(&wc);
        wc.lpfnWndProc = Some(overlay);
        wc.lpszClassName = w!("Matte.Mask");
        wc.style = CS_HREDRAW | CS_VREDRAW | CS_DBLCLKS;
        RegisterClassW(&wc);
        let dpi = GetDpiForSystem() as i32;
        let mut r = RECT::default();
        SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut r as *mut _ as _, 0);
        let ww = (1090 * dpi / 96).min(r.right - r.left);
        let hh = (754 * dpi / 96).min(r.bottom - r.top);
        let h = CreateWindowExW(
            0,
            CLASS,
            TITLE,
            WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN,
            (r.right + r.left - ww) / 2,
            (r.top + r.bottom - hh) / 2,
            ww,
            hh,
            null_mut(),
            null_mut(),
            instance,
            null(),
        );
        if h.is_null() {
            return Err(std::io::Error::last_os_error().to_string());
        }
        ROOT.set(h);
        TASKBAR.set(RegisterWindowMessageW(w!("TaskbarCreated")));
        let dark = 1i32;
        DwmSetWindowAttribute(
            h,
            DWMWA_USE_IMMERSIVE_DARK_MODE as u32,
            &dark as *const _ as _,
            4,
        );
        Ok(h)
    }
}
struct Surface {
    color: u32,
    pixels: Option<image::RgbaImage>,
}
impl Surface {
    fn load(m: &Mask) -> Fallible<Self> {
        m.validate()?;
        let rgb = u32::from_str_radix(&m.color[1..], 16).map_err(|e| e.to_string())?;
        let pixels = if m.image.is_empty() {
            None
        } else {
            let mut reader = image::ImageReader::open(&m.image).map_err(|e| e.to_string())?;
            let mut limits = image::Limits::default();
            limits.max_alloc = Some(96 * 1024 * 1024);
            limits.max_image_width = Some(8192);
            limits.max_image_height = Some(8192);
            reader.limits(limits);
            let mut img = reader.decode().map_err(|e| e.to_string())?.into_rgba8();
            for p in img.pixels_mut() {
                let a = p[3] as u32;
                for j in 0..3 {
                    let bg = (rgb >> (16 - 8 * j)) & 255;
                    p[j] = ((p[j] as u32 * a + bg * (255 - a)) / 255) as u8;
                }
                p.0.swap(0, 2);
            }
            Some(img)
        };
        Ok(Self {
            color: rgb.swap_bytes() >> 8,
            pixels,
        })
    }
    unsafe fn draw(&self, dc: HDC, r: &RECT) {
        let brush = CreateSolidBrush(self.color);
        FillRect(dc, r, brush);
        DeleteObject(brush);
        if let Some(img) = &self.pixels {
            let (w, h) = (img.width() as i32, img.height() as i32);
            let scale = (r.right as f64 / w as f64).max(r.bottom as f64 / h as f64);
            let (dw, dh) = (
                (w as f64 * scale).ceil() as i32,
                (h as f64 * scale).ceil() as i32,
            );
            let info = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: std::mem::size_of::<BITMAPINFOHEADER>() as _,
                    biWidth: w,
                    biHeight: -h,
                    biPlanes: 1,
                    biBitCount: 32,
                    ..Default::default()
                },
                ..Default::default()
            };
            SetStretchBltMode(dc, HALFTONE);
            StretchDIBits(
                dc,
                (r.right - dw) / 2,
                (r.bottom - dh) / 2,
                dw,
                dh,
                0,
                0,
                w,
                h,
                img.as_ptr() as _,
                &info,
                DIB_RGB_COLORS,
                SRCCOPY,
            );
        }
    }
}
const BLACK: isize = 1;
const HIDDEN_CURSOR: isize = 2;
unsafe extern "system" fn overlay(h: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let state = GetWindowLongPtrW(h, GWLP_USERDATA);
    let locked = GetWindowLongW(h, GWL_EXSTYLE) as u32 & WS_EX_TRANSPARENT != 0;
    match msg {
        WM_SETCURSOR if state == HIDDEN_CURSOR => {
            SetCursor(null_mut());
            return 1;
        }
        WM_KEYDOWN if w == VK_ESCAPE as usize && state != 0 => {
            send(json!({"cmd":"end"}));
            return 0;
        }
        WM_LBUTTONDBLCLK | WM_RBUTTONUP if state != 0 => {
            send(json!({"cmd":"end"}));
            return 0;
        }
        WM_CLOSE => {
            send(json!({"cmd":if state!=0{"end"}else{"close"},"window":h as usize}));
            return 0;
        }
        WM_GETMINMAXINFO => {
            (*(l as *mut MINMAXINFO)).ptMinTrackSize = POINT { x: 32, y: 32 };
            return 0;
        }
        WM_NCHITTEST if locked => return HTTRANSPARENT as _,
        WM_NCHITTEST if state == 0 => {
            let r = bounds(h);
            let x = l as i16 as i32;
            let y = (l >> 16) as i16 as i32;
            let i = if x - r.left < 8 {
                0
            } else if r.right - x <= 8 {
                2
            } else {
                1
            };
            let j = if y - r.top < 8 {
                0
            } else if r.bottom - y <= 8 {
                2
            } else {
                1
            };
            return [
                [HTTOPLEFT, HTTOP, HTTOPRIGHT],
                [HTLEFT, HTCAPTION, HTRIGHT],
                [HTBOTTOMLEFT, HTBOTTOM, HTBOTTOMRIGHT],
            ][j][i] as _;
        }
        WM_NCRBUTTONUP if state == 0 => {
            let id = menu(
                h,
                &[
                    "Lock mask",
                    "Edit in Matte",
                    "Choose image",
                    "Solid black",
                    "50% opacity",
                    "100% opacity",
                    "Duplicate",
                    "Close mask",
                ],
            );
            if id != 0 {
                send(
                    json!({"cmd":(["","lock","edit","image","solid","half","full","duplicate","close"][id as usize]),"window":h as usize}),
                )
            }
            return 0;
        }
        WM_NCLBUTTONDBLCLK if state == 0 => {
            send(json!({"cmd":"lock","window":h as usize}));
            return 0;
        }
        WM_EXITSIZEMOVE => send(json!({"cmd":"sync"})),
        WM_ERASEBKGND => return 1,
        WM_PAINT => {
            let mut ps = PAINTSTRUCT::default();
            let dc = BeginPaint(h, &mut ps);
            let mut r = RECT::default();
            GetClientRect(h, &mut r);
            PAINT.with_borrow(|map| {
                if let Some(s) = map.get(&(h as usize)) {
                    s.draw(dc, &r)
                } else {
                    FillRect(dc, &r, GetStockObject(BLACK_BRUSH) as _);
                }
            });
            EndPaint(h, &ps);
            return 0;
        }
        _ => {}
    }
    DefWindowProcW(h, msg, w, l)
}
pub struct Window {
    pub h: HWND,
    pub spec: Mask,
    previous: HWND,
}
impl Window {
    pub fn create(m: Mask, black: Option<bool>) -> Fallible<Self> {
        unsafe {
            let h = CreateWindowExW(
                WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_LAYERED,
                w!("Matte.Mask"),
                w!("Matte mask"),
                WS_POPUP,
                m.x,
                m.y,
                m.width,
                m.height,
                null_mut(),
                null_mut(),
                GetModuleHandleW(null()),
                null(),
            );
            if h.is_null() {
                return Err(std::io::Error::last_os_error().to_string());
            }
            if let Some(hide) = black {
                SetWindowLongPtrW(h, GWLP_USERDATA, if hide { HIDDEN_CURSOR } else { BLACK });
            }
            let mut win = Self {
                h,
                spec: Mask::default(),
                previous: GetForegroundWindow(),
            };
            win.apply(m)?;
            Ok(win)
        }
    }
    pub fn apply(&mut self, m: Mask) -> Fallible<()> {
        unsafe {
            let surface = Surface::load(&m)?;
            PAINT.with_borrow_mut(|map| map.insert(self.h as usize, surface));
            let ex = WS_EX_TOPMOST
                | WS_EX_TOOLWINDOW
                | WS_EX_LAYERED
                | if m.locked {
                    WS_EX_TRANSPARENT | WS_EX_NOACTIVATE
                } else {
                    0
                };
            SetWindowLongW(self.h, GWL_EXSTYLE, ex as _);
            SetLayeredWindowAttributes(self.h, 0, (m.opacity as u32 * 255 / 100) as u8, LWA_ALPHA);
            SetWindowPos(
                self.h,
                HWND_TOPMOST,
                m.x,
                m.y,
                m.width,
                m.height,
                SWP_NOACTIVATE | SWP_FRAMECHANGED,
            );
            InvalidateRect(self.h, null(), 0);
            if !m.locked && self.spec.locked {
                self.previous = GetForegroundWindow();
            }
            if m.locked && GetForegroundWindow() == self.h && IsWindow(self.previous) != 0 {
                SetForegroundWindow(self.previous);
            }
            self.spec = m;
            Ok(())
        }
    }
    pub fn frame(&self, effect: Effect, t: f32) {
        unsafe {
            if t >= 1. || matches!(effect, Effect::Fade | Effect::Off) {
                SetWindowRgn(self.h, null_mut(), 1);
                self.alpha(if effect == Effect::Fade { t } else { 1. });
                return;
            }
            let (w, h) = (self.spec.width, self.spec.height);
            let (x, y) = ((w as f32 * t).round() as i32, (h as f32 * t).round() as i32);
            let region = match effect {
                Effect::Wipe => CreateRectRgn(0, 0, x, h),
                Effect::Curtain => CreateRectRgn((w - x) / 2, 0, (w + x) / 2, h),
                Effect::Zoom => CreateRectRgn((w - x) / 2, (h - y) / 2, (w + x) / 2, (h + y) / 2),
                Effect::Iris => {
                    let r = ((w as f32).hypot(h as f32) * t / 2.).ceil() as i32;
                    CreateEllipticRgn(w / 2 - r, h / 2 - r, w / 2 + r, h / 2 + r)
                }
                _ => unreachable!(),
            };
            // Windows owns the region only after a successful SetWindowRgn.
            if !region.is_null() && SetWindowRgn(self.h, region, 1) == 0 {
                DeleteObject(region);
            }
            self.alpha(1.);
        }
    }
    pub fn alpha(&self, factor: f32) {
        let alpha = (self.spec.opacity as f32 * 2.55 * factor).round() as u8;
        unsafe {
            SetLayeredWindowAttributes(self.h, 0, alpha, LWA_ALPHA);
        }
    }
    pub fn visible(&self, on: bool) {
        unsafe {
            ShowWindow(self.h, if on { SW_SHOWNOACTIVATE } else { SW_HIDE });
        }
    }
    pub fn sync(&mut self) {
        let r = bounds(self.h);
        self.spec.x = r.left;
        self.spec.y = r.top;
        self.spec.width = r.right - r.left;
        self.spec.height = r.bottom - r.top;
    }
}
impl Drop for Window {
    fn drop(&mut self) {
        unsafe {
            DestroyWindow(self.h);
        }
        PAINT.with_borrow_mut(|m| m.remove(&(self.h as usize)));
    }
}

#[cfg(test)]
#[path = "native_tests.rs"]
mod tests;
