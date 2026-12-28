// Edit mode: Trim (drag the yellow handles on a filmstrip) and Crop (box with presets).
use crate::edit::{full, Job};
use eframe::egui::{self, pos2, vec2, Color32, Rect, Sense, Stroke, StrokeKind};
use std::sync::mpsc::{channel, Receiver};

pub const HEIGHT: f32 = 160.0;
const YELLOW: Color32 = Color32::from_rgb(255, 204, 0);
const N: usize = 12;

#[derive(Clone, Copy, PartialEq)]
pub enum Tab { Trim, Crop }
#[derive(Clone, Copy)]
enum Grab { Resize(egui::Pos2), Move(egui::Vec2) }
pub enum Action { None, Cancel, Save }

pub struct Editor {
    pub job: Job,
    tab: Tab,
    preset: &'static str,
    ratio: Option<f32>, // width / height in video pixels
    grab: Option<Grab>,
    frames: Receiver<egui::ColorImage>,
    thumbs: Vec<egui::TextureHandle>,
}

fn thumbnails(path: std::path::PathBuf, len: f64, ctx: egui::Context) -> Receiver<egui::ColorImage> {
    let (tx, rx) = channel();
    std::thread::spawn(move || {
        for i in 0..N {
            let image = crate::thumbs::grab(&path, len * (i as f64 + 0.5) / N as f64, 96, 54);
            if tx.send(image).is_err() { break; }
            ctx.request_repaint();
        }
    });
    rx
}

fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    Color32::from(egui::lerp(egui::Rgba::from(a)..=egui::Rgba::from(b), t))
}

/// Black or white, whichever reads better on `c`.
fn on(c: Color32) -> Color32 {
    if 0.3 * c.r() as f32 + 0.6 * c.g() as f32 + 0.1 * c.b() as f32 > 140.0 { Color32::BLACK } else { Color32::WHITE }
}

/// A button that lifts on hover and sinks when pressed. `glow` marks the main action.
fn button(ui: &mut egui::Ui, text: &str, size: egui::Vec2, fill: Color32, ink: Color32, glow: Option<Color32>) -> bool {
    let (rect, r) = ui.allocate_exact_size(size, Sense::click());
    let r = r.on_hover_cursor(egui::CursorIcon::PointingHand);
    let hover = ui.ctx().animate_bool_with_time(r.id.with("hover"), r.hovered(), 0.14);
    let press = ui.ctx().animate_bool_with_time(r.id.with("press"), r.is_pointer_button_down_on(), 0.06);
    let body = rect.expand(1.5 * hover - 2.5 * press);
    let p = ui.painter();
    if let Some(c) = glow {
        for i in 1..=3 {
            p.rect_filled(body.expand(i as f32 * 2.0 * (0.5 + hover)), 14.0, c.gamma_multiply(0.09));
        }
    }
    p.rect_filled(body, 10.0, mix(fill, ink, 0.14 * hover));
    p.text(body.center(), egui::Align2::CENTER_CENTER, text, egui::FontId::proportional(14.0), ink);
    r.clicked()
}

fn stamp(t: f64) -> String {
    let t = (t.max(0.0) * 10.0).round() as u64;
    format!("{}:{:02}.{}", t / 600, t / 10 % 60, t % 10)
}

impl Editor {
    pub fn show_crop(&mut self, crop: bool) { self.tab = if crop { Tab::Crop } else { Tab::Trim }; }

    pub fn new(path: &std::path::Path, len: f64, ctx: &egui::Context) -> Self {
        Editor { job: Job { start: 0.0, end: len, crop: full() }, tab: Tab::Trim, preset: "Free", ratio: None, grab: None,
            frames: thumbnails(path.to_path_buf(), len, ctx.clone()), thumbs: Vec::new() }
    }

