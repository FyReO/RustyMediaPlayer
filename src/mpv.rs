// Minimal bindings to libmpv-2.dll, loaded at runtime (no import library needed).
use std::ffi::{c_char, c_int, c_void, CStr, CString};
use std::ptr::{null, null_mut};

type P = *mut c_void;
#[repr(C)]
struct Param { kind: c_int, data: P }
#[repr(C)]
struct GlInit { get: unsafe extern "C" fn(P, *const c_char) -> P, ctx: P }
#[repr(C)]
struct Fbo { fbo: c_int, w: c_int, h: c_int, format: c_int }
pub type GetProc<'a> = &'a dyn Fn(&CStr) -> *const c_void;

unsafe extern "C" fn get_proc(ctx: P, name: *const c_char) -> P {
    let f = *(ctx as *const GetProc);
    f(CStr::from_ptr(name)) as P
}
unsafe extern "C" fn wake(ctx: P) {
    (*(ctx as *const eframe::egui::Context)).request_repaint();
}

pub struct Mpv { lib: libloading::Library, h: P, rc: P, state: std::sync::Mutex<State> }

#[derive(Default)]
struct State { props: std::collections::HashMap<String, f64>, pending: Option<f64>, sent: Option<std::time::Instant> }
#[repr(C)]
struct Prop { name: *const c_char, format: c_int, data: P }
unsafe impl Send for Mpv {}
unsafe impl Sync for Mpv {}

macro_rules! f {
    ($s:expr, $n:literal, $t:ty) => { *$s.get::<$t>($n).expect("libmpv-2.dll is too old") };
}

impl Mpv {
    pub fn new(get: GetProc, egui: eframe::egui::Context) -> Result<Self, String> {
        let dll = std::env::current_exe().map_err(|e| e.to_string())?.with_file_name("libmpv-2.dll");
        unsafe {
            let lib = libloading::Library::new(&dll).map_err(|e| format!("Put libmpv-2.dll next to RustyMediaPlayer.exe ({e})"))?;
            let h = f!(lib, b"mpv_create\0", unsafe extern "C" fn() -> P)();
            if h.is_null() { return Err("Could not start mpv".into()); }
            let mut m = Mpv { lib, h, rc: null_mut(), state: Default::default() };
            let opt = f!(m.lib, b"mpv_set_option_string\0", unsafe extern "C" fn(P, *const c_char, *const c_char) -> c_int);
            for (k, v) in [(c"vo", c"libmpv"), (c"hwdec", c"auto-safe"), (c"keep-open", c"yes"), (c"video-timing-offset", c"0"), (c"gpu-dumb-mode", c"yes")] {
                opt(h, k.as_ptr(), v.as_ptr());
            }
            if f!(m.lib, b"mpv_initialize\0", unsafe extern "C" fn(P) -> c_int)(h) < 0 {
                return Err("Could not initialise mpv".into());
            }
            let mut init = GlInit { get: get_proc, ctx: &get as *const GetProc as P };
            let mut params = [
                Param { kind: 1, data: c"opengl".as_ptr() as P },
                Param { kind: 2, data: &mut init as *mut _ as P },
                Param { kind: 0, data: null_mut() },
            ];
            let create = f!(m.lib, b"mpv_render_context_create\0", unsafe extern "C" fn(*mut P, P, *mut Param) -> c_int);
            if create(&mut m.rc, h, params.as_mut_ptr()) < 0 { return Err("Could not start video output".into()); }
            let set_cb = f!(m.lib, b"mpv_render_context_set_update_callback\0", unsafe extern "C" fn(P, unsafe extern "C" fn(P), P));
            set_cb(m.rc, wake, Box::into_raw(Box::new(egui.clone())) as P);
            f!(m.lib, b"mpv_set_wakeup_callback\0", unsafe extern "C" fn(P, unsafe extern "C" fn(P), P))(h, wake, Box::into_raw(Box::new(egui)) as P);
            let observe = f!(m.lib, b"mpv_observe_property\0", unsafe extern "C" fn(P, u64, *const c_char, c_int) -> c_int);
            for name in [c"time-pos", c"duration", c"dwidth", c"dheight", c"video-params/rotate", c"speed"] { observe(h, 0, name.as_ptr(), 5); }
            for name in [c"pause", c"mute", c"eof-reached"] { observe(h, 0, name.as_ptr(), 3); }
            Ok(m)
        }
    }

    pub fn render(&self, fbo: i32, w: i32, h: i32) {
        let mut target = Fbo { fbo, w, h, format: 0 };
        let mut flip: c_int = 1;
        let mut block: c_int = 0;
        let mut p = [
            Param { kind: 3, data: &mut target as *mut _ as P },
            Param { kind: 4, data: &mut flip as *mut _ as P },
            Param { kind: 12, data: &mut block as *mut _ as P },
            Param { kind: 0, data: null_mut() },
        ];
        unsafe { f!(self.lib, b"mpv_render_context_render\0", unsafe extern "C" fn(P, *mut Param) -> c_int)(self.rc, p.as_mut_ptr()); }
    }

