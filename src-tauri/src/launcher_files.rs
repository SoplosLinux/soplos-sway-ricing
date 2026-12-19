// The page "Launcher and notices": Fuzzel (`~/.config/fuzzel/fuzzel.ini`) and Mako
// (`~/.config/mako/config`). Only the keys of the page are written; the rest stays as it is.

use crate::{ini, textfile};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

pub const DEFAULT_FUZZEL: &str = include_str!("../resources/soplos/fuzzel/fuzzel.ini");
pub const DEFAULT_MAKO: &str = include_str!("../resources/soplos/mako/config");
pub const ANCHORS_FUZZEL: [&str; 2] = ["center", "top"];
pub const ANCHORS_MAKO: [&str; 4] = ["top-right", "top-left", "bottom-right", "bottom-left"];

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LauncherSettings {
    pub launcher_anchor: String,
    pub launcher_width: u32,
    pub launcher_lines: u32,
    pub launcher_radius: u32,
    pub notice_anchor: String,
    pub notice_width: u32,
    /// Seconds a notice stays; 0 = until it is closed.
    pub notice_seconds: u32,
    pub notice_radius: u32,
}

#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct LauncherState {
    pub settings: LauncherSettings,
    pub can_apply: bool,
}

pub struct Dirs {
    pub fuzzel: PathBuf,
    pub mako: PathBuf,
    pub skel_fuzzel: PathBuf,
    pub skel_mako: PathBuf,
}

fn num(text: &str, section: &str, key: &str, default: u32) -> u32 {
    ini::get(text, section, key).and_then(|v| v.parse().ok()).unwrap_or(default)
}

pub fn parse(fuzzel: &str, mako: &str) -> LauncherSettings {
    LauncherSettings {
        launcher_anchor: ini::get(fuzzel, "main", "anchor").filter(|a| ANCHORS_FUZZEL.contains(&a.as_str())).unwrap_or_else(|| "center".into()),
        launcher_width: num(fuzzel, "main", "width", 40),
        launcher_lines: num(fuzzel, "main", "lines", 10),
        launcher_radius: num(fuzzel, "border", "radius", 50),
        notice_anchor: ini::get(mako, "", "anchor").filter(|a| ANCHORS_MAKO.contains(&a.as_str())).unwrap_or_else(|| "top-right".into()),
        notice_width: num(mako, "", "width", 360),
        notice_seconds: num(mako, "", "default-timeout", 6000) / 1000,
        notice_radius: num(mako, "", "border-radius", 12),
    }
}

pub fn validate(s: &LauncherSettings) -> Result<(), String> {
    if !ANCHORS_FUZZEL.contains(&s.launcher_anchor.as_str()) || !ANCHORS_MAKO.contains(&s.notice_anchor.as_str()) { return Err("unknown position".into()); }
    let ok = (20..=80).contains(&s.launcher_width) && (4..=20).contains(&s.launcher_lines) && s.launcher_radius <= 50
        && (240..=640).contains(&s.notice_width) && s.notice_seconds <= 60 && s.notice_radius <= 30;
    if ok { Ok(()) } else { Err("a value is out of range".into()) }
}

pub fn apply(fuzzel: &str, mako: &str, s: &LauncherSettings) -> (String, String) {
    let f = ini::set(fuzzel, "main", "anchor", &s.launcher_anchor);
    let f = ini::set(&f, "main", "width", &s.launcher_width.to_string());
    let f = ini::set(&f, "main", "lines", &s.launcher_lines.to_string());
    let f = ini::set(&f, "border", "radius", &s.launcher_radius.to_string());
    let m = ini::set(mako, "", "anchor", &s.notice_anchor);
    let m = ini::set(&m, "", "width", &s.notice_width.to_string());
    let old = num(mako, "", "default-timeout", 6000);
    // Not rewritten when the seconds are the same: a timeout of 6500 ms stays 6500.
    let m = if old / 1000 == s.notice_seconds { m } else { ini::set(&m, "", "default-timeout", &(s.notice_seconds * 1000).to_string()) };
    let m = ini::set(&m, "", "border-radius", &s.notice_radius.to_string());
    (f, m)
}

