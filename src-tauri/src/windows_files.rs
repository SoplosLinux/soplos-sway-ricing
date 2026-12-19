// The page "Windows" over the file of Sway (`~/.config/sway/config`). Std only, no Tauri.
//
// The rules are the ones of the bar: only the lines of the four settings are touched, the rest of
// the file stays byte for byte; the first time, the original is kept as `config.sway-ricing-bak`;
// a file is written whole or not at all.

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

pub const BORDER: (u32, u32) = (0, 8);
pub const GAPS: (u32, u32) = (0, 40);
const BACKUP: &str = "sway-ricing-bak";

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct WindowSettings {
    pub border: u32,
    pub gaps_inner: u32,
    pub gaps_outer: u32,
    pub focus_follows_mouse: bool,
}

impl Default for WindowSettings {
    /// What Soplos Sway ships.
    fn default() -> Self {
        Self { border: 2, gaps_inner: 4, gaps_outer: 4, focus_follows_mouse: false }
    }
}

#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct WindowState {
    pub settings: WindowSettings,
    pub exists: bool,
    pub can_apply: bool,
    pub error: Option<String>,
}

pub struct Dirs {
    /// `~/.config/sway`
    pub sway: PathBuf,
    /// `/etc/skel/.config/sway`
    pub skel: PathBuf,
}

/// The words of a line that is a setting (comments and empty lines have none).
fn words(line: &str) -> Vec<&str> {
    let t = line.trim();
    if t.starts_with('#') { Vec::new() } else { t.split_whitespace().collect() }
}

/// Which setting a line is, and its value.
enum Key { Border, Floating, Inner, Outer, Focus }

fn key_of(w: &[&str]) -> Option<(Key, String)> {
    match w {
        ["default_border", "pixel", n, ..] => Some((Key::Border, n.to_string())),
        ["default_floating_border", "pixel", n, ..] => Some((Key::Floating, n.to_string())),
        ["gaps", "inner", n, ..] => Some((Key::Inner, n.to_string())),
        ["gaps", "outer", n, ..] => Some((Key::Outer, n.to_string())),
        ["focus_follows_mouse", v, ..] => Some((Key::Focus, v.to_string())),
        _ => None,
    }
}

pub fn parse(text: &str) -> WindowSettings {
    let mut s = WindowSettings::default();
    for line in text.lines() {
        if let Some((key, v)) = key_of(&words(line)) {
            let n = v.parse::<u32>();
            match key {
                Key::Border => if let Ok(n) = n { s.border = n },
                Key::Inner => if let Ok(n) = n { s.gaps_inner = n },
                Key::Outer => if let Ok(n) = n { s.gaps_outer = n },
                Key::Focus => s.focus_follows_mouse = matches!(v.as_str(), "yes" | "always" | "true"),
                Key::Floating => {}
            }
        }
    }
    s
}

pub fn validate(s: &WindowSettings) -> Result<(), String> {
    if s.border < BORDER.0 || s.border > BORDER.1 { return Err(format!("border must be {}..{}", BORDER.0, BORDER.1)); }
    for g in [s.gaps_inner, s.gaps_outer] {
        if g < GAPS.0 || g > GAPS.1 { return Err(format!("gaps must be {}..{}", GAPS.0, GAPS.1)); }
    }
    Ok(())
}

/// The text with the asked settings. A line is rewritten only when its value differs; a setting
/// that is not in the file is added at the end.
pub fn apply(text: &str, s: &WindowSettings) -> String {
    let want = |k: &Key| -> String {
        match k {
            Key::Border | Key::Floating => s.border.to_string(),
            Key::Inner => s.gaps_inner.to_string(),
            Key::Outer => s.gaps_outer.to_string(),
            Key::Focus => (if s.focus_follows_mouse { "yes" } else { "no" }).to_string(),
        }
    };
    let line_for = |k: &Key| -> String {
        let v = want(k);
        match k {
            Key::Border => format!("default_border pixel {v}"),
            Key::Floating => format!("default_floating_border pixel {v}"),
            Key::Inner => format!("gaps inner {v}"),
            Key::Outer => format!("gaps outer {v}"),
            Key::Focus => format!("focus_follows_mouse {v}"),
        }
    };
    let mut seen = [false; 5];
    let idx = |k: &Key| match k { Key::Border => 0, Key::Floating => 1, Key::Inner => 2, Key::Outer => 3, Key::Focus => 4 };
    let mut out: Vec<String> = Vec::new();
    for line in text.lines() {
        match key_of(&words(line)) {
            Some((k, v)) if !seen[idx(&k)] => {
                seen[idx(&k)] = true;
                let same = match k {
                    Key::Focus => matches!(v.as_str(), "yes" | "always" | "true") == s.focus_follows_mouse,
                    _ => v == want(&k),
                };
                if same { out.push(line.to_string()) } else {
                    let indent: String = line.chars().take_while(|c| c.is_whitespace()).collect();
                    out.push(format!("{indent}{}", line_for(&k)));
                }
            }
            _ => out.push(line.to_string()),
        }
    }
    let defaults = WindowSettings::default();
    for (i, k) in [Key::Border, Key::Floating, Key::Inner, Key::Outer, Key::Focus].iter().enumerate() {
        if !seen[i] && want(k) != line_for(k).rsplit(' ').next().map(|_| match k {
            Key::Border | Key::Floating => defaults.border.to_string(),
            Key::Inner => defaults.gaps_inner.to_string(),
            Key::Outer => defaults.gaps_outer.to_string(),
            Key::Focus => "no".to_string(),
        }).unwrap_or_default() {
            out.push(line_for(k));
        }
    }
    let mut r = out.join("\n");
    if text.ends_with('\n') || !r.is_empty() { r.push('\n'); }
    r
}

