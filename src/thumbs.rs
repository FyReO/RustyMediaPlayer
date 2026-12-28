// Single-frame grabs (raw RGB, no image decoder) and the on-demand timeline previews.
use eframe::egui::{self, ColorImage, TextureHandle};
use std::path::{Path, PathBuf};
use std::sync::{atomic::{AtomicUsize, Ordering}, mpsc::{channel, Receiver, Sender}};

static NEXT: AtomicUsize = AtomicUsize::new(0);

pub fn grab(path: &Path, t: f64, w: usize, h: usize) -> ColorImage {
    frame(path, t, w, h).unwrap_or_else(|| ColorImage::new([w, h], egui::Color32::DARK_GRAY))
}

pub fn frame(path: &Path, t: f64, w: usize, h: usize) -> Option<ColorImage> {
    let out = std::env::temp_dir().join(format!("rmp-{}-{}.rgb", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
    let vf = format!("lavfi=[scale={w}:{h}:force_original_aspect_ratio=decrease,pad={w}:{h}:(ow-iw)/2:(oh-ih)/2,format=rgb24]");
    let opts = [("start", format!("{t:.3}")), ("frames", "1".into()), ("of", "rawvideo".into()), ("ovc", "rawvideo".into()),
        ("ovcopts", "".into()), ("aid", "no".into()), ("hr-seek", "no".into()), ("vf", vf)];
    let _ = crate::mpv::export(&path.to_string_lossy(), &out.to_string_lossy(), &opts);
    let data = std::fs::read(&out).unwrap_or_default();
    let _ = std::fs::remove_file(&out);
    (data.len() >= w * h * 3).then(|| ColorImage::from_rgb([w, h], &data[..w * h * 3]))
}

pub struct Previews { ask: Sender<(usize, f64)>, done: Receiver<(usize, ColorImage)>, cache: std::collections::HashMap<usize, TextureHandle>, last: usize }

impl Previews {
    pub fn new(path: PathBuf, ctx: egui::Context) -> Self {
        let (ask, jobs) = channel::<(usize, f64)>();
        let (tx, done) = channel();
        std::thread::spawn(move || {
            while let Ok(mut job) = jobs.recv() {
                while let Ok(newer) = jobs.try_recv() { job = newer; } // only the spot under the mouse matters
                if tx.send((job.0, grab(&path, job.1, 160, 90))).is_err() { break; }
                ctx.request_repaint();
            }
        });
        Previews { ask, done, cache: Default::default(), last: usize::MAX }
    }
    pub fn at(&mut self, ctx: &egui::Context, t: f64, len: f64) -> Option<egui::TextureId> {
        while let Ok((i, img)) = self.done.try_recv() { self.cache.insert(i, ctx.load_texture("preview", img, Default::default())); }
        let i = (t / len.max(0.1) * 100.0) as usize;
        if !self.cache.contains_key(&i) && self.last != i { self.last = i; let _ = self.ask.send((i, len * i as f64 / 100.0)); }
        self.cache.get(&i).map(|h| h.id())
    }
}
