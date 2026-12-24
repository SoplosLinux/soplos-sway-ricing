// The page "Appearance": icons, cursor, font and GTK theme. They live in dconf
// (`org.gnome.desktop.interface`, read and written with `gsettings`); the cursor is also a line
// of the file of Sway (`seat * xcursor_theme NAME SIZE`), because Sway draws it itself.

use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Look {
    pub icons: String,
    pub cursor: String,
    pub cursor_size: u32,
    pub gtk: String,
    pub font: String,
    pub font_size: u32,
}

#[derive(Serialize, Debug, Default)]
pub struct Lists {
    pub icons: Vec<String>,
    pub cursors: Vec<String>,
    pub gtk: Vec<String>,
    pub fonts: Vec<String>,
}

#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct AppearanceState {
    pub look: Look,
    pub lists: Lists,
    pub can_apply: bool,
}

/// `'Tela'` → `Tela`; `uint32 24` → `24`.
pub fn unquote(raw: &str) -> String {
    let t = raw.trim();
    let t = t.strip_prefix("uint32 ").unwrap_or(t);
    t.trim_matches('\'').to_string()
}

/// `Ubuntu 11` → (`Ubuntu`, 11). A name without a size gets 11.
pub fn split_font(name: &str) -> (String, u32) {
    let t = name.trim();
    if let Some((family, size)) = t.rsplit_once(' ') {
        if let Ok(n) = size.parse::<f32>() { return (family.trim().to_string(), n.round() as u32); }
    }
    (t.to_string(), 11)
}

pub fn clean_name(name: &str) -> Result<(), String> {
    let ok = !name.is_empty() && name.len() <= 80 && !name.contains(['\'', '"', '\n', '\r', '\\', '`', '$', ';']);
    if ok { Ok(()) } else { Err("not a valid name".into()) }
}

pub fn validate(l: &Look) -> Result<(), String> {
    for n in [&l.icons, &l.cursor, &l.gtk, &l.font] { clean_name(n)?; }
    if !(16..=64).contains(&l.cursor_size) || !(7..=24).contains(&l.font_size) { return Err("a value is out of range".into()); }
    Ok(())
}

fn themes_in(dirs: &[PathBuf], accept: impl Fn(&Path) -> bool) -> Vec<String> {
    let mut set = BTreeSet::new();
    for d in dirs {
        let Ok(rd) = fs::read_dir(d) else { continue };
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() && accept(&p) { if let Some(n) = p.file_name().and_then(|n| n.to_str()) { set.insert(n.to_string()); } }
        }
    }
    set.into_iter().collect()
}

pub fn icon_themes(dirs: &[PathBuf]) -> Vec<String> {
    themes_in(dirs, |p| fs::read_to_string(p.join("index.theme")).map_or(false, |t| t.contains("Directories=") && !t.contains("Hidden=true")))
}
pub fn cursor_themes(dirs: &[PathBuf]) -> Vec<String> {
    themes_in(dirs, |p| p.join("cursors").is_dir())
}
pub fn gtk_themes(dirs: &[PathBuf]) -> Vec<String> {
    themes_in(dirs, |p| p.join("gtk-3.0").is_dir())
}

/// The scheme that goes with a GTK theme, as `gsettings` takes it. Soplos Sway starts with
/// `prefer-dark`, so a light theme has to say it too.
pub fn color_scheme(gtk: &str) -> &'static str {
    if crate::system_theme::name_is_dark(gtk) { "prefer-dark" } else { "prefer-light" }
}

/// The families in the output of `fc-list : family` (one per line, several names separated by commas).
pub fn font_families(fc_list: &str) -> Vec<String> {
    let set: BTreeSet<String> = fc_list.lines().filter_map(|l| l.split(',').next()).map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect();
    set.into_iter().collect()
}

/// The line of the cursor in the file of Sway.
pub fn set_cursor_line(text: &str, theme: &str, size: u32) -> String {
    let line = format!("seat * xcursor_theme {theme} {size}");
    let mut done = false;
    let mut out: Vec<String> = Vec::new();
    for l in text.lines() {
        let w: Vec<&str> = l.split_whitespace().collect();
        if !done && w.len() >= 3 && w[0] == "seat" && w[1] == "*" && w[2] == "xcursor_theme" {
            out.push(line.clone());
            done = true;
        } else { out.push(l.to_string()); }
    }
    if !done { out.push(line); }
    let mut r = out.join("\n");
    r.push('\n');
    r
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn parses_gsettings() {
        assert_eq!(unquote("'Tela-soplos-dark'\n"), "Tela-soplos-dark");
        assert_eq!(unquote("uint32 24"), "24");
        assert_eq!(split_font("Ubuntu 11"), ("Ubuntu".into(), 11));
        assert_eq!(split_font("Noto Sans Bold 10"), ("Noto Sans Bold".into(), 10));
        assert_eq!(split_font("Mono"), ("Mono".into(), 11));
    }
    #[test] fn names_and_ranges() {
        let l = Look { icons: "a".into(), cursor: "b".into(), cursor_size: 24, gtk: "c".into(), font: "Ubuntu".into(), font_size: 11 };
        assert!(validate(&l).is_ok());
        assert!(validate(&Look { icons: "a'; rm".into(), ..l.clone() }).is_err());
        assert!(validate(&Look { cursor_size: 200, ..l }).is_err());
    }
    #[test] fn cursor_line() {
        let r = set_cursor_line("a\nseat * xcursor_theme Old 24\nb\n", "New", 32);
        assert_eq!(r, "a\nseat * xcursor_theme New 32\nb\n");
        assert!(set_cursor_line("a\n", "N", 24).ends_with("seat * xcursor_theme N 24\n"));
    }
    #[test] fn families() {
        assert_eq!(font_families("Ubuntu,Ubuntu Regular\nAbc\nUbuntu\n"), vec!["Abc", "Ubuntu"]);
    }
    #[test] fn lists_themes() {
        let d = std::env::temp_dir().join(format!("swr-app-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(d.join("I/cursors")).unwrap(); fs::create_dir_all(d.join("T")).unwrap();
        fs::write(d.join("T/index.theme"), "Directories=a/b\n").unwrap();
        fs::create_dir_all(d.join("G/gtk-3.0")).unwrap();
        assert_eq!(icon_themes(&[d.clone()]), vec!["T"]);
        assert_eq!(cursor_themes(&[d.clone()]), vec!["I"]);
        assert_eq!(gtk_themes(&[d.clone()]), vec!["G"]);
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn the_scheme_follows_the_name_of_the_theme() {
        for dark in ["Soplos-Dark", "Orchis-Orange-Dark-Compact", "Adwaita-dark"] { assert_eq!(color_scheme(dark), "prefer-dark", "{dark}"); }
        for light in ["Soplos-Light", "Orchis-Orange-Light-Compact", "Adwaita"] { assert_eq!(color_scheme(light), "prefer-light", "{light}"); }
    }
}