fn read(path: &Path) -> Option<String> { fs::read_to_string(path).ok() }

fn write_atomic(path: &Path, text: &str) -> Result<(), String> {
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("file");
    let tmp = path.with_file_name(format!(".{name}.tmp"));
    fs::write(&tmp, text).map_err(|e| format!("{}: {e}", tmp.display()))?;
    fs::rename(&tmp, path).map_err(|e| { let _ = fs::remove_file(&tmp); format!("{}: {e}", path.display()) })
}

fn keep_original(path: &Path) -> Result<(), String> {
    let copy = path.with_file_name(format!("config.{BACKUP}"));
    if path.exists() && !copy.exists() {
        fs::copy(path, &copy).map_err(|e| format!("{}: {e}", copy.display()))?;
    }
    Ok(())
}

pub fn read_state(dirs: &Dirs, can_apply: bool) -> WindowState {
    let own = read(&dirs.sway.join("config"));
    let exists = own.is_some();
    match own.or_else(|| read(&dirs.skel.join("config"))) {
        Some(t) => WindowState { settings: parse(&t), exists, can_apply, error: None },
        None => WindowState { settings: WindowSettings::default(), exists, can_apply, error: if exists { Some("cannot read".into()) } else { None } },
    }
}

pub fn write(dirs: &Dirs, s: &WindowSettings, can_apply: bool) -> Result<WindowState, String> {
    validate(s)?;
    if !can_apply { return Err("not a session of Sway".into()); }
    let path = dirs.sway.join("config");
    let base = read(&path).or_else(|| read(&dirs.skel.join("config"))).ok_or_else(|| "no Sway configuration found".to_string())?;
    fs::create_dir_all(&dirs.sway).map_err(|e| e.to_string())?;
    keep_original(&path)?;
    write_atomic(&path, &apply(&base, s))?;
    Ok(read_state(dirs, can_apply))
}

pub fn reset(dirs: &Dirs, can_apply: bool) -> Result<WindowState, String> {
    write(dirs, &WindowSettings::default(), can_apply)
}

#[cfg(test)]
mod tests {
    use super::*;
    const SAMPLE: &str = "# gaps inner 99\nfont pango:Ubuntu 10\ndefault_border pixel 2\ndefault_floating_border pixel 2\ngaps inner 4\ngaps outer 4\nfocus_follows_mouse no\nbindsym a b\n";

    #[test] fn reads_values() {
        let s = parse("default_border pixel 5\ngaps inner 9\nfocus_follows_mouse yes\n");
        assert_eq!((s.border, s.gaps_inner, s.gaps_outer, s.focus_follows_mouse), (5, 9, 4, true));
    }
    #[test] fn comments_do_not_count() { assert_eq!(parse(SAMPLE).gaps_inner, 4); }
    #[test] fn unchanged_is_identical() { assert_eq!(apply(SAMPLE, &parse(SAMPLE)), SAMPLE); }
    #[test] fn changes_only_its_lines() {
        let mut s = parse(SAMPLE); s.gaps_inner = 10; s.border = 0;
        let r = apply(SAMPLE, &s);
        assert!(r.contains("gaps inner 10\n") && r.contains("default_border pixel 0\n") && r.contains("default_floating_border pixel 0\n"));
        assert!(r.contains("# gaps inner 99\n") && r.contains("bindsym a b\n") && r.contains("gaps outer 4\n"));
    }
    #[test] fn adds_missing_when_not_default() {
        let mut s = WindowSettings::default(); s.gaps_outer = 12;
        assert!(apply("font x\n", &s).contains("gaps outer 12\n"));
        assert_eq!(apply("font x\n", &WindowSettings::default()), "font x\n");
    }
    #[test] fn rejects_wild_values() {
        let mut s = WindowSettings::default(); s.border = 99;
        assert!(validate(&s).is_err());
    }
    #[test] fn writes_backup_once() {
        let d = std::env::temp_dir().join(format!("swr-win-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d); fs::create_dir_all(&d).unwrap();
        fs::write(d.join("config"), SAMPLE).unwrap();
        let dirs = Dirs { sway: d.clone(), skel: d.join("none") };
        let mut s = parse(SAMPLE); s.gaps_inner = 7;
        write(&dirs, &s, true).unwrap(); s.gaps_inner = 8; write(&dirs, &s, true).unwrap();
        assert_eq!(fs::read_to_string(d.join(format!("config.{BACKUP}"))).unwrap(), SAMPLE);
        assert_eq!(read_state(&dirs, true).settings.gaps_inner, 8);
        assert!(write(&dirs, &s, false).is_err());
        let _ = fs::remove_dir_all(&d);
    }
}
