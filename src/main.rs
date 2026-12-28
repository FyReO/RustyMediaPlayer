#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod edit;
mod editor;
mod extras;
mod glass;
mod menu;
mod mpv;
mod settings;
mod thumbs;
mod update;

use eframe::{egui, egui_glow, glow::HasContext};
use egui::{Color32, Key};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

struct Player {
    mpv: Result<Arc<mpv::Mpv>, String>,
    glass: Arc<Mutex<glass::Glass>>,
    active: Instant,
    loaded: bool,
    volume: f64,
    path: std::path::PathBuf,
    edit: Option<editor::Editor>,
    saving: Option<std::sync::mpsc::Receiver<Result<std::path::PathBuf, String>>>,
    note: String,
    set: settings::Settings,
    previews: Option<thumbs::Previews>,
    looping: bool,
    margin: f32,
    dock: egui::Vec2,
    queued: Option<std::path::PathBuf>,
    speed_open: bool,
    zoom: extras::Zoom,
    size_open: bool,
    size_mb: f64,
    started: Instant,
    frames: u32,
    noted: String,
    noted_at: Instant,
    speed_glass: Arc<Mutex<glass::Glass>>,
    announced: bool,
}

const TYPES: [&str; 11] = ["mp4", "mkv", "avi", "mov", "webm", "wmv", "flv", "m4v", "ts", "mpg", "mpeg"];

/// Wheel notches this frame (positive is up).
fn wheel(ctx: &egui::Context) -> f32 {
    ctx.input(|i| i.events.iter().map(|e| if let egui::Event::MouseWheel { delta, .. } = e { delta.y.clamp(-1.0, 1.0) } else { 0.0 }).sum())
}

fn time(s: f64) -> String {
    let s = s.max(0.0) as u64;
    if s >= 3600 { format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60) } else { format!("{}:{:02}", s / 60, s % 60) }
}

impl Player {
    fn open(&mut self, path: &std::path::Path) {
        if let Ok(m) = &self.mpv {
            m.command(&["loadfile", &path.to_string_lossy()]);
            m.command(&["set", "pause", "no"]);
            self.loaded = true;
            self.path = path.to_path_buf();
            self.edit = None;
            self.previews = None;
            self.zoom.reset(m);
            self.note.clear();
        }
    }
    fn finish_save(&mut self) {
        let Some(done) = self.saving.as_ref().and_then(|r| r.try_recv().ok()) else { return };
        self.saving = None;
        match done {
            Ok(p) => {
                let name = p.file_name().unwrap_or_default().to_string_lossy().into_owned();
                self.open(&p);
                self.note = format!("Saved as {name}");
            }
            Err(e) => self.note = e,
        }
    }
    fn neighbour(&mut self, step: isize) {
        let Some(dir) = self.path.parent() else { return };
        let mut all: Vec<_> = std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path())
            .filter(|p| *p == self.path || (p.extension().is_some_and(|x| TYPES.contains(&x.to_string_lossy().to_lowercase().as_str()))
                && !p.to_string_lossy().contains(" (original"))) // skip edit backups
            .collect();
        all.sort_by_key(|p| p.to_string_lossy().to_lowercase());
        if let Some(i) = all.iter().position(|p| *p == self.path) {
            let next = all[(i as isize + step).rem_euclid(all.len() as isize) as usize].clone();
            self.open(&next);
        }
    }
    fn volume_to(&mut self, v: f64, m: &mpv::Mpv) {
        self.volume = v.clamp(0.0, 130.0);
        m.command(&["set", "volume", &self.volume.to_string()]);
        m.command(&["set", "mute", "no"]);
    }
    /// One entry point for keys and buttons; numbers match settings::KEYS.
    fn act(&mut self, i: usize, m: &mpv::Mpv, full: &mut bool) {
        match i {
            0 => m.command(&["cycle", "pause"]),
            1 => m.command(&["seek", "-5"]),
            2 => m.command(&["seek", "5"]),
            3 => self.volume_to(self.volume + 5.0, m),
            4 => self.volume_to(self.volume - 5.0, m),
            5 => *full = !*full,
            6 => m.command(&["frame-back-step"]),
            7 => m.command(&["frame-step"]),
            8 => m.command(&["cycle", "mute"]),
            9 => { self.looping = !self.looping; m.command(&["set", "loop-file", if self.looping { "inf" } else { "no" }]); }
            10 => self.neighbour(-1),
            12 => if self.loaded { self.note = extras::screenshot(m, &self.path); },
            _ => self.neighbour(1),
        }
    }
    fn toast(&mut self, ctx: &egui::Context) {
        const STAY: f32 = 3.5;
        if self.note != self.noted || self.saving.is_some() {
            self.noted = self.note.clone();
            self.noted_at = Instant::now();
        }
        let age = self.noted_at.elapsed().as_secs_f32();
        if self.note.is_empty() { return; }
        if age > STAY { self.note.clear(); return; }
        let fade = (age / 0.18).min((STAY - age) / 0.4).clamp(0.0, 1.0);
        let fade = if self.saving.is_some() { 1.0 } else { fade };
        let (tint, ink, _) = self.set.colors();
        let accent = self.set.accent();
        egui::Area::new(egui::Id::new("toast")).order(egui::Order::Foreground).interactable(false)
            .anchor(egui::Align2::CENTER_TOP, [0.0, 16.0 - (1.0 - fade) * 10.0]).show(ctx, |ui| {
                ui.multiply_opacity(fade);
                egui::Frame::NONE.fill(Color32::from_rgb(tint.r(), tint.g(), tint.b())).corner_radius(10).inner_margin(egui::Margin::symmetric(14, 9))
                    .stroke(egui::Stroke::new(1.0_f32, accent)).show(ui, |ui| {
                        ui.set_max_width((ctx.screen_rect().width() - 80.0).min(460.0));
                        ui.add(egui::Label::new(egui::RichText::new(&self.note).color(ink)).wrap());
                    });
            });
        ctx.request_repaint_after(Duration::from_millis(16));
    }
    fn pick(&mut self) {
        if let Some(p) = rfd::FileDialog::new().add_filter("Video", &TYPES).add_filter("All files", &["*"]).pick_file() {
            self.open(&p);
        }
    }
}