    /// Crop box drawn over the picture. `pic` is where the video is on screen.
    pub fn overlay(&mut self, ui: &egui::Ui, video: &egui::Response, pic: Rect) {
        let at = |p: egui::Pos2| pic.min + p.to_vec2() * pic.size();
        let c = self.job.crop;
        let mut r = Rect::from_min_max(at(c.min), at(c.max));
        if self.tab == Tab::Crop {
            let corners = [(r.left_top(), r.right_bottom()), (r.right_top(), r.left_bottom()), (r.left_bottom(), r.right_top()), (r.right_bottom(), r.left_top())];
            if video.drag_started() {
                if let Some(p) = ui.input(|i| i.pointer.press_origin()) {
                    self.grab = Some(match corners.iter().find(|(k, _)| k.distance(p) < 24.0) {
                        Some(&(_, anchor)) => Grab::Resize(anchor),
                        None if r.contains(p) && c != full() => Grab::Move(p - r.min),
                        None => Grab::Resize(pic.clamp(p)),
                    });
                }
            }
            if let (true, Some(g), Some(p)) = (video.dragged(), self.grab, video.interact_pointer_pos()) {
                match g {
                    Grab::Move(off) => r = Rect::from_min_size((p - off).clamp(pic.min, pic.max - r.size()), r.size()),
                    Grab::Resize(a) => {
                        let mut d = pic.clamp(p) - a;
                        if let Some(k) = self.ratio {
                            let w = d.x.abs().min(d.y.abs() * k);
                            d = vec2(w.copysign(d.x), (w / k).copysign(d.y));
                        }
                        if d.x.abs() > 60.0 && d.y.abs() > 60.0 { r = Rect::from_two_pos(a, a + d); }
                    }
                }
                let n = |p: egui::Pos2| ((p - pic.min) / pic.size()).to_pos2();
                self.job.crop = Rect::from_min_max(n(r.min), n(r.max));
            }
        }
        let shade = Color32::from_black_alpha(150);
        for dim in [Rect::from_min_max(pic.min, pos2(pic.right(), r.top())), Rect::from_min_max(pos2(pic.left(), r.bottom()), pic.max),
            Rect::from_min_max(pos2(pic.left(), r.top()), r.left_bottom()), Rect::from_min_max(r.right_top(), pos2(pic.right(), r.bottom()))] {
            ui.painter().rect_filled(dim, 0.0, shade);
        }
        if self.tab == Tab::Crop {
            ui.painter().rect_stroke(r, 0.0, Stroke::new(2.0_f32, Color32::WHITE), StrokeKind::Inside);
            for k in [r.left_top(), r.right_top(), r.left_bottom(), r.right_bottom()] { ui.painter().circle_filled(k, 7.0, Color32::WHITE); }
            for t in [1.0 / 3.0, 2.0 / 3.0] {
                let line = Stroke::new(1.0_f32, Color32::from_white_alpha(70));
                ui.painter().vline(egui::lerp(r.x_range(), t), r.y_range(), line);
                ui.painter().hline(r.x_range(), egui::lerp(r.y_range(), t), line);
            }
        }
    }

    fn choose(&mut self, name: &'static str, ratio: Option<f32>, video_ratio: f32) {
        self.preset = name;
        self.ratio = ratio;
        if let Some(k) = ratio {
            let size = if k > video_ratio { vec2(1.0, video_ratio / k) } else { vec2(k / video_ratio, 1.0) };
            self.job.crop = Rect::from_center_size(pos2(0.5, 0.5), size);
        }
    }

