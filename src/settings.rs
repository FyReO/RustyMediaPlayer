// Theme, accent colour, hide delay and keybinds, saved beside the exe (stays portable).
use crate::update::{self, State};
use eframe::egui::{self, Color32, Key};

pub const KEYS: [(&str, Key); 13] = [("Play / pause", Key::Space), ("Back 5s", Key::ArrowLeft), ("Forward 5s", Key::ArrowRight),
    ("Volume up", Key::ArrowUp), ("Volume down", Key::ArrowDown), ("Fullscreen", Key::F), ("Previous frame", Key::Comma),
    ("Next frame", Key::Period), ("Mute", Key::M), ("Loop", Key::L), ("Previous video", Key::P), ("Next video", Key::N), ("Screenshot", Key::S)];

pub struct Settings { pub theme: usize, pub accent: [u8; 3], pub hide: f32, pub keys: [Key; 13], pub open: bool, pub win: Option<[f32; 4]>, pub max: bool, pub multi: bool, pub auto: bool, binding: Option<usize> }

fn env_dir(name: &str) -> std::path::PathBuf { std::env::var_os(name).map(Into::into).unwrap_or_else(std::env::temp_dir).join("RustyMediaPlayer") }
fn file() -> std::path::PathBuf { env_dir("APPDATA").join("settings.txt") }
/// Where earlier versions kept settings.
fn old_files() -> [std::path::PathBuf; 3] {
    let beside = std::env::current_exe().unwrap_or_default().with_file_name("rustymediaplayer-settings.txt");
    [env_dir("LOCALAPPDATA").join("rustymediaplayer-settings.txt"), beside.with_file_name("glassplay-settings.txt"), beside]
}

impl Settings {
    pub fn load() -> Self {
        let mut s = Settings { theme: 0, accent: [130, 200, 255], hide: 1.0, keys: KEYS.map(|k| k.1), open: false, win: None, max: true, multi: false, auto: true, binding: None };
        let text = std::fs::read_to_string(file()).or_else(|e| old_files().iter().find_map(|f| std::fs::read_to_string(f).ok()).ok_or(e));
        for line in text.unwrap_or_default().lines() {
            let Some((k, v)) = line.split_once('=') else { continue };
            match k {
                "win" => {
                    let n: Vec<f32> = v.split(',').filter_map(|n| n.parse().ok()).collect();
                    if n.len() == 5 { s.win = Some([n[0], n[1], n[2], n[3]]); s.max = n[4] != 0.0; }
                }
                "multi" => s.multi = v == "1",
                "auto" => s.auto = v == "1",
                "theme" => s.theme = v.parse().unwrap_or(0),
                "hide" => s.hide = v.parse().unwrap_or(1.0),
                "accent" => for (i, n) in v.split(',').take(3).enumerate() { s.accent[i] = n.parse().unwrap_or(128); },
                _ => if let (Ok(i), Some(key)) = (k.parse::<usize>(), Key::from_name(v)) { if i < KEYS.len() { s.keys[i] = key; } },
            }
        }
        s
    }
    pub fn save(&self) {
        let [r, g, b] = self.accent;
        let mut t = format!("theme={}\nhide={}\naccent={r},{g},{b}\n", self.theme, self.hide);
        t += &format!("multi={}\nauto={}\n", self.multi as u8, self.auto as u8);
        for (i, k) in self.keys.iter().enumerate() { t += &format!("{i}={}\n", k.name()); }
        if let Some([x, y, w, h]) = self.win { t += &format!("win={x},{y},{w},{h},{}\n", self.max as u8); }
        let _ = std::fs::create_dir_all(env_dir("APPDATA"));
        let _ = std::fs::write(file(), t);
    }
    pub fn accent(&self) -> Color32 { let [r, g, b] = self.accent; Color32::from_rgb(r, g, b) }
    /// (panel tint, text and icon colour, button fill)
    pub fn colors(&self) -> (Color32, Color32, Color32) {
        match self.theme {
            1 => (Color32::from_rgba_premultiplied(165, 170, 180, 185), Color32::from_gray(20), Color32::from_black_alpha(22)),
            2 => (Color32::from_rgb(8, 8, 10), Color32::WHITE, Color32::from_white_alpha(18)),
            _ => (Color32::from_rgba_premultiplied(14, 18, 28, 130), Color32::WHITE, Color32::from_white_alpha(18)),
        }
    }
    pub fn binding(&self) -> bool { self.binding.is_some() }
    pub fn window(&mut self, ctx: &egui::Context) {
        if !self.open { self.binding = None; return; }
        if let Some(i) = self.binding {
            let key = ctx.input(|x| x.events.iter().find_map(|e| if let egui::Event::Key { key, pressed: true, .. } = e { Some(*key) } else { None }));
            if let Some(k) = key {
                if k != Key::Escape {
                    let old = self.keys[i];
                    if let Some(j) = self.keys.iter().position(|x| *x == k) { self.keys[j] = old; } // swap, never duplicate
                    self.keys[i] = k;
                }
                self.binding = None;
                self.save();
            }
        }
        let mut open = true;
        let mut changed = false;
        egui::Window::new("Settings").open(&mut open).collapsible(false).resizable(false).default_pos([16.0, 50.0]).show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label("Theme");
                for (i, n) in ["Dark glass", "Light glass", "Solid black"].into_iter().enumerate() { changed |= ui.selectable_value(&mut self.theme, i, n).changed(); }
            });
            ui.horizontal(|ui| { ui.label("Accent colour"); changed |= ui.color_edit_button_srgb(&mut self.accent).changed(); });
            changed |= ui.add(egui::Slider::new(&mut self.hide, 0.5..=5.0).text("seconds before controls hide")).changed();
            changed |= ui.checkbox(&mut self.multi, "Allow more than one player window").changed();
            ui.separator();
            ui.label(format!("Version {}", update::VERSION));
            changed |= ui.checkbox(&mut self.auto, "Update automatically").changed();
            if update::supported() {
                ui.horizontal(|ui| {
                    let now = update::state();
                    let busy = matches!(now, State::Checking | State::Downloading(_));
                    if let State::Ready(v, _) = &now {
                        if ui.button(format!("Restart and update to {v}")).clicked() && update::install(true) {
                            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                        }
                    } else if ui.add_enabled(!busy, egui::Button::new("Check for updates")).clicked() {
                        update::check(ctx.clone());
                    }
                    match now {
                        State::Checking => { ui.label("Checking…"); }
                        State::Downloading(v) => { ui.label(format!("Downloading {v}…")); }
                        State::Latest => { ui.label("You’re up to date."); }
                        State::Failed(e) => { ui.label(e); }
                        _ => {}
                    }
                });
            } else {
                ui.label("Updates work in the installed version.");
            }
            ui.separator();
            ui.label("Keys (click one, then press the new key)");
            egui::ScrollArea::vertical().max_height(220.0).show(ui, |ui| {
                egui::Grid::new("keys").num_columns(2).show(ui, |ui| {
                    for i in 0..KEYS.len() {
                        ui.label(KEYS[i].0);
                        let text = if self.binding == Some(i) { "Press a key…" } else { self.keys[i].name() };
                        if ui.button(text).clicked() { self.binding = Some(i); }
                        ui.end_row();
                    }
                });
            });
            if ui.button("Reset keys").clicked() { self.keys = KEYS.map(|k| k.1); changed = true; }
        });
        self.open = open;
        if changed { self.save(); }
    }
}
