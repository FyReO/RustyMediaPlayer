// Speed notches, cursor zoom, screenshots and export-to-size.
use crate::{edit::Job, glass::Glass, mpv::Mpv};
use eframe::egui::{self, pos2, vec2, Align2, Color32, Rect, Sense, Stroke, StrokeKind};
use eframe::egui_glow;
use std::sync::{Arc, Mutex};
use std::path::{Path, PathBuf};

const SPEEDS: [f64; 10] = [0.25, 0.5, 0.75, 1.0, 1.25, 1.5, 1.75, 2.0, 3.0, 4.0];

/// Themed slider with a notch per speed. Its size never changes, so it stays put.
pub fn speed_popup(ctx: &egui::Context, x: f32, bar: Rect, speed: f64, (tint, ink, accent): (Color32, Color32, Color32), glass: Arc<Mutex<Glass>>, m: &Mpv) {
    let size = vec2(300.0, 76.0);
    let screen = ctx.screen_rect();
    let left = (x - size.x / 2.0).min(screen.right() - size.x - 8.0).max(8.0);
    let top = if bar.top() > size.y + 10.0 { bar.top() - size.y - 8.0 } else { bar.bottom() + 8.0 };
    egui::Area::new(egui::Id::new("speed")).order(egui::Order::Foreground).fixed_pos(pos2(left.round(), top.round())).show(ctx, |ui| {
        let (card, _) = ui.allocate_exact_size(size, Sense::click());
        let p = ui.painter().clone();
        p.add(egui::PaintCallback { rect: card, callback: Arc::new(egui_glow::CallbackFn::new(move |info, painter| {
            let v = info.viewport_in_pixels();
            let r = (14.0 * info.pixels_per_point) as i32;
            if let Ok(mut g) = glass.lock() {
                unsafe { g.draw(painter.gl(), painter.intermediate_fbo(), v.left_px, v.from_bottom_px, v.width_px, v.height_px, r); }
            }
        })) });
        p.rect(card, 14.0, tint, Stroke::new(1.0_f32, Color32::from_white_alpha(45)), StrokeKind::Inside);
        let font = egui::FontId::proportional;
        p.text(card.min + vec2(14.0, 16.0), Align2::LEFT_CENTER, "Speed", font(13.0), ink);
        p.text(pos2(card.right() - 14.0, card.top() + 16.0), Align2::RIGHT_CENTER, format!("{speed}×"), font(15.0), accent);
        let (l, r, y) = (card.left() + 18.0, card.right() - 18.0, card.top() + 40.0);
        let at = |n: usize| egui::lerp(l..=r, n as f32 / 9.0);
        let slider = ui.interact(Rect::from_x_y_ranges(l - 10.0..=r + 10.0, y - 12.0..=y + 12.0), ui.id().with("speeds"), Sense::click_and_drag())
            .on_hover_cursor(egui::CursorIcon::PointingHand);
        let mut i = SPEEDS.iter().position(|s| *s >= speed - 0.01).unwrap_or(9);
        if let Some(q) = slider.interact_pointer_pos() {
            let n = ((q.x - l) / (r - l) * 9.0).round().clamp(0.0, 9.0) as usize;
            if n != i { i = n; m.command(&["set", "speed", &SPEEDS[n].to_string()]); }
        }
        let knob = ctx.animate_value_with_time(egui::Id::new("speed knob"), at(i), 0.09);
        let grow = ctx.animate_bool_with_time(egui::Id::new("speed hover"), slider.hovered() || slider.dragged(), 0.12);
        p.line_segment([pos2(l, y), pos2(r, y)], Stroke::new(4.0_f32, ink.gamma_multiply(0.2)));
        p.line_segment([pos2(l, y), pos2(knob, y)], Stroke::new(4.0_f32, accent));
        for (n, v) in SPEEDS.iter().enumerate() {
            p.circle_filled(pos2(at(n), y), 2.0, ink.gamma_multiply(0.55));
            if ![0.75, 1.25, 1.75].contains(v) { p.text(pos2(at(n), y + 20.0), Align2::CENTER_CENTER, v.to_string(), font(10.5), ink.gamma_multiply(0.7)); }
        }
        p.circle_filled(pos2(knob, y), 7.0 + 2.0 * grow, accent);
        p.circle_filled(pos2(knob, y), 3.0, Color32::WHITE);
    });
}