fn bases(dirs: &Dirs) -> (String, String) {
    let f = textfile::read(&dirs.fuzzel).or_else(|| textfile::read(&dirs.skel_fuzzel)).unwrap_or_else(|| DEFAULT_FUZZEL.to_string());
    let m = textfile::read(&dirs.mako).or_else(|| textfile::read(&dirs.skel_mako)).unwrap_or_else(|| DEFAULT_MAKO.to_string());
    (f, m)
}

pub fn read_state(dirs: &Dirs, can_apply: bool) -> LauncherState {
    let (f, m) = bases(dirs);
    LauncherState { settings: parse(&f, &m), can_apply }
}

pub fn write(dirs: &Dirs, s: &LauncherSettings, can_apply: bool) -> Result<LauncherState, String> {
    validate(s)?;
    if !can_apply { return Err("not a session of Sway".into()); }
    let (f, m) = bases(dirs);
    let (nf, nm) = apply(&f, &m, s);
    if nf != f || textfile::read(&dirs.fuzzel).is_none() { textfile::save(&dirs.fuzzel, &nf)?; }
    if nm != m || textfile::read(&dirs.mako).is_none() { textfile::save(&dirs.mako, &nm)?; }
    Ok(read_state(dirs, can_apply))
}

pub fn reset(dirs: &Dirs, can_apply: bool) -> Result<LauncherState, String> {
    let s = parse(DEFAULT_FUZZEL, DEFAULT_MAKO);
    write(dirs, &s, can_apply)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn defaults_are_the_ones_of_soplos() {
        let s = parse(DEFAULT_FUZZEL, DEFAULT_MAKO);
        assert_eq!((s.launcher_anchor.as_str(), s.launcher_width, s.notice_anchor.as_str(), s.notice_seconds), ("center", 40, "top-right", 6));
        assert!(validate(&s).is_ok());
    }
    #[test] fn unchanged_is_identical() {
        let s = parse(DEFAULT_FUZZEL, DEFAULT_MAKO);
        assert_eq!(apply(DEFAULT_FUZZEL, DEFAULT_MAKO, &s), (DEFAULT_FUZZEL.to_string(), DEFAULT_MAKO.to_string()));
    }
    #[test] fn changes_keys_only() {
        let mut s = parse(DEFAULT_FUZZEL, DEFAULT_MAKO);
        s.launcher_anchor = "top".into(); s.notice_seconds = 0; s.notice_anchor = "bottom-left".into();
        let (f, m) = apply(DEFAULT_FUZZEL, DEFAULT_MAKO, &s);
        assert_eq!(ini::get(&f, "main", "anchor").as_deref(), Some("top"));
        assert_eq!(ini::get(&f, "colors", "match").as_deref(), Some("ff7d2eff"));
        assert_eq!(ini::get(&m, "", "default-timeout").as_deref(), Some("0"));
        assert_eq!(ini::get(&m, "urgency=high", "border-color").as_deref(), Some("#ef5a33"));
        assert_eq!(ini::get(&m, "", "anchor").as_deref(), Some("bottom-left"));
    }
    #[test] fn rejects_wild_values() {
        let mut s = parse(DEFAULT_FUZZEL, DEFAULT_MAKO); s.launcher_width = 500;
        assert!(validate(&s).is_err());
        s.launcher_width = 40; s.notice_anchor = "x".into();
        assert!(validate(&s).is_err());
    }
    #[test] fn writes_both_files_with_backup() {
        let d = std::env::temp_dir().join(format!("swr-launch-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d); std::fs::create_dir_all(&d).unwrap();
        let dirs = Dirs { fuzzel: d.join("f/fuzzel.ini"), mako: d.join("m/config"), skel_fuzzel: d.join("x"), skel_mako: d.join("y") };
        let mut s = read_state(&dirs, true).settings; s.launcher_lines = 7;
        write(&dirs, &s, true).unwrap();
        assert_eq!(read_state(&dirs, true).settings.launcher_lines, 7);
        assert!(write(&dirs, &s, false).is_err());
        let _ = std::fs::remove_dir_all(&d);
    }
}
