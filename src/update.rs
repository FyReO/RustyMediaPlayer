// Updates from GitHub Releases, using the curl and certutil that ship with Windows.
use std::path::PathBuf;
use std::process::Command;
use std::sync::Mutex;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
/// "owner/name", filled in automatically when GitHub Actions builds the app.
const REPO: Option<&str> = option_env!("GITHUB_REPOSITORY");

#[derive(Clone, PartialEq)]
pub enum State { Idle, Checking, Latest, Downloading(String), Ready(String, PathBuf), Failed(String) }
static STATE: Mutex<State> = Mutex::new(State::Idle);

pub fn state() -> State { STATE.lock().map_or(State::Idle, |s| s.clone()) }
fn set(s: State) { if let Ok(mut slot) = STATE.lock() { *slot = s; } }

/// Only an installed copy updates itself (the installer leaves unins000.exe beside it).
pub fn supported() -> bool {
    REPO.is_some() && std::env::current_exe().is_ok_and(|e| e.with_file_name("unins000.exe").exists())
}

fn quiet(program: &str) -> Command {
    let system = std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".into());
    #[allow(unused_mut)]
    let mut c = Command::new(format!("{system}\\System32\\{program}"));
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut c, 0x0800_0000); // no console window
    c
}

fn parts(v: &str) -> Vec<u32> { v.split('.').map(|n| n.parse().unwrap_or(0)).collect() }

fn fetch() -> Result<State, String> {
    let base = format!("https://github.com/{}/releases/latest/download", REPO.ok_or("No update source")?);
    let out = quiet("curl.exe").args(["-fsSL", "--max-time", "30", &format!("{base}/version.txt")]).output().map_err(|e| e.to_string())?;
    if !out.status.success() { return Err("Couldn’t reach GitHub".into()); }
    let text = String::from_utf8_lossy(&out.stdout);
    let mut lines = text.lines().map(str::trim);
    let version = lines.next().unwrap_or_default().to_string();
    let hash = lines.next().unwrap_or_default().to_lowercase();
    if parts(&version) <= parts(VERSION) { return Ok(State::Latest); }
    set(State::Downloading(version.clone()));
    let file = std::env::temp_dir().join(format!("RustyMediaPlayer-Setup-{version}.exe"));
    let ok = quiet("curl.exe").args(["-fsSL", "--max-time", "900", "-o"]).arg(&file)
        .arg(format!("{base}/RustyMediaPlayer-Setup.exe")).status().is_ok_and(|s| s.success());
    if !ok { return Err("Download failed".into()); }
    let sum = quiet("certutil.exe").arg("-hashfile").arg(&file).arg("SHA256").output().map_err(|e| e.to_string())?;
    let good = String::from_utf8_lossy(&sum.stdout).lines().any(|l| l.replace(' ', "").trim().to_lowercase() == hash);
    if hash.len() != 64 || !good {
        let _ = std::fs::remove_file(&file);
        return Err("Download didn’t match its checksum".into());
    }
    Ok(State::Ready(version, file))
}

pub fn check(wake: eframe::egui::Context) {
    if !supported() || matches!(state(), State::Checking | State::Downloading(_) | State::Ready(..)) { return; }
    set(State::Checking);
    std::thread::spawn(move || {
        set(fetch().unwrap_or_else(State::Failed));
        wake.request_repaint();
    });
}

/// Starts the downloaded installer silently. The caller should then close the player.
pub fn install(relaunch: bool) -> bool {
    let State::Ready(_, file) = state() else { return false };
    let mut c = Command::new(file);
    c.args(["/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART"]);
    if relaunch { c.args(["/RELAUNCH", "/CLOSEAPPLICATIONS"]); } else { c.args(["/KEEPOPEN", "/NOCLOSEAPPLICATIONS"]); }
    let ok = c.spawn().is_ok();
    if ok { set(State::Idle); }
    ok
}
