// A real Win32 menu bar. Clicks arrive as WM_COMMAND and are picked up by the next frame.
pub const OPEN: usize = 1;
pub const PREV: usize = 2;
pub const NEXT: usize = 3;
pub const EXIT: usize = 4;
pub const TRIM: usize = 5;
pub const CROP: usize = 6;
pub const PREFS: usize = 7;
pub const SHOT: usize = 8;
pub const SIZE: usize = 9;

#[cfg(windows)]
mod imp {
    use eframe::egui;
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use std::sync::{atomic::{AtomicBool, AtomicIsize, AtomicUsize, Ordering::SeqCst}, OnceLock};

    #[repr(C)]
    struct Created { result: isize, l: isize, w: usize, msg: u32, window: isize }
    static HOOK: AtomicIsize = AtomicIsize::new(0);
    static HIDDEN: std::sync::Mutex<Vec<isize>> = std::sync::Mutex::new(Vec::new());
    #[link(name = "dwmapi")]
    extern "system" { fn DwmSetWindowAttribute(window: isize, attribute: u32, value: *const i32, size: u32) -> i32; }
    #[link(name = "user32")]
    extern "system" {
        fn SetWindowsHookExW(kind: i32, proc: unsafe extern "system" fn(i32, usize, isize) -> isize, module: isize, thread: u32) -> isize;
        fn UnhookWindowsHookEx(hook: isize) -> i32;
        fn CallNextHookEx(hook: isize, code: i32, w: usize, l: isize) -> isize;
        fn GetParent(window: isize) -> isize;
    }
    unsafe extern "system" fn created(code: i32, w: usize, l: isize) -> isize {
        if code >= 0 {
            let m = &*(l as *const Created);
            if m.msg == 0x0001 && GetParent(m.window) == 0 {
                let on = 1i32;
                DwmSetWindowAttribute(m.window, 13, &on, 4);
                if let Ok(mut h) = HIDDEN.lock() { h.push(m.window); }
            }
        }
        CallNextHookEx(0, code, w, l)
    }
    /// Call before the window is made: it is created invisible until `reveal`.
    pub fn cloak() {
        #[link(name = "kernel32")]
        extern "system" { fn GetCurrentThreadId() -> u32; }
        unsafe { HOOK.store(SetWindowsHookExW(12, created, 0, GetCurrentThreadId()), SeqCst); }
    }
    pub fn reveal() {
        let hook = HOOK.swap(0, SeqCst);
        unsafe {
            if hook != 0 { UnhookWindowsHookEx(hook); }
            let off = 0i32;
            if let Ok(mut h) = HIDDEN.lock() { for w in h.drain(..) { DwmSetWindowAttribute(w, 13, &off, 4); } }
        }
    }

    #[repr(C)]
    struct CopyData { tag: usize, bytes: u32, data: *const u16 }
    const TAG: usize = 0x474C5950;
    static INCOMING: std::sync::Mutex<Option<std::path::PathBuf>> = std::sync::Mutex::new(None);
    pub fn incoming() -> Option<std::path::PathBuf> { INCOMING.lock().ok()?.take() }

    #[link(name = "kernel32")]
    extern "system" {
        fn CreateMutexW(security: usize, owner: i32, name: *const u16) -> isize;
        fn GetLastError() -> u32;
    }
    unsafe extern "system" fn find(window: isize, out: isize) -> i32 {
        if GetPropW(window, wide("RustyMediaPlayerWindow").as_ptr()) == 0 { return 1; }
        *(out as *mut isize) = window;
        0
    }
    /// True if another player took the file and this process should exit.
    pub fn hand_over(file: Option<&std::path::Path>, multi: bool) -> bool {
        use std::os::windows::ffi::OsStrExt;
        unsafe {
            CreateMutexW(0, 0, wide("RustyMediaPlayerRunning").as_ptr()); // held until this process ends
            if GetLastError() != 183 || multi { return false; }
            let mut other = 0isize;
            for _ in 0..50 { // several files opened at once: give the first window time to appear
                EnumWindows(find, &mut other as *mut isize as isize);
                if other != 0 { break; }
                std::thread::sleep(std::time::Duration::from_millis(100));
            }
            if other == 0 { return false; }
            if let Some(f) = file {
                let f = std::path::absolute(f).unwrap_or_else(|_| f.to_path_buf());
                let text: Vec<u16> = f.as_os_str().encode_wide().collect();
                let data = CopyData { tag: TAG, bytes: (text.len() * 2) as u32, data: text.as_ptr() };
                let mut reply = 0usize;
                if SendMessageTimeoutW(other, 0x004A, 0, &data as *const _ as isize, 2, 3000, &mut reply) == 0 || reply != 1 { return false; }
            }
            if IsIconic(other) != 0 { ShowWindow(other, 9); }
            SetForegroundWindow(other);
            true
        }
    }

    #[repr(C)]
    struct Point { x: i32, y: i32 }
    pub fn on_screen(x: f32, y: f32) -> bool { unsafe { MonitorFromPoint(Point { x: x as i32, y: y as i32 }, 0) != 0 } }

