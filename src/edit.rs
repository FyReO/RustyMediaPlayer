// Trim/crop state and saving. The original is only touched after a successful encode.
use std::path::{Path, PathBuf};

#[derive(Clone, Copy)]
pub struct Job { pub start: f64, pub end: f64, pub crop: eframe::egui::Rect } // crop is 0..1 of the picture

pub fn full() -> eframe::egui::Rect {
    eframe::egui::Rect::from_min_max(eframe::egui::Pos2::ZERO, eframe::egui::pos2(1.0, 1.0))
}

pub fn free_name(src: &Path, tag: &str, ext: &str) -> PathBuf {
    let stem = src.file_stem().unwrap_or_default().to_string_lossy().into_owned();
    (1..).map(|n| src.with_file_name(if n == 1 { format!("{stem} ({tag}).{ext}") } else { format!("{stem} ({tag} {n}).{ext}") }))
        .find(|p| !p.exists()).unwrap()
}

// Graphics card encoders first (NVIDIA, AMD, Intel), then the processor, which always works.
const ENCODERS: [(&str, &str); 4] = [("h264_nvenc", "preset=p4,rc=vbr,cq=20,b=0"), ("h264_amf", "quality=speed,rc=cqp,qp_i=20,qp_p=22"),
    ("h264_qsv", "preset=veryfast,global_quality=20"), ("libx264", "crf=19,preset=veryfast")];

/// Writes a new "name (trimmed)" file. The original is never touched.
pub fn save(src: &Path, e: &Job, len: f64) -> Result<PathBuf, String> {
    let ext = src.extension().unwrap_or_default().to_string_lossy().to_lowercase();
    let ext = if ["mp4", "mkv", "mov", "m4v"].contains(&ext.as_str()) { ext } else { "mp4".into() };
    let trimmed = e.start > 0.05 || e.end < len - 0.05;
    let tag = match (trimmed, e.crop != full()) {
        (true, true) => "trimmed and cropped",
        (true, false) => "trimmed",
        (false, true) => "cropped",
        (false, false) => return Err("Nothing to save yet".into()),
    };
    let tmp = free_name(src, "saving", &ext);
    let c = e.crop;
    let vf = format!("lavfi=[crop=trunc(iw*{:.5}/2)*2:trunc(ih*{:.5}/2)*2:iw*{:.5}:ih*{:.5}]", c.width(), c.height(), c.min.x, c.min.y);
    for (codec, settings) in ENCODERS {
        let opts = [("start", format!("{:.3}", e.start)), ("end", format!("{:.3}", e.end)), ("vf", vf.clone()),
            ("ovc", codec.into()), ("ovcopts", settings.into()), ("hwdec", "auto-copy-safe".into())];
        let done = crate::mpv::export(&src.to_string_lossy(), &tmp.to_string_lossy(), &opts).is_ok();
        // an encoder that is missing can leave a file with sound only, so check for a picture
        if done && crate::thumbs::frame(&tmp, 0.0, 16, 16).is_some() {
            let out = free_name(src, tag, &ext);
            return std::fs::rename(&tmp, &out).map(|_| out).map_err(|e| e.to_string());
        }
        let _ = std::fs::remove_file(&tmp);
    }
    Err("Could not save. Your video was not changed.".into())
}