    pub fn panel(&mut self, ui: &mut egui::Ui, mpv: &crate::mpv::Mpv, len: f64, video: Option<(f32, f32)>, saving: bool, (ink, fill): (Color32, Color32)) -> Action {
        let accent = YELLOW;
        while let Ok(img) = self.frames.try_recv() {
            self.thumbs.push(ui.ctx().load_texture("thumb", img, Default::default()));
        }
        let mut action = Action::None;
        let (pos, paused) = (mpv.get("time-pos"), mpv.flag("pause"));
        if !paused && (pos >= self.job.end || pos < self.job.start - 0.3) {
            mpv.scrub(self.job.start); // preview loops the kept part
        }
        if saving {
            ui.vertical_centered(|ui| {
                ui.add_space(40.0);
                ui.add(egui::Spinner::new().size(32.0).color(accent));
                ui.add_space(8.0);
                ui.label("Saving… keep the player open");
            });
            return action;
        }
        ui.horizontal(|ui| {
            ui.set_height(38.0);
            if button(ui, "Cancel", vec2(88.0, 34.0), fill, ink, None) { action = Action::Cancel; }
            ui.add_space((ui.available_width() / 2.0 - 120.0).max(0.0));
            // Trim / Crop switch with a sliding highlight
            let (track, _) = ui.allocate_exact_size(vec2(200.0, 34.0), Sense::hover());
            ui.painter().rect_filled(track, 11.0, fill);
            let target = if self.tab == Tab::Trim { 0.0 } else { 1.0 };
            let at = ui.ctx().animate_value_with_time(ui.id().with("tab"), target, 0.18);
            let half = vec2(track.width() / 2.0, track.height());
            ui.painter().rect_filled(Rect::from_min_size(track.min + vec2(at * half.x, 0.0), half).shrink(3.0), 9.0, accent);
            for (i, (name, tab)) in [("✂ Trim", Tab::Trim), ("⛶ Crop", Tab::Crop)].into_iter().enumerate() {
                let cell = Rect::from_min_size(track.min + vec2(i as f32 * half.x, 0.0), half);
                if ui.interact(cell, ui.id().with(name), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() { self.tab = tab; }
                let colour = if self.tab == tab { on(accent) } else { ink };
                ui.painter().text(cell.center(), egui::Align2::CENTER_CENTER, name, egui::FontId::proportional(14.0), colour);
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add_space(6.0);
                if button(ui, "✔ Save changes", vec2(148.0, 34.0), accent, on(accent), Some(accent)) { action = Action::Save; }
            });
        });
        ui.add_space(10.0);
        let shown = ui.ctx().animate_bool_with_time(ui.id().with(("body", self.tab == Tab::Crop)), true, 0.2);
        ui.multiply_opacity(0.3 + 0.7 * shown);
        if self.tab == Tab::Crop {
            ui.horizontal(|ui| {
                ui.set_height(64.0);
                let Some((w, h)) = video else { ui.label("Crop isn’t available for this video (it has a rotation tag)."); return; };
                let k = w / h;
                for (name, ratio) in [("Free", None), ("Original", Some(k)), ("Square", Some(1.0)), ("16:9", Some(16.0 / 9.0)), ("9:16", Some(9.0 / 16.0)), ("4:5", Some(0.8))] {
                    let chosen = self.preset == name;
                    let (bg, fg) = if chosen { (accent, on(accent)) } else { (fill, ink) };
                    if button(ui, name, vec2(68.0, 34.0), bg, fg, None) { self.choose(name, ratio, k); }
                }
                if button(ui, "Reset", vec2(68.0, 34.0), fill, ink, None) { self.choose("Free", None, k); self.job.crop = full(); }
            });
            ui.vertical_centered(|ui| ui.label("Drag on the video or pull the corners"));
            return action;
        }
        let len = len.max(0.1);
        ui.horizontal(|ui| {
            ui.set_height(64.0);
            if button(ui, if paused { "▶" } else { "⏸" }, vec2(44.0, 44.0), fill, ink, None) { mpv.command(&["cycle", "pause"]); }
            let (area, _) = ui.allocate_exact_size(vec2(ui.available_width() - 6.0, 62.0), Sense::hover());
            let strip = area.shrink2(vec2(18.0, 4.0));
            let x = |t: f64| strip.left() + (t / len) as f32 * strip.width();
            let time = |x: f32| ((x - strip.left()) / strip.width()).clamp(0.0, 1.0) as f64 * len;
            let p = ui.painter().clone();
            p.rect_filled(strip, 4.0, fill);
            for (i, t) in self.thumbs.iter().enumerate() {
                let w = strip.width() / N as f32;
                let cell = Rect::from_min_size(strip.min + vec2(i as f32 * w, 0.0), vec2(w, strip.height()));
                p.image(t.id(), cell, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
            }
            let (a, b) = (x(self.job.start), x(self.job.end));
            let mut head = pos.clamp(0.0, len);
            let shade = Color32::from_black_alpha(170);
            p.rect_filled(Rect::from_x_y_ranges(strip.left()..=a, strip.y_range()), 0.0, shade);
            p.rect_filled(Rect::from_x_y_ranges(b..=strip.right(), strip.y_range()), 0.0, shade);
            p.rect_stroke(Rect::from_x_y_ranges(a..=b, area.y_range()), 6.0, Stroke::new(3.0_f32, accent), StrokeKind::Inside);
            let scrub = ui.interact(strip, ui.id().with("scrub"), Sense::click_and_drag());
            let mut seek = scrub.interact_pointer_pos().map(|q| time(q.x));
            for (is_start, edge) in [(true, a - 8.0), (false, b + 8.0)] {
                let handle = Rect::from_center_size(pos2(edge, area.center().y), vec2(16.0, area.height()));
                let h = ui.interact(handle.expand(5.0), ui.id().with(is_start), Sense::drag()).on_hover_cursor(egui::CursorIcon::ResizeHorizontal);
                let lit = ui.ctx().animate_bool_with_time(h.id.with("lit"), h.hovered() || h.dragged(), 0.12);
                p.rect_filled(handle.expand(3.0 * lit), 6.0, mix(accent, Color32::WHITE, 0.35 * lit));
                p.vline(handle.center().x, handle.center().y - 10.0..=handle.center().y + 10.0, Stroke::new(2.0_f32, on(accent)));
                if h.dragged() {
                    // move by the mouse delta so the handle never jumps under the cursor
                    let t = if is_start { self.job.start } else { self.job.end } + (h.drag_delta().x / strip.width()) as f64 * len;
                    if is_start { self.job.start = t.min(self.job.end - 0.2).max(0.0); seek = Some(self.job.start); }
                    else { self.job.end = t.max(self.job.start + 0.2).min(len); seek = Some(self.job.end); }
                    if !paused { mpv.command(&["set", "pause", "yes"]); }
                }
            }
            if let Some(t) = seek { mpv.scrub(t); head = t; }
            p.vline(x(head), strip.y_range(), Stroke::new(3.0_f32, Color32::WHITE));
            p.circle_filled(pos2(x(head), strip.top()), 5.0, Color32::WHITE);
        });
        ui.columns(3, |c| {
            c[0].label(format!("Start  {}", stamp(self.job.start)));
            c[1].vertical_centered(|ui| ui.label(egui::RichText::new(format!("{} kept", stamp(self.job.end - self.job.start))).color(accent).strong()));
            c[2].with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| ui.label(format!("End  {}", stamp(self.job.end))));
        });
        action
    }
}