    #[link(name = "user32")]
    extern "system" {
        fn CreateMenu() -> isize;
        fn CreatePopupMenu() -> isize;
        fn AppendMenuW(menu: isize, flags: u32, id: usize, text: *const u16) -> i32;
        fn SetMenu(window: isize, menu: isize) -> i32;
        fn SetWindowLongPtrW(window: isize, index: i32, value: isize) -> isize;
        fn EnumWindows(callback: unsafe extern "system" fn(isize, isize) -> i32, data: isize) -> i32;
        fn SetPropW(window: isize, name: *const u16, value: isize) -> i32;
        fn GetPropW(window: isize, name: *const u16) -> isize;
        fn SendMessageTimeoutW(window: isize, msg: u32, w: usize, l: isize, flags: u32, ms: u32, reply: *mut usize) -> isize;
        fn IsIconic(window: isize) -> i32;
        fn ShowWindow(window: isize, command: i32) -> i32;
        fn SetForegroundWindow(window: isize) -> i32;
        fn SetTimer(window: isize, id: usize, ms: u32, f: usize) -> usize;
        fn KillTimer(window: isize, id: usize) -> i32;
        fn InvalidateRect(window: isize, rect: usize, erase: i32) -> i32;
        fn MonitorFromPoint(point: Point, flags: u32) -> isize;
        fn CallWindowProcW(old: isize, window: isize, msg: u32, w: usize, l: isize) -> isize;
    }
    static WINDOW: AtomicIsize = AtomicIsize::new(0);
    static MENU: AtomicIsize = AtomicIsize::new(0);
    static OLD: AtomicIsize = AtomicIsize::new(0);
    static CLICKED: AtomicUsize = AtomicUsize::new(0);
    static SHOWN: AtomicBool = AtomicBool::new(false);
    static CTX: OnceLock<egui::Context> = OnceLock::new();

    unsafe extern "system" fn proc(window: isize, msg: u32, w: usize, l: isize) -> isize {
        if msg == 0x0111 && l == 0 && w >> 16 == 0 {
            CLICKED.store(w & 0xffff, SeqCst);
            if let Some(c) = CTX.get() { c.request_repaint(); }
            return 0;
        }
        if msg == 0x004A {
            let d = &*(l as *const CopyData);
            if d.tag == TAG {
                use std::os::windows::ffi::OsStringExt;
                let text = std::slice::from_raw_parts(d.data, d.bytes as usize / 2);
                if let Ok(mut slot) = INCOMING.lock() { *slot = Some(std::ffi::OsString::from_wide(text).into()); }
                if let Some(c) = CTX.get() { c.request_repaint(); }
                return 1;
            }
        }
        // Menus and window dragging run their own loop, which froze the picture. A timer keeps it drawing.
        match msg {
            0x0211 | 0x0231 => { SetTimer(window, 77, 15, 0); }
            0x0212 | 0x0232 => { KillTimer(window, 77); }
            0x0113 if w == 77 => { InvalidateRect(window, 0, 0); return 0; }
            _ => {}
        }
        CallWindowProcW(OLD.load(SeqCst), window, msg, w, l)
    }
    fn wide(s: &str) -> Vec<u16> { s.encode_utf16().chain([0]).collect() }

    pub fn install(cc: &eframe::CreationContext) {
        let Ok(handle) = cc.window_handle() else { return };
        let RawWindowHandle::Win32(h) = handle.as_raw() else { return };
        let _ = CTX.set(cc.egui_ctx.clone());
        unsafe {
            let bar = CreateMenu();
            let add = |title: &str, items: &[(usize, &str)]| {
                let sub = CreatePopupMenu();
                for (id, text) in items { AppendMenuW(sub, 0, *id, wide(text).as_ptr()); }
                AppendMenuW(bar, 0x10, sub as usize, wide(title).as_ptr());
            };
            add("&Media", &[(super::OPEN, "&Open file…\tCtrl+O"), (super::PREV, "&Previous video"), (super::NEXT, "&Next video"), (super::SHOT, "Save &screenshot\tS"), (super::EXIT, "E&xit")]);
            add("&Edit", &[(super::TRIM, "&Trim"), (super::CROP, "&Crop"), (super::SIZE, "Export to target &size…")]);
            add("&Settings", &[(super::PREFS, "&Preferences…")]);
            WINDOW.store(h.hwnd.get(), SeqCst);
            SetPropW(h.hwnd.get(), wide("RustyMediaPlayerWindow").as_ptr(), 1);
            MENU.store(bar, SeqCst);
            OLD.store(SetWindowLongPtrW(h.hwnd.get(), -4, proc as *const () as isize), SeqCst);
        }
        show(true);
    }
    pub fn show(on: bool) {
        if MENU.load(SeqCst) != 0 && SHOWN.swap(on, SeqCst) != on {
            unsafe { SetMenu(WINDOW.load(SeqCst), if on { MENU.load(SeqCst) } else { 0 }); }
        }
    }
    pub fn take() -> usize { CLICKED.swap(0, SeqCst) }
}
#[cfg(not(windows))]
mod imp {
    pub fn install(_: &eframe::CreationContext) {}
    pub fn show(_: bool) {}
    pub fn incoming() -> Option<std::path::PathBuf> { None }
    pub fn hand_over(_: Option<&std::path::Path>, _: bool) -> bool { false }
    pub fn on_screen(_: f32, _: f32) -> bool { true }
    pub fn take() -> usize { 0 }
    pub fn cloak() {}
    pub fn reveal() {}
}
pub use imp::*;