    /// Queued in order, never blocks.
    pub fn command(&self, args: &[&str]) { self.send(0, args); }
    fn send(&self, id: u64, args: &[&str]) {
        let owned: Vec<CString> = args.iter().filter_map(|a| CString::new(*a).ok()).collect();
        let mut ptrs: Vec<*const c_char> = owned.iter().map(|a| a.as_ptr()).collect();
        ptrs.push(null());
        unsafe { f!(self.lib, b"mpv_command_async\0", unsafe extern "C" fn(P, u64, *const *const c_char) -> c_int)(self.h, id, ptrs.as_ptr()); }
    }

    /// Last value mpv reported (flags are 0/1); 0 when unavailable.
    pub fn get(&self, name: &str) -> f64 { self.state.lock().unwrap().props.get(name).copied().unwrap_or(0.0) }
    pub fn flag(&self, name: &str) -> bool { self.get(name) != 0.0 }

    /// Play / pause; at the end of a video, starts it again from the top.
    pub fn play_pause(&self) {
        if self.flag("eof-reached") {
            self.command(&["seek", "0", "absolute"]);
            self.command(&["set", "pause", "no"]);
        } else {
            self.command(&["cycle", "pause"]);
        }
    }
    /// Only the newest target is sent, once the previous seek has produced its frame.
    pub fn scrub(&self, t: f64) {
        self.state.lock().unwrap().pending = Some(t);
        self.seek_next();
    }
    fn seek_next(&self) {
        let mut st = self.state.lock().unwrap();
        if st.sent.is_some_and(|s| s.elapsed().as_secs_f32() < 1.0) { return; }
        if let Some(t) = st.pending.take() {
            st.sent = Some(std::time::Instant::now());
            self.send(1, &["seek", &t.to_string(), "absolute+exact"]);
        }
    }
    /// Takes in mpv's events. Returns true while a seek is still waiting its turn.
    pub fn pump(&self) -> bool {
        unsafe {
            let wait = f!(self.lib, b"mpv_wait_event\0", unsafe extern "C" fn(P, f64) -> *const Event);
            loop {
                let e = &*wait(self.h, 0.0);
                let mut st = self.state.lock().unwrap();
                match e.id {
                    0 => break,
                    21 => st.sent = None, // playback restarted: the seek landed
                    22 => {
                        let p = &*(e.data as *const Prop);
                        let value = match p.format { 3 => *(p.data as *const c_int) as f64, 5 => *(p.data as *const f64), _ => 0.0 };
                        st.props.insert(CStr::from_ptr(p.name).to_string_lossy().into_owned(), value);
                    }
                    _ => {}
                }
            }
        }
        self.seek_next();
        self.state.lock().unwrap().pending.is_some()
    }

    /// Must run while the OpenGL context is still current.
    pub fn shutdown(&self) {
        unsafe {
            f!(self.lib, b"mpv_render_context_free\0", unsafe extern "C" fn(P))(self.rc);
            f!(self.lib, b"mpv_terminate_destroy\0", unsafe extern "C" fn(P))(self.h);
        }
    }
}

#[repr(C)]
struct Event { id: c_int, error: c_int, reply: u64, data: *const [c_int; 2] }

/// Re-encodes `input` with a second, windowless mpv. `opts` carries start, end and crop.
pub fn export(input: &str, output: &str, opts: &[(&str, String)]) -> Result<(), String> {
    let dll = std::env::current_exe().map_err(|e| e.to_string())?.with_file_name("libmpv-2.dll");
    let c = |s: &str| CString::new(s).map_err(|e| e.to_string());
    unsafe {
        let lib = libloading::Library::new(&dll).map_err(|e| e.to_string())?;
        let h = f!(lib, b"mpv_create\0", unsafe extern "C" fn() -> P)();
        if h.is_null() { return Err("could not start the encoder".into()); }
        let set = f!(lib, b"mpv_set_option_string\0", unsafe extern "C" fn(P, *const c_char, *const c_char) -> c_int);
        let base = [("o", output), ("ovc", "libx264"), ("ovcopts", "crf=18,preset=medium"), ("oac", "aac"), ("hr-seek", "yes"), ("sid", "no")];
        let mut ok = true;
        for (k, v) in base.into_iter().chain(opts.iter().map(|(k, v)| (*k, v.as_str()))) {
            ok &= set(h, c(k)?.as_ptr(), c(v)?.as_ptr()) >= 0;
        }
        ok &= f!(lib, b"mpv_initialize\0", unsafe extern "C" fn(P) -> c_int)(h) >= 0;
        if ok {
            let file = c(input)?;
            let args = [c"loadfile".as_ptr(), file.as_ptr(), null()];
            ok = f!(lib, b"mpv_command\0", unsafe extern "C" fn(P, *const *const c_char) -> c_int)(h, args.as_ptr()) >= 0;
        }
        let wait = f!(lib, b"mpv_wait_event\0", unsafe extern "C" fn(P, f64) -> *const Event);
        while ok {
            let e = &*wait(h, 1.0);
            if e.id == 7 { ok = (*e.data)[0] == 0; break; } // end of file, reason EOF
            if e.id == 1 { ok = false; }
        }
        f!(lib, b"mpv_terminate_destroy\0", unsafe extern "C" fn(P))(h); // finishes writing the file
        if ok { Ok(()) } else { Err("encoding failed".into()) }
    }
}

