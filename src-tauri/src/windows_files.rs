// The page "Windows" over the file of Sway (`~/.config/sway/config`). Std only, no Tauri.
//
// The rules are the ones of the bar: only the lines of the four settings are touched, the rest of
// the file stays byte for byte; the first time, the original is kept as `config.sway-ricing-bak`;
// a file is written whole or not at all.
//
// Sway adds the inner gap to the outer one at the edges of the screen. What the page shows and asks
// is the space that is seen at the edge (`gaps_edge`), so the file gets `outer = edge - inner`,
// which can be negative. Sway never lets the outer gap go below `-inner`, with the inner gap it
// knows at that line: `gaps inner` has to come before `gaps outer`.

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

pub const BORDER: (u32, u32) = (0, 8);
pub const GAPS: (u32, u32) = (0, 40);
/// The old limits, 40 and 40, were seen as 80 at the edge.
pub const EDGE: (u32, u32) = (0, 80);
const BACKUP: &str = "sway-ricing-bak";

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct WindowSettings {
    pub border: u32,
    pub gaps_inner: u32,
    /// Pixels seen between the windows and the edges of the screen.
    pub gaps_edge: u32,
    pub focus_follows_mouse: bool,
}

impl Default for WindowSettings {
    /// What Soplos Sway ships.
    fn default() -> Self {
        Self { border: 2, gaps_inner: 4, gaps_edge: 8, focus_follows_mouse: false }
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

/// The gaps as Sway reads them: 0 without a line, the last line wins, `outer` never below `-inner`.
fn gaps_of(text: &str) -> (i32, i32) {
    let (mut inner, mut outer) = (0i32, 0i32);
    for line in text.lines() {
        let Some((key, v)) = key_of(&words(line)) else { continue };
        let Ok(n) = v.trim_end_matches("px").parse::<i32>() else { continue };
        match key {
            Key::Inner => inner = n.max(0),
            Key::Outer => outer = n,
            _ => continue,
        }
        outer = outer.max(-inner);
    }
    (inner, outer)
}

/// The value of `gaps outer` that is seen as `gaps_edge`.
fn outer_of(s: &WindowSettings) -> i32 { s.gaps_edge as i32 - s.gaps_inner as i32 }

/// The order for the workspaces that are already open: Sway only uses the file for the new ones.
pub fn gaps_order(s: &WindowSettings) -> String {
    format!("gaps inner all set {}; gaps outer all set {}", s.gaps_inner, outer_of(s))
}

pub fn parse(text: &str) -> WindowSettings {
    let (inner, outer) = gaps_of(text);
    let mut s = WindowSettings { gaps_inner: inner as u32, gaps_edge: (inner + outer) as u32, ..WindowSettings::default() };
    for line in text.lines() {
        if let Some((key, v)) = key_of(&words(line)) {
            let n = v.parse::<u32>();
            match key {
                Key::Border => if let Ok(n) = n { s.border = n },
                Key::Focus => s.focus_follows_mouse = matches!(v.as_str(), "yes" | "always" | "true"),
                Key::Floating | Key::Inner | Key::Outer => {}
            }
        }
    }
    s
}

pub fn validate(s: &WindowSettings) -> Result<(), String> {
    if s.border < BORDER.0 || s.border > BORDER.1 { return Err(format!("border must be {}..{}", BORDER.0, BORDER.1)); }
    if s.gaps_inner > GAPS.1 { return Err(format!("the space between windows must be {}..{}", GAPS.0, GAPS.1)); }
    if s.gaps_edge > EDGE.1 { return Err(format!("the space to the edge must be {}..{}", EDGE.0, EDGE.1)); }
    Ok(())
}

/// The text with the asked gaps. Nothing is touched when Sway already reads them so; if not, the two
/// lines go together, `inner` first, where the last one was, and the repeated ones go away.
fn apply_gaps(text: &str, s: &WindowSettings) -> Vec<String> {
    let lines: Vec<String> = text.lines().map(str::to_string).collect();
    if gaps_of(text) == (s.gaps_inner as i32, outer_of(s)) { return lines; }
    let is_gap = |l: &str| matches!(key_of(&words(l)), Some((Key::Inner | Key::Outer, _)));
    let last = lines.iter().rposition(|l| is_gap(l));
    let pair = |indent: &str| [format!("{indent}gaps inner {}", s.gaps_inner), format!("{indent}gaps outer {}", outer_of(s))];
    let mut out = Vec::new();
    for (i, line) in lines.into_iter().enumerate() {
        if Some(i) == last {
            let indent: String = line.chars().take_while(|c| c.is_whitespace()).collect();
            out.extend(pair(&indent));
        } else if !is_gap(&line) {
            out.push(line);
        }
    }
    if last.is_none() { out.extend(pair("")); }
    out
}

/// The text with the asked settings. A line is rewritten only when its value differs; a setting
/// that is not in the file is added at the end.
pub fn apply(text: &str, s: &WindowSettings) -> String {
    let want = |k: &Key| -> String {
        match k {
            Key::Focus => (if s.focus_follows_mouse { "yes" } else { "no" }).to_string(),
            _ => s.border.to_string(),
        }
    };
    let line_for = |k: &Key| -> String {
        let v = want(k);
        match k {
            Key::Border => format!("default_border pixel {v}"),
            Key::Floating => format!("default_floating_border pixel {v}"),
            _ => format!("focus_follows_mouse {v}"),
        }
    };
    let mut seen = [false; 3];
    let idx = |k: &Key| match k { Key::Border => 0, Key::Floating => 1, _ => 2 };
    let mut out: Vec<String> = Vec::new();
    for line in apply_gaps(text, s) {
        match key_of(&words(&line)) {
            Some((k @ (Key::Border | Key::Floating | Key::Focus), v)) if !seen[idx(&k)] => {
                seen[idx(&k)] = true;
                let same = match k {
                    Key::Focus => matches!(v.as_str(), "yes" | "always" | "true") == s.focus_follows_mouse,
                    _ => v == want(&k),
                };
                if same { out.push(line) } else {
                    let indent: String = line.chars().take_while(|c| c.is_whitespace()).collect();
                    out.push(format!("{indent}{}", line_for(&k)));
                }
            }
            _ => out.push(line),
        }
    }
    let defaults = WindowSettings::default();
    for (i, k) in [Key::Border, Key::Floating, Key::Focus].iter().enumerate() {
        let default = match k { Key::Focus => "no".to_string(), _ => defaults.border.to_string() };
        if !seen[i] && want(k) != default { out.push(line_for(k)); }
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
        assert_eq!((s.border, s.gaps_inner, s.gaps_edge, s.focus_follows_mouse), (5, 9, 9, true));
    }
    #[test] fn comments_do_not_count() { assert_eq!(parse(SAMPLE).gaps_inner, 4); }
    #[test] fn unchanged_is_identical() { assert_eq!(apply(SAMPLE, &parse(SAMPLE)), SAMPLE); }
    #[test] fn changes_only_its_lines() {
        let mut s = parse(SAMPLE); s.gaps_inner = 10; s.border = 0;
        let r = apply(SAMPLE, &s);
        assert!(r.contains("gaps inner 10\n") && r.contains("default_border pixel 0\n") && r.contains("default_floating_border pixel 0\n"));
        assert!(r.contains("# gaps inner 99\n") && r.contains("bindsym a b\n") && r.contains("gaps outer -2\n"));
    }
    #[test] fn adds_missing_when_not_default() {
        let mut s = WindowSettings::default(); s.gaps_edge = 12;
        assert_eq!(apply("font x\n", &s), "font x\ngaps inner 4\ngaps outer 8\n");
        // Without lines Sway leaves no gaps, so the ones of Soplos have to be written.
        assert_eq!(apply("font x\n", &WindowSettings::default()), "font x\ngaps inner 4\ngaps outer 4\n");
        assert_eq!(apply("font x\n", &parse("font x\n")), "font x\n");
    }
    #[test] fn edge_is_what_is_seen() {
        let s = parse(SAMPLE);
        assert_eq!((s.gaps_inner, s.gaps_edge), (4, 8));
        assert_eq!(s, WindowSettings::default());
        assert_eq!(parse("gaps inner 40\ngaps outer 40\n").gaps_edge, 80);
        assert_eq!(parse("font x\n").gaps_edge, 0);
    }
    #[test] fn one_gap_does_not_move_the_other() {
        for (inner, edge) in [(20, 8), (20, 0), (0, 20), (10, 10), (40, 0), (0, 80), (0, 0)] {
            let mut s = parse(SAMPLE); s.gaps_inner = inner; s.gaps_edge = edge;
            assert_eq!(parse(&apply(SAMPLE, &s)), s);
        }
        let mut s = parse(SAMPLE); s.gaps_inner = 20; s.gaps_edge = 8;
        assert_eq!(gaps_order(&s), "gaps inner all set 20; gaps outer all set -12");
    }
    #[test] fn inner_goes_first_and_repeated_lines_go() {
        // Read in this order, Sway would cut the -12 to 0.
        assert_eq!(parse("gaps outer -12\ngaps inner 20\n").gaps_edge, 20);
        let mut s = WindowSettings::default(); s.gaps_inner = 20; s.gaps_edge = 8;
        assert_eq!(apply("gaps outer 4\nfont x\ngaps inner 4\nend\n", &s), "font x\ngaps inner 20\ngaps outer -12\nend\n");
        assert_eq!(apply("gaps inner 4\ngaps outer 4\ngaps inner 9\n", &s), "gaps inner 20\ngaps outer -12\n");
        let side = "gaps inner 4\ngaps outer 4\ngaps top 3\nworkspace 1 gaps inner 0\n";
        assert!(apply(side, &s).ends_with("gaps top 3\nworkspace 1 gaps inner 0\n"));
    }
    #[test] fn rejects_wild_values() {
        let mut s = WindowSettings::default(); s.border = 99;
        assert!(validate(&s).is_err());
        s.border = 2; s.gaps_edge = 80; assert!(validate(&s).is_ok());
        s.gaps_edge = 81; assert!(validate(&s).is_err());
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
