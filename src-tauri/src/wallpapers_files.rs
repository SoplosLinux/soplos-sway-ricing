// The page "Wallpapers": the wallpaper of Sway lives in `~/.config/sway/wallpaper.conf`, one
// line `output * bg "<path>" <mode>` (the same file soplos-wallpaper rewrites). Also the list of
// images that the pages "Wallpapers" and "Login and lock" show.

use crate::textfile;
use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};

pub const MODES: [&str; 5] = ["fill", "fit", "stretch", "center", "tile"];
const EXT: [&str; 4] = ["png", "jpg", "jpeg", "webp"];
const MAX_IMAGES: usize = 400;

#[derive(Serialize, Debug, PartialEq)]
pub struct Current {
    pub path: Option<String>,
    pub mode: String,
}

#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct WallpaperState {
    pub current: Current,
    pub can_apply: bool,
}

pub fn parse(text: &str) -> Current {
    for line in text.lines() {
        let t = line.trim();
        if t.starts_with('#') { continue; }
        if let Some(rest) = t.strip_prefix("output") {
            let rest = rest.trim_start();
            if let Some(i) = rest.find(" bg ") {
                let bg = rest[i + 4..].trim();
                if let Some(q) = bg.strip_prefix('"') {
                    if let Some(end) = q.find('"') {
                        let mode = q[end + 1..].split_whitespace().next().unwrap_or("fill");
                        return Current { path: Some(q[..end].to_string()), mode: mode.to_string() };
                    }
                }
                let mut w = bg.split_whitespace();
                let path = w.next().map(|s| s.to_string());
                return Current { path, mode: w.next().unwrap_or("fill").to_string() };
            }
        }
    }
    Current { path: None, mode: "fill".into() }
}

/// A path is accepted when it is absolute, exists, is an image and has nothing that could break
/// the line of the file.
pub fn check_image(path: &str) -> Result<(), String> {
    let p = Path::new(path);
    let ext_ok = p.extension().and_then(|e| e.to_str()).map_or(false, |e| EXT.contains(&e.to_lowercase().as_str()));
    if !p.is_absolute() || !ext_ok || path.contains(['"', '\n', '\r']) || !p.is_file() { return Err("not an image".into()); }
    Ok(())
}

pub fn render(old: &str, path: &str, mode: &str) -> String {
    let line = format!("output * bg \"{path}\" {mode}");
    let mut done = false;
    let mut out: Vec<String> = Vec::new();
    for l in old.lines() {
        let t = l.trim();
        if !done && !t.starts_with('#') && t.starts_with("output") && t.contains(" bg ") {
            out.push(line.clone());
            done = true;
        } else {
            out.push(l.to_string());
        }
    }
    if !done { out.insert(0, line); }
    let mut r = out.join("\n");
    r.push('\n');
    r
}

fn walk(dir: &Path, depth: u32, out: &mut Vec<String>) {
    let Ok(rd) = fs::read_dir(dir) else { return };
    let mut entries: Vec<PathBuf> = rd.flatten().map(|e| e.path()).collect();
    entries.sort();
    for p in entries {
        if out.len() >= MAX_IMAGES { return; }
        if p.is_dir() {
            // The leftovers of the Xfce edition are not wallpapers of Sway.
            if p.file_name().and_then(|n| n.to_str()) == Some("xfce") { continue; }
            if depth > 0 { walk(&p, depth - 1, out); }
        } else if p.extension().and_then(|e| e.to_str()).map_or(false, |e| EXT.contains(&e.to_lowercase().as_str())) {
            if let Some(s) = p.to_str() { out.push(s.to_string()); }
        }
    }
}

/// The pictures of one folder and of the folders inside it, in order.
pub fn scan(folder: &Path) -> Vec<String> {
    let mut out = Vec::new();
    walk(folder, 3, &mut out);
    out
}

pub fn read_state(conf: &Path, can_apply: bool) -> WallpaperState {
    let current = parse(&textfile::read(conf).unwrap_or_default());
    WallpaperState { current, can_apply }
}

pub fn write(conf: &Path, path: &str, mode: &str, can_apply: bool) -> Result<WallpaperState, String> {
    if !can_apply { return Err("not a session of Sway".into()); }
    check_image(path)?;
    if !MODES.contains(&mode) { return Err("unknown mode".into()); }
    let old = textfile::read(conf).unwrap_or_default();
    textfile::save(conf, &render(&old, path, mode))?;
    Ok(read_state(conf, can_apply))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn reads_the_line() {
        let c = parse("# x\noutput * bg \"/a b/c.png\" fit\n");
        assert_eq!((c.path.as_deref(), c.mode.as_str()), (Some("/a b/c.png"), "fit"));
        assert_eq!(parse("").path, None);
        assert_eq!(parse("output * bg /x.png fill").path.as_deref(), Some("/x.png"));
    }
    #[test] fn replaces_only_that_line() {
        let r = render("# keep\noutput * bg \"/a.png\" fill\noutput HDMI-A-1 mode 1920x1080\n", "/b.png", "fit");
        assert_eq!(r, "# keep\noutput * bg \"/b.png\" fit\noutput HDMI-A-1 mode 1920x1080\n");
        assert_eq!(render("", "/b.png", "fill"), "output * bg \"/b.png\" fill\n");
    }
    #[test] fn refuses_strange_paths() {
        assert!(check_image("rel.png").is_err());
        assert!(check_image("/etc/passwd").is_err());
        assert!(check_image("/tmp/a\"b.png").is_err());
    }
    #[test] fn lists_images_and_writes() {
        let d = std::env::temp_dir().join(format!("swr-wall-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d); fs::create_dir_all(d.join("sub")).unwrap();
        fs::write(d.join("a.png"), b"x").unwrap(); fs::write(d.join("sub/b.JPG"), b"x").unwrap(); fs::write(d.join("t.txt"), b"x").unwrap();
        let conf = d.join("w.conf");
        let st = write(&conf, d.join("a.png").to_str().unwrap(), "fill", true).unwrap();
        assert_eq!(scan(&d).len(), 2);
        assert_eq!(st.current.path.as_deref(), d.join("a.png").to_str());
        assert!(write(&conf, d.join("a.png").to_str().unwrap(), "x", true).is_err());
        let _ = fs::remove_dir_all(&d);
    }
}