impl eframe::App for Player {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        if let Ok(m) = &self.mpv { m.pump(); }
        if self.frames != u32::MAX {
            self.frames += 1;
            // open filling the screen; set again here in case the hidden window dropped it
            if self.frames == 1 { ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(true)); }
            let ready = !self.loaded || self.mpv.as_ref().is_ok_and(|m| m.get("dwidth") > 0.0);
            if (self.frames > 3 && ready) || self.started.elapsed() > Duration::from_millis(700) {
                menu::reveal();
                self.frames = u32::MAX;
            } else { ctx.request_repaint(); }
        }
        ctx.input(|i| {
            let v = i.viewport();
            if v.fullscreen == Some(true) || v.minimized == Some(true) { return; }
            let (Some(outer), Some(inner)) = (v.outer_rect, v.inner_rect) else { return };
            self.set.max = v.maximized == Some(true);
            let old = self.set.win.unwrap_or([0.0, 0.0, 1100.0, 650.0]);
            let size = if self.set.max { egui::vec2(old[2], old[3]) } else { inner.size() };
            self.set.win = Some([outer.min.x, outer.min.y, size.x, size.y]);
        });
        self.finish_save();
        if !self.announced {
            if let update::State::Ready(v, _) = update::state() {
                self.announced = true;
                self.note = if self.set.auto { format!("Update {v} is ready. It installs when you close the player.") } else { format!("Update {v} is ready in Settings.") };
            }
        }
        if let Some(p) = menu::incoming() { self.queued = Some(p); }
        if self.saving.is_none() { if let Some(p) = self.queued.take() { self.open(&p); } }
        if let Some(p) = ctx.input(|_| if self.saving.is_some() { None } else { Some(()) }).and_then(|_| ctx.input(|i| i.raw.dropped_files.first().and_then(|f| f.path.clone()))) { self.open(&p); }
        if ctx.input(|i| !i.events.is_empty()) { self.active = Instant::now(); }
        let mpv = match &self.mpv {
            Ok(m) => m.clone(),
            Err(e) => { egui::CentralPanel::default().show(ctx, |ui| ui.centered_and_justified(|ui| ui.label(e))); return; }
        };
        let mut full = ctx.input(|i| i.viewport().fullscreen.unwrap_or(false));
        let was_full = full;
        let (mut open, mut toggle) = (false, false);
        match menu::take() {
            menu::OPEN => open = true,
            menu::PREV => self.neighbour(-1),
            menu::NEXT => self.neighbour(1),
            menu::EXIT => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            menu::PREFS => self.set.open = true,
            menu::SHOT if self.loaded => self.note = extras::screenshot(&mpv, &self.path),
            menu::SIZE if self.loaded => self.size_open = true,
            id @ (menu::TRIM | menu::CROP) if self.loaded && self.saving.is_none() => {
                if self.edit.is_none() {
                    self.edit = Some(editor::Editor::new(&self.path, mpv.get("duration"), ctx));
                    self.note.clear();
                }
                if let Some(e) = &mut self.edit { e.show_crop(id == menu::CROP); }
            }
            _ => {}
        }
        if !self.set.binding() {
            let pressed: Vec<usize> = ctx.input(|i| (0..13).filter(|&n| i.key_pressed(self.set.keys[n])).collect());
            for n in pressed { self.act(n, &mpv, &mut full); }
            ctx.input(|i| {
                if i.key_pressed(Key::Escape) { full = false; }
                open = i.modifiers.command && i.key_pressed(Key::O);
            });
        }
        let paused = mpv.flag("pause");
        let show = !self.loaded || self.edit.is_some() || self.speed_open || self.saving.is_some() || self.active.elapsed() < Duration::from_secs_f32(self.set.hide) || self.set.open
            || ctx.is_using_pointer() || ctx.pointer_hover_pos().is_some_and(|p| p.y > ctx.screen_rect().bottom() - 90.0);
        egui::CentralPanel::default().frame(egui::Frame::NONE.fill(Color32::BLACK)).show(ctx, |ui| {
            let screen = ui.max_rect();
            let video = mpv.clone();
            ui.painter().add(egui::PaintCallback { rect: screen, callback: Arc::new(egui_glow::CallbackFn::new(move |info, p| {
                let fbo = p.intermediate_fbo().map_or(0, |f| f.0.get() as i32);
                let [w, h] = info.screen_size_px;
                video.render(fbo, w as i32, h as i32);
                unsafe { p.gl().bind_framebuffer(eframe::glow::FRAMEBUFFER, p.intermediate_fbo()); }
            })) });
            let click = ui.interact(screen, ui.id().with("video"), egui::Sense::click_and_drag());
            // wheel over the picture zooms at the cursor, dragging moves a zoomed picture
            let (vw, vh) = (mpv.get("dwidth") as f32, mpv.get("dheight") as f32);
            if self.edit.is_some() { self.zoom.reset(&mpv); }
            else if vw > 0.0 && vh > 0.0 {
                let turned = mpv.get("video-params/rotate") % 180.0 != 0.0;
                let size = if turned { egui::vec2(vh, vw) } else { egui::vec2(vw, vh) };
                let steps = if click.hovered() { wheel(ctx) } else { 0.0 };
                self.zoom.update(&mpv, screen, size, ctx.pointer_hover_pos().unwrap_or(screen.center()), steps, click.drag_delta());
            }
            if self.edit.is_none() {
                if click.double_clicked() { full = !full; } else if click.clicked() && self.loaded { toggle = true; }
            }
            if !self.loaded {
                ui.painter().text(screen.center(), egui::Align2::CENTER_CENTER, "Drop a video here, or press Ctrl+O",
                    egui::FontId::proportional(20.0), Color32::from_gray(190));
            }
            let height = if self.edit.is_some() { editor::HEIGHT } else { 80.0 };
            let margin = if self.edit.is_some() { height / screen.height() } else { 0.0 };
            if margin != self.margin { self.margin = margin; mpv.command(&["set", "video-margin-ratio-bottom", &margin.to_string()]); }
            let rotated = mpv.get("video-params/rotate") != 0.0;
            let (vw, vh) = (mpv.get("dwidth") as f32, mpv.get("dheight") as f32);
            let dims = (vw > 0.0 && vh > 0.0 && !rotated).then_some((vw, vh));
            if let (Some(e), Some((vw, vh))) = (&mut self.edit, dims) {
                let area = egui::Rect::from_min_max(screen.min, screen.max - egui::vec2(0.0, height));
                let k = (area.width() / vw).min(area.height() / vh);
                e.overlay(ui, &click, egui::Rect::from_center_size(area.center(), egui::vec2(vw, vh) * k));
            }
            if !show { ctx.set_cursor_icon(egui::CursorIcon::None); return; }

            // Full-width strip in a window; in fullscreen a short dock you can drag around.
            let editing = self.edit.is_some();
            let (tint, ink, fill) = self.set.colors();
            let accent = self.set.accent();
            let (bar, radius) = if full && !editing {
                let w = (screen.width() - 32.0).min(640.0);
                let home = egui::pos2(screen.center().x - w / 2.0, screen.bottom() - height - 14.0);
                let at = (home + self.dock).clamp(screen.min, screen.max - egui::vec2(w, height));
                self.dock = at - home;
                (egui::Rect::from_min_size(at, egui::vec2(w, height)), 14.0)
            } else {
                (egui::Rect::from_min_max(egui::pos2(screen.left(), screen.bottom() - height), screen.max), 0.0)
            };
            // the editor slides up when it opens
            let rise = ctx.animate_bool_with_time(egui::Id::new("editor rise"), editing, 0.22);
            let bar = if editing { bar.translate(egui::vec2(0.0, (1.0 - rise) * (1.0 - rise) * height)) } else { bar };
            let glass = self.glass.clone();
            ui.painter().add(egui::PaintCallback { rect: bar, callback: Arc::new(egui_glow::CallbackFn::new(move |info, p| {
                let v = info.viewport_in_pixels();
                let r = (radius * info.pixels_per_point) as i32;
                if let Ok(mut g) = glass.lock() {
                    unsafe { g.draw(p.gl(), p.intermediate_fbo(), v.left_px, v.from_bottom_px, v.width_px, v.height_px, r); }
                }
            })) });
            ui.painter().rect(bar, radius, tint,
                egui::Stroke::new(1.0_f32, Color32::from_white_alpha(45)), egui::StrokeKind::Inside);
            let handle = ui.interact(bar, ui.id().with("bar"), egui::Sense::click_and_drag());
            if full && !editing {
                self.dock += handle.drag_delta();
                if handle.double_clicked() { self.dock = egui::Vec2::ZERO; }
            }

            ui.allocate_new_ui(egui::UiBuilder::new().max_rect(bar.shrink2(egui::vec2(12.0, 7.0))), |ui| {
                ui.visuals_mut().override_text_color = Some(ink);
                ui.visuals_mut().selection.bg_fill = accent;
                let (mut pos, len) = (mpv.get("time-pos"), mpv.get("duration"));
                if let Some(e) = &mut self.edit {
                    match e.panel(ui, &mpv, len, dims, self.saving.is_some(), (ink, fill)) {
                        editor::Action::Cancel => self.edit = None,
                        editor::Action::Save => {
                            let (tx, rx) = std::sync::mpsc::channel();
                            let (src, job, wake) = (self.path.clone(), e.job, ctx.clone());
                            std::thread::spawn(move || { let _ = tx.send(edit::save(&src, &job, len)); wake.request_repaint(); });
                            self.saving = Some(rx);
                            mpv.command(&["set", "pause", "yes"]);
                        }
                        editor::Action::None => {}
                    }
                    return;
                }
                ui.horizontal(|ui| {
                    ui.label(time(pos));
                    ui.spacing_mut().slider_width = (ui.available_width() - 56.0).max(80.0);
                    let s = ui.add(egui::Slider::new(&mut pos, 0.0..=len.max(0.1)).show_value(false).trailing_fill(true));
                    if s.changed() { mpv.scrub(pos); }
                    ui.label(time(len));
                    // hover preview: picture and time above the pointer
                    if let (true, Some(m)) = (self.loaded, s.hover_pos().or(s.interact_pointer_pos())) {
                        let k = s.rect.height() / 2.5;
                        let t = ((m.x - s.rect.left() - k) / (s.rect.width() - 2.0 * k)).clamp(0.0, 1.0) as f64 * len;
                        let (path, wake) = (self.path.clone(), ctx.clone());
                        let tex = self.previews.get_or_insert_with(|| thumbs::Previews::new(path, wake)).at(ctx, t, len);
                        let above = if bar.top() > 140.0 { bar.top() - 6.0 } else { bar.bottom() + 120.0 };
                        let x = m.x.clamp(screen.left() + 84.0, screen.right() - 84.0);
                        let card = egui::Rect::from_min_max(egui::pos2(x - 84.0, above - 116.0), egui::pos2(x + 84.0, above));
                        let p = ctx.layer_painter(egui::LayerId::new(egui::Order::Tooltip, egui::Id::new("preview")));
                        p.rect_filled(card, 8.0, Color32::from_black_alpha(220));
                        let pic = egui::Rect::from_min_size(card.min + egui::vec2(4.0, 4.0), egui::vec2(160.0, 90.0));
                        if let Some(id) = tex { p.image(id, pic, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), Color32::WHITE); }
                        p.text(egui::pos2(x, card.bottom() - 11.0), egui::Align2::CENTER_CENTER, time(t), egui::FontId::proportional(13.0), Color32::WHITE);
                    }
                });
                ui.horizontal(|ui| {
                    let b = |ui: &mut egui::Ui, t: &str, size: f32, on: bool| ui.add(egui::Button::new(egui::RichText::new(t).size(size * 0.5).color(if on { Color32::BLACK } else { ink }))
                        .corner_radius(8).min_size(egui::vec2(size, size)).fill(if on { accent } else { fill })).clicked();
                    if b(ui, if paused { "▶" } else { "⏸" }, 40.0, false) { toggle = true; }
                    ui.add_space(6.0);
                    if b(ui, "⏮", 28.0, false) { self.act(10, &mpv, &mut full); }
                    if b(ui, "⏹", 28.0, false) { mpv.command(&["set", "pause", "yes"]); mpv.command(&["seek", "0", "absolute"]); }
                    if b(ui, "⏭", 28.0, false) { self.act(11, &mpv, &mut full); }
                    ui.add_space(6.0);
                    if b(ui, "🔁", 28.0, self.looping) { self.act(9, &mpv, &mut full); }
                    let speed = mpv.get("speed").max(0.25);
                    {
                        let button = ui.add(egui::Button::new(egui::RichText::new(format!("{speed}×")).color(ink)).corner_radius(8).min_size(egui::vec2(52.0, 28.0)).fill(fill));
                        if button.clicked() { self.speed_open = !self.speed_open; }
                        if button.secondary_clicked() { self.speed_open = false; mpv.command(&["set", "speed", "1"]); }
                        if self.speed_open { extras::speed_popup(ctx, button.rect.center().x, bar, speed, (tint, ink, accent), self.speed_glass.clone(), &mpv); }

                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if b(ui, "⛶", 28.0, false) { full = !full; }
                        ui.spacing_mut().slider_width = 80.0;
                        let mut vol = self.volume;
                        let slider = ui.add(egui::Slider::new(&mut vol, 0.0..=130.0).show_value(false).trailing_fill(true));
                        if slider.changed() { self.volume_to(if (vol - 100.0).abs() < 7.0 { 100.0 } else { vol }, &mpv); }
                        let knob = slider.rect.height() / 2.5;
                        let x = egui::lerp(slider.rect.left() + knob..=slider.rect.right() - knob, 100.0 / 130.0);
                        if self.volume != 100.0 { ui.painter().circle_filled(egui::pos2(x, slider.rect.center().y), 3.5, ink.gamma_multiply(0.6)); }
                        let slider = slider.on_hover_text(format!("Volume {:.0}% (scroll to change)", self.volume));
                        let (r, icon) = ui.allocate_exact_size(egui::vec2(22.0, 20.0), egui::Sense::click());
                        let p = |x: f32, y: f32| r.center() + egui::vec2(x, y);
                        let line = egui::Stroke::new(1.6_f32, ink);
                        ui.painter().rect_filled(egui::Rect::from_two_pos(p(-9.0, -3.0), p(-5.0, 3.0)), 0.0, ink);
                        ui.painter().add(egui::Shape::convex_polygon(vec![p(-5.0, -3.0), p(0.0, -7.0), p(0.0, 7.0), p(-5.0, 3.0)], ink, egui::Stroke::NONE));
                        if mpv.flag("mute") {
                            ui.painter().line_segment([p(3.0, -3.0), p(9.0, 3.0)], line);
                            ui.painter().line_segment([p(3.0, 3.0), p(9.0, -3.0)], line);
                        } else {
                            ui.painter().line(vec![p(3.0, -3.5), p(5.0, 0.0), p(3.0, 3.5)], line);
                            ui.painter().line(vec![p(6.0, -6.0), p(9.0, 0.0), p(6.0, 6.0)], line);
                        }
                        let over = slider.hovered() || icon.hovered();
                        let steps = if over { wheel(ctx) } else { 0.0 };
                        if steps != 0.0 { self.volume_to(self.volume + 5.0 * steps.round() as f64, &mpv); }
                        if icon.on_hover_text("Mute").clicked() { mpv.command(&["cycle", "mute"]); }
                    });
                });
            });
        });
        self.set.window(ctx);
        self.toast(ctx);
        if self.size_open {
            let (mut open, mut go) = (true, false);
            egui::Window::new("Export to target size").open(&mut open).collapsible(false).resizable(false).anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0]).show(ctx, |ui| {
                ui.horizontal(|ui| {
                    for mb in [10.0, 25.0, 50.0, 100.0] { ui.selectable_value(&mut self.size_mb, mb, format!("{mb} MB")); }
                    ui.add(egui::DragValue::new(&mut self.size_mb).range(1.0..=4000.0).suffix(" MB"));
                });
                ui.label(if self.edit.is_some() { "Uses your current trim and crop." } else { "Exports the whole video. Trim first to keep more quality." });
                go = ui.add_enabled(self.saving.is_none(), egui::Button::new("Export")).clicked();
            });
            self.size_open = open && !go;
            if go {
                let job = self.edit.as_ref().map_or(edit::Job { start: 0.0, end: mpv.get("duration"), crop: edit::full() }, |e| e.job);
                let (tx, rx) = std::sync::mpsc::channel();
                let (src, mb, wake) = (self.path.clone(), self.size_mb, ctx.clone());
                std::thread::spawn(move || { let _ = tx.send(extras::export_to_size(&src, &job, mb)); wake.request_repaint(); });
                self.saving = Some(rx);
                self.note = format!("Exporting to {mb} MB…");
            }
        }
        if toggle { mpv.command(&["cycle", "pause"]); }
        menu::show(!full);
        if full != was_full { ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(full)); }
        if open { self.pick(); }
        if mpv.pump() { ctx.request_repaint_after(Duration::from_millis(8)); }
        else if show && self.edit.is_none() { ctx.request_repaint_after(Duration::from_millis(200)); }
    }

    fn on_exit(&mut self, _: Option<&eframe::glow::Context>) {
        self.set.save();
        if let Ok(m) = &self.mpv { m.shutdown(); }
        if self.set.auto { update::install(false); }
    }
}