#[derive(Default)]
pub struct Zoom { level: f32, pan: egui::Vec2 }

impl Zoom {
    /// `steps` are wheel notches at `mouse`; `drag` pans. The point under the mouse stays put.
    pub fn update(&mut self, m: &Mpv, area: Rect, video: egui::Vec2, mouse: egui::Pos2, steps: f32, drag: egui::Vec2) {
        if steps == 0.0 && (drag == egui::Vec2::ZERO || self.level == 0.0) { return; }
        let fit = video * (area.width() / video.x).min(area.height() / video.y);
        let old = fit * 2f32.powf(self.level);
        self.level = (self.level + steps * 0.25).clamp(0.0, 4.0);
        let new = fit * 2f32.powf(self.level);
        let centre = area.center() + self.pan * old + drag;
        let under = (mouse - centre) / old;
        let moved = if steps != 0.0 { mouse - under * new } else { centre };
        let limit = |size: f32, room: f32| ((size - room) / (2.0 * size)).max(0.0);
        let (lx, ly) = (limit(new.x, area.width()), limit(new.y, area.height()));
        let p = (moved - area.center()) / new;
        self.pan = vec2(p.x.clamp(-lx, lx), p.y.clamp(-ly, ly));
        self.apply(m);
    }
    pub fn reset(&mut self, m: &Mpv) {
        if self.level != 0.0 { *self = Zoom::default(); self.apply(m); }
    }
    fn apply(&self, m: &Mpv) {
        for (k, v) in [("video-zoom", self.level), ("video-pan-x", self.pan.x), ("video-pan-y", self.pan.y)] { m.command(&["set", k, &v.to_string()]); }
    }
}

pub fn screenshot(m: &Mpv, video: &Path) -> String {
    let out = crate::edit::free_name(video, "screenshot", "png");
    m.command(&["screenshot-to-file", &out.to_string_lossy(), "video"]);
    format!("Screenshot: {}", out.file_name().unwrap_or_default().to_string_lossy())
}

/// Re-encodes at a bitrate that fits `mb`, lowering it and retrying if the result is still too big.
pub fn export_to_size(src: &Path, job: &Job, mb: f64) -> Result<PathBuf, String> {
    let seconds = (job.end - job.start).max(0.5);
    let limit = mb * 1_048_576.0;
    let total = limit * 8.0 / seconds / 1000.0 * 0.94; // kbit/s, leaving room for the container
    let audio = (total * 0.15).clamp(32.0, 128.0);
    let mut video = total - audio;
    if video < 60.0 { return Err(format!("Too long to fit in {mb} MB. Trim it first.")); }
    let tmp = crate::edit::free_name(src, "saving", "mp4");
    for _ in 0..3 {
        let c = job.crop;
        let short = if video < 900.0 { 480 } else if video < 2500.0 { 720 } else if video < 6000.0 { 1080 } else { 2160 };
        let vf = format!("lavfi=[crop=iw*{:.5}:ih*{:.5}:iw*{:.5}:ih*{:.5},scale=w='if(gt(iw,ih),-2,trunc(min({short},iw)/2)*2)':h='if(gt(iw,ih),trunc(min({short},ih)/2)*2,-2)']",
            c.width(), c.height(), c.min.x, c.min.y);
        let opts = [("start", format!("{:.3}", job.start)), ("end", format!("{:.3}", job.end)), ("vf", vf), ("hwdec", "auto-copy-safe".into()),
            ("ovcopts", format!("preset=fast,b={0:.0}k,maxrate={1:.0}k,bufsize={2:.0}k", video, video * 1.3, video * 2.0)),
            ("oacopts", format!("b={audio:.0}k"))];
        let ok = crate::mpv::export(&src.to_string_lossy(), &tmp.to_string_lossy(), &opts).is_ok();
        let size = std::fs::metadata(&tmp).map_or(0, |m| m.len()) as f64;
        if !ok || size == 0.0 { break; }
        if size <= limit {
            let out = crate::edit::free_name(src, &format!("{mb} MB"), "mp4");
            return std::fs::rename(&tmp, &out).map(|_| out).map_err(|e| e.to_string());
        }
        video *= limit / size * 0.92;
        let _ = std::fs::remove_file(&tmp);
    }
    let _ = std::fs::remove_file(&tmp);
    Err(format!("Could not get this video under {mb} MB."))
}
