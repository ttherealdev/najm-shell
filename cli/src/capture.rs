use crate::paths;
use anyhow::{Context, Result, bail};
use serde_json::json;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

pub struct ShotOpts {
    pub copy: bool,
    pub save: bool,
    pub edit: bool,
    pub dir: Option<PathBuf>,
    pub format: String,
    pub quality: u8,
}

fn frozen() -> PathBuf {
    paths::cache("shot").join("frozen.png")
}

fn stamp() -> String {
    Command::new("date")
        .arg("+%Y-%m-%d_%H-%M-%S")
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "now".into())
}

fn user_dir(kind: &str, sub: &str, over: &Option<PathBuf>) -> Result<PathBuf> {
    let dir = match over {
        Some(d) if !d.as_os_str().is_empty() => {
            let s = d.to_string_lossy();
            PathBuf::from(s.replacen('~', &std::env::var("HOME").unwrap_or_default(), 1))
        }
        _ => {
            let home = PathBuf::from(std::env::var("HOME").unwrap_or_default());
            let xdg = Command::new("xdg-user-dir")
                .arg(kind)
                .output()
                .ok()
                .map(|o| PathBuf::from(String::from_utf8_lossy(&o.stdout).trim()))
                .filter(|p| !p.as_os_str().is_empty() && *p != home);
            xdg.unwrap_or_else(|| home.join(if kind == "PICTURES" { "Pictures" } else { "Videos" })).join(sub)
        }
    };
    std::fs::create_dir_all(&dir).with_context(|| format!("making {}", dir.display()))?;
    Ok(dir)
}

fn grim(output: &str, cursor: bool, to: &Path) -> Result<()> {
    if let Some(d) = to.parent() {
        std::fs::create_dir_all(d)?;
    }
    let mut c = Command::new("grim");
    if cursor {
        c.arg("-c");
    }
    let ok = c.args(["-o", output]).arg(to).status().context("running grim")?.success();
    if !ok {
        bail!("grim failed for {output}");
    }
    Ok(())
}

fn notify(title: &str, body: &str, icon: &str) {
    let _ = Command::new("notify-send")
        .args(["-a", "najm", "-i", icon, "-h", &format!("string:image-path:{icon}"), title, body])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
}

fn copy_file(path: &Path, mime: &str) {
    if let Ok(f) = std::fs::File::open(path) {
        let _ = Command::new("wl-copy").args(["--type", mime]).stdin(f).spawn();
    }
}

fn deliver(img: image::DynamicImage, o: &ShotOpts) -> Result<()> {
    let jpg = o.format == "jpg" || o.format == "jpeg";
    let ext = if jpg { "jpg" } else { "png" };
    let path = if o.save {
        user_dir("PICTURES", "Screenshots", &o.dir)?.join(format!("Screenshot_{}.{ext}", stamp()))
    } else {
        paths::cache("shot").join(format!("last.{ext}"))
    };
    if let Some(d) = path.parent() {
        std::fs::create_dir_all(d)?;
    }
    if jpg {
        let f = std::fs::File::create(&path)?;
        let mut enc = image::codecs::jpeg::JpegEncoder::new_with_quality(std::io::BufWriter::new(f), o.quality.clamp(10, 100));
        enc.encode_image(&img.to_rgb8())?;
    } else {
        img.save(&path)?;
    }
    if o.copy {
        copy_file(&path, if jpg { "image/jpeg" } else { "image/png" });
    }
    if o.edit {
        let _ = Command::new("swappy").arg("-f").arg(&path).arg("-o").arg(&path).spawn();
    }
    let what = match (o.save, o.copy) {
        (true, true) => "Saved and copied",
        (true, false) => "Saved",
        (false, true) => "Copied to the clipboard",
        _ => "Taken",
    };
    let name = if o.save { path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default() } else { String::new() };
    notify("Screenshot", format!("{what}\n{name}").trim(), &path.to_string_lossy());
    println!("{}", json!({ "path": path, "w": img.width(), "h": img.height(), "saved": o.save, "copied": o.copy }));
    Ok(())
}

pub fn freeze(output: &str, cursor: bool) -> Result<()> {
    let to = frozen();
    grim(output, cursor, &to)?;
    println!("{}", to.display());
    Ok(())
}

pub fn crop(x: f64, y: f64, w: f64, h: f64, scale: f64, o: &ShotOpts) -> Result<()> {
    let im = image::open(frozen()).context("no frozen screen to crop")?;
    let (iw, ih) = (im.width() as f64, im.height() as f64);
    let x0 = (x * scale).round().clamp(0.0, iw);
    let y0 = (y * scale).round().clamp(0.0, ih);
    let x1 = ((x + w) * scale).round().clamp(0.0, iw);
    let y1 = ((y + h) * scale).round().clamp(0.0, ih);
    if x1 - x0 < 2.0 || y1 - y0 < 2.0 {
        bail!("the selection is too small");
    }
    let part = im.crop_imm(x0 as u32, y0 as u32, (x1 - x0) as u32, (y1 - y0) as u32);
    deliver(part, o)
}

pub fn full(output: &str, cursor: bool, o: &ShotOpts) -> Result<()> {
    let to = paths::cache("shot").join("full.png");
    grim(output, cursor, &to)?;
    deliver(image::open(&to)?, o)
}

pub fn rec_path(dir: &Option<PathBuf>, container: &str) -> Result<()> {
    let ext = if container == "mkv" {
        "mkv"
    } else if container == "webm" {
        "webm"
    } else {
        "mp4"
    };
    let d = user_dir("VIDEOS", "Recordings", dir)?;
    println!("{}", d.join(format!("Recording_{}.{ext}", stamp())).display());
    Ok(())
}

pub fn rec_done(path: &Path, copy: bool) -> Result<()> {
    let size = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
    if size == 0 {
        notify("Recording failed", "Nothing was saved", "dialog-error");
        println!("{}", json!({ "path": path, "ok": false }));
        return Ok(());
    }
    let thumb = paths::cache("rec").join("last.jpg");
    std::fs::create_dir_all(thumb.parent().unwrap())?;
    let _ = Command::new("ffmpeg")
        .args(["-y", "-v", "error", "-sseof", "-0.5", "-i"])
        .arg(path)
        .args(["-frames:v", "1", "-vf", "scale=480:-1"])
        .arg(&thumb)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
    let secs: f64 = Command::new("ffprobe")
        .args(["-v", "error", "-show_entries", "format=duration", "-of", "csv=p=0"])
        .arg(path)
        .output()
        .ok()
        .and_then(|o| String::from_utf8_lossy(&o.stdout).trim().parse().ok())
        .unwrap_or(0.0);
    if copy {
        let uri = format!("file://{}", path.display());
        if let Ok(mut c) = Command::new("wl-copy").args(["--type", "text/uri-list"]).stdin(Stdio::piped()).spawn() {
            use std::io::Write;
            if let Some(s) = c.stdin.as_mut() {
                let _ = s.write_all(uri.as_bytes());
            }
        }
    }
    let mb = size as f64 / 1_048_576.0;
    let len = format!("{}:{:02}", (secs / 60.0) as u64, (secs % 60.0) as u64);
    let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    let icon = if thumb.exists() { thumb.to_string_lossy().to_string() } else { "video-x-generic".into() };
    notify("Recording saved", &format!("{name}\n{len}  ·  {mb:.1} MB{}", if copy { "  ·  copied" } else { "" }), &icon);
    println!("{}", json!({ "path": path, "ok": true, "thumb": thumb, "seconds": secs, "bytes": size }));
    Ok(())
}