fn main() -> eframe::Result {
    let file = std::env::args_os().nth(1);
    let saved = settings::Settings::load();
    // One window by default: hand the file to the player that is already open.
    if menu::hand_over(file.as_deref().map(std::path::Path::new), saved.multi) { return Ok(()); }
    let mut viewport = egui::ViewportBuilder::default().with_inner_size([1100.0, 650.0]).with_min_inner_size([640.0, 360.0])
        .with_drag_and_drop(true).with_icon(egui::IconData { rgba: include_bytes!("../icon.rgba").to_vec(), width: 64, height: 64 }).with_maximized(true);
    if let Some([x, y, w, h]) = saved.win {
        viewport = viewport.with_inner_size([w, h]);
        if menu::on_screen(x + 100.0, y + 20.0) { viewport = viewport.with_position([x, y]); }
    }
    menu::cloak();
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    eframe::run_native("RustyMediaPlayer", options, Box::new(move |cc| {
        menu::install(cc);
        let mpv = match cc.get_proc_address {
            Some(get) => mpv::Mpv::new(get, cc.egui_ctx.clone()).map(Arc::new),
            None => Err("OpenGL is not available".into()),
        };
        let mut player = Player { mpv, glass: Default::default(), active: Instant::now(), loaded: false, volume: 100.0, path: Default::default(), edit: None, saving: None, note: String::new(), set: settings::Settings::load(), previews: None, looping: false, margin: 0.0, dock: egui::Vec2::ZERO, queued: None, speed_open: false, zoom: Default::default(), size_open: false, size_mb: 10.0, started: Instant::now(), frames: 0, noted: String::new(), noted_at: Instant::now(), speed_glass: Default::default(), announced: false };
        if player.set.auto { update::check(cc.egui_ctx.clone()); }
        if let Some(f) = file { player.open(std::path::Path::new(&f)); }
        Ok(Box::new(player))
    }))
}