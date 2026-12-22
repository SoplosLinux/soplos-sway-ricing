// The page "Colors": one accent color for the whole desktop of Soplos Sway. The orange of Soplos
// is written by hand in several files; this page changes the lines that hold it and nothing else.
//
//   ~/.config/sway/config            client.focused: the border of the window with the focus
//   ~/.config/fuzzel/fuzzel.ini      [colors] match, selection and border
//   ~/.config/mako/config            border-color
//   ~/.config/waybar/accent.css      `@define-color orange`, which style.css and the pieces use;
//                                    style.css imports it
//   ~/.config/soplos-sway/lock.css   a block of rules for the lock screen, beside the picture that
//                                    the page "Login and lock" writes (each page keeps the other's)
//
// What is not about the accent stays as the user has it, and the first time a file is changed the
// one that was there is kept as `<name>.sway-ricing-bak`. Std only, no Tauri.

use crate::{ini, textfile};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

/// The orange of Soplos.
pub const SOPLOS: &str = "#ff7d2e";
pub const ACCENT_FILE: &str = "accent.css";
const DEFAULT_FUZZEL: &str = include_str!("../resources/soplos/fuzzel/fuzzel.ini");
const DEFAULT_MAKO: &str = include_str!("../resources/soplos/mako/config");
const DEFAULT_STYLE: &str = include_str!("../resources/soplos/waybar/style.css");
const LOCK_BEGIN: &str = "/* accent: begin */";
const LOCK_END: &str = "/* accent: end */";

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ColorSettings {
    /// `#rrggbb`, in lower case.
    pub accent: String,
}

impl Default for ColorSettings {
    fn default() -> Self {
        Self { accent: SOPLOS.into() }
    }
}

#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ColorState {
    pub settings: ColorSettings,
    pub can_apply: bool,
}

pub struct Dirs {
    pub sway: PathBuf,
    pub skel_sway: PathBuf,
    pub fuzzel: PathBuf,
    pub skel_fuzzel: PathBuf,
    pub mako: PathBuf,
    pub skel_mako: PathBuf,
    pub waybar: PathBuf,
    pub skel_waybar: PathBuf,
    /// `~/.config/soplos-sway/lock.css`
    pub lock: PathBuf,
}

/// `#rrggbb` from what the page sends (`#RRGGBB`, with or without the `#`), or why it is not one.
pub fn normalize(text: &str) -> Result<String, String> {
    let t = text.trim().trim_start_matches('#').to_ascii_lowercase();
    if t.len() == 6 && t.chars().all(|c| c.is_ascii_hexdigit()) {
        Ok(format!("#{t}"))
    } else {
        Err("the color is six hexadecimal digits, like ff7d2e".into())
    }
}

pub fn validate(s: &ColorSettings) -> Result<(), String> {
    if normalize(&s.accent)? == s.accent { Ok(()) } else { Err("the color is written #rrggbb, in lower case".into()) }
}

// ------------------------------------------------------------------------- Sway

fn is_focused(line: &str) -> bool {
    let w: Vec<&str> = line.split_whitespace().collect();
    w.first() == Some(&"client.focused") && w.len() >= 6
}

/// The accent of the file of Sway: the border color of `client.focused`.
pub fn accent_of_sway(text: &str) -> Option<String> {
    let line = text.lines().find(|l| is_focused(l))?;
    normalize(line.split_whitespace().nth(1)?).ok()
}

/// The border, the indicator and the border of the child of `client.focused` take the accent; the
/// background and the text of the title stay as they are. Added when the file has no such line.
pub fn apply_sway(text: &str, accent: &str) -> String {
    let mut done = false;
    let mut out: Vec<String> = Vec::new();
    for line in text.lines() {
        if !done && is_focused(line) {
            done = true;
            let w: Vec<&str> = line.split_whitespace().collect();
            if w[1] == accent && w[4] == accent && w[5] == accent {
                out.push(line.to_string());
            } else {
                let indent: String = line.chars().take_while(|c| c.is_whitespace()).collect();
                let rest = w[6..].join(" ");
                let tail = if rest.is_empty() { String::new() } else { format!(" {rest}") };
                out.push(format!("{indent}client.focused          {accent} {} {} {accent} {accent}{tail}", w[2], w[3]));
            }
        } else {
            out.push(line.to_string());
        }
    }
    if !done {
        out.push(format!("client.focused          {accent} #1a1a1a #ffffff {accent} {accent}"));
    }
    let mut r = out.join("\n");
    r.push('\n');
    r
}

// ----------------------------------------------------------------- Fuzzel, Mako

pub fn apply_fuzzel(text: &str, accent: &str) -> String {
    let rgba = format!("{}ff", accent.trim_start_matches('#'));
    let t = ini::set(text, "colors", "match", &rgba);
    let t = ini::set(&t, "colors", "selection", &rgba);
    ini::set(&t, "colors", "border", &rgba)
}

pub fn apply_mako(text: &str, accent: &str) -> String {
    ini::set(text, "", "border-color", accent)
}

// ----------------------------------------------------------------------- Waybar

pub fn accent_css(accent: &str) -> String {
    format!("/* Written by Soplos Sway Ricing. The accent color of the panel. */\n@define-color orange {accent};\n")
}

#[cfg(test)]
fn accent_of_css(css: &str) -> Option<String> {
    let line = css.lines().find(|l| l.trim_start().starts_with("@define-color orange"))?;
    normalize(line.trim_end().trim_end_matches(';').split_whitespace().last()?).ok()
}

/// `style.css` with the line that imports the file of the accent, or None when it has it already.
pub fn with_import(style: &str) -> Option<String> {
    if style.contains(ACCENT_FILE) {
        return None;
    }
    let mut text = style.to_string();
    if !text.is_empty() && !text.ends_with('\n') {
        text.push('\n');
    }
    text.push_str(&format!("\n/* Soplos Sway Ricing: the accent color. */\n@import \"{ACCENT_FILE}\";\n"));
    Some(text)
}

// -------------------------------------------------------------------- Lock screen

/// The rules of the lock screen that use the accent: the same places the style of Soplos paints
/// orange (the card, the field, the selection and the buttons).
pub fn lock_block(accent: &str) -> String {
    format!(
        "{LOCK_BEGIN}\n#window-box {{ border-color: {accent}; }}\n#input-field {{ caret-color: {accent}; }}\n#input-field:focus {{ border-color: {accent}; }}\nselection {{ background-color: {accent}; }}\nbutton:hover {{ background-color: {accent}; border-color: {accent}; }}\n{LOCK_END}\n"
    )
}

#[cfg(test)]
fn accent_of_lock(css: &str) -> Option<String> {
    let start = css.find(LOCK_BEGIN)?;
    let rule = css[start..].lines().find(|l| l.starts_with("#window-box"))?;
    normalize(rule.split("border-color:").nth(1)?.trim().trim_end_matches(['}', ';', ' ']).trim()).ok()
}

/// The block of the accent of `lock.css`, as it is written, if there is one.
pub fn block_of(css: &str) -> Option<String> {
    let (a, b) = (css.find(LOCK_BEGIN)?, css.find(LOCK_END)?);
    (b > a).then(|| format!("{}\n", &css[a..b + LOCK_END.len()]))
}

/// The text of `lock.css` without the block of the accent.
pub fn without_block(css: &str) -> String {
    match (css.find(LOCK_BEGIN), css.find(LOCK_END)) {
        (Some(a), Some(b)) if b > a => format!("{}{}", &css[..a], css[b + LOCK_END.len()..].trim_start_matches('\n')),
        _ => css.to_string(),
    }
}

/// `lock.css` with the block of the accent (the picture, if there is one, stays).
pub fn with_block(css: &str, accent: &str) -> String {
    let mut text = without_block(css);
    if !text.is_empty() && !text.ends_with('\n') {
        text.push('\n');
    }
    text.push_str(&lock_block(accent));
    text
}

// --------------------------------------------------------------------- the files

/// Writes a file, keeping the one that was there the first time, unless it already says this.
fn put(path: &PathBuf, text: &str) -> Result<(), String> {
    if textfile::read(path).as_deref() == Some(text) {
        return Ok(());
    }
    textfile::save(path, text)
}

fn base(own: &PathBuf, skel: &PathBuf, default: &str) -> String {
    textfile::read(own).or_else(|| textfile::read(skel)).unwrap_or_else(|| default.to_string())
}

pub fn read_state(dirs: &Dirs, can_apply: bool) -> ColorState {
    let accent = accent_of_sway(&base(&dirs.sway.join("config"), &dirs.skel_sway.join("config"), ""))
        .unwrap_or_else(|| SOPLOS.to_string());
    ColorState { settings: ColorSettings { accent }, can_apply }
}

pub fn write(dirs: &Dirs, s: &ColorSettings, can_apply: bool) -> Result<ColorState, String> {
    validate(s)?;
    if !can_apply {
        return Err("not a session of Sway".into());
    }
    let a = s.accent.as_str();
    let (sway_path, fuzzel_path, mako_path) = (dirs.sway.join("config"), dirs.fuzzel.clone(), dirs.mako.clone());

    let sway = base(&sway_path, &dirs.skel_sway.join("config"), "");
    if sway.is_empty() {
        return Err("no Sway configuration found".into());
    }
    let (new_sway, new_fuzzel, new_mako) = (
        apply_sway(&sway, a),
        apply_fuzzel(&base(&fuzzel_path, &dirs.skel_fuzzel, DEFAULT_FUZZEL), a),
        apply_mako(&base(&mako_path, &dirs.skel_mako, DEFAULT_MAKO), a),
    );
    put(&sway_path, &new_sway)?;
    put(&fuzzel_path, &new_fuzzel)?;
    put(&mako_path, &new_mako)?;

    // The panel: the file of the accent, and the line in style.css that imports it.
    let style_path = dirs.waybar.join("style.css");
    let style = base(&style_path, &dirs.skel_waybar.join("style.css"), DEFAULT_STYLE);
    put(&dirs.waybar.join(ACCENT_FILE), &accent_css(a))?;
    if let Some(with) = with_import(&style) {
        put(&style_path, &with)?;
    }

    // The lock screen: only the block of the accent of lock.css.
    let lock = textfile::read(&dirs.lock).unwrap_or_default();
    let new_lock = if a == SOPLOS { without_block(&lock) } else { with_block(&lock, a) };
    if new_lock.trim().is_empty() {
        if dirs.lock.exists() {
            fs::remove_file(&dirs.lock).map_err(|e| format!("{}: {e}", dirs.lock.display()))?;
        }
    } else {
        put(&dirs.lock, &new_lock)?;
    }
    Ok(read_state(dirs, can_apply))
}

pub fn reset(dirs: &Dirs, can_apply: bool) -> Result<ColorState, String> {
    write(dirs, &ColorSettings::default(), can_apply)
}

/// What each file says now, to see that they agree (only the tests use it).
#[cfg(test)]
pub fn accents(dirs: &Dirs) -> [Option<String>; 5] {
    let t = |p: &PathBuf| textfile::read(p);
    [
        t(&dirs.sway.join("config")).and_then(|x| accent_of_sway(&x)),
        t(&dirs.fuzzel).and_then(|x| ini::get(&x, "colors", "border")).and_then(|v| normalize(&v[..v.len().min(6)]).ok()),
        t(&dirs.mako).and_then(|x| ini::get(&x, "", "border-color")).and_then(|v| normalize(&v).ok()),
        t(&dirs.waybar.join(ACCENT_FILE)).and_then(|x| accent_of_css(&x)),
        t(&dirs.lock).and_then(|x| accent_of_lock(&x)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    const SWAY: &str = "set $mod Mod4\nclient.focused          #ff7d2e #1a1a1a #ffffff #ff7d2e #ff7d2e\nclient.unfocused        #1a1a1a #1a1a1a #888888 #1a1a1a #1a1a1a\nbindsym a b\n";

    #[test]
    fn colors_are_normalized_and_the_wild_refused() {
        assert_eq!(normalize("FF7D2E").unwrap(), "#ff7d2e");
        assert_eq!(normalize(" #3A86FF ").unwrap(), "#3a86ff");
        for bad in ["", "red", "#12345", "#1234567", "#gggggg", "ff7d2e;"] {
            assert!(normalize(bad).is_err(), "{bad}");
        }
        assert!(validate(&ColorSettings { accent: "#FF7D2E".into() }).is_err());
        assert!(validate(&ColorSettings::default()).is_ok());
    }

    #[test]
    fn the_accent_of_sway_is_read_and_changed_in_its_line_only() {
        assert_eq!(accent_of_sway(SWAY).as_deref(), Some("#ff7d2e"));
        let r = apply_sway(SWAY, "#3a86ff");
        assert_eq!(accent_of_sway(&r).as_deref(), Some("#3a86ff"));
        assert!(r.contains("client.focused          #3a86ff #1a1a1a #ffffff #3a86ff #3a86ff\n"));
        assert!(r.contains("client.unfocused        #1a1a1a") && r.contains("set $mod Mod4\n") && r.contains("bindsym a b\n"));
        assert_eq!(apply_sway(SWAY, "#ff7d2e"), SWAY, "nothing changes when nothing is asked");
        assert_eq!(apply_sway(&r, "#ff7d2e"), SWAY, "and it goes back to the orange of Soplos");
    }

    #[test]
    fn a_file_without_the_line_gets_it() {
        let r = apply_sway("set $mod Mod4\n", "#3a86ff");
        assert_eq!(accent_of_sway(&r).as_deref(), Some("#3a86ff"));
        assert!(r.starts_with("set $mod Mod4\n"));
        // A comment is not the line.
        assert_eq!(accent_of_sway("# client.focused #ff0000 #1 #2 #3 #4\n"), None);
    }

    #[test]
    fn fuzzel_and_mako_change_their_keys_and_keep_the_rest() {
        let f = apply_fuzzel(DEFAULT_FUZZEL, "#3a86ff");
        for key in ["match", "selection", "border"] {
            assert_eq!(ini::get(&f, "colors", key).as_deref(), Some("3a86ffff"), "{key}");
        }
        assert_eq!(ini::get(&f, "colors", "background").as_deref(), Some("1a1a1af2"));
        assert_eq!(ini::get(&f, "colors", "selection-text").as_deref(), Some("1a1a1aff"));
        assert_eq!(apply_fuzzel(&f, "#ff7d2e"), DEFAULT_FUZZEL);
        let m = apply_mako(DEFAULT_MAKO, "#3a86ff");
        assert_eq!(ini::get(&m, "", "border-color").as_deref(), Some("#3a86ff"));
        assert_eq!(ini::get(&m, "urgency=high", "border-color").as_deref(), Some("#ef5a33"), "an urgent notice keeps its red");
        assert_eq!(apply_mako(&m, "#ff7d2e"), DEFAULT_MAKO);
    }

    #[test]
    fn the_panel_gets_a_file_and_one_import() {
        let css = accent_css("#3a86ff");
        assert_eq!(accent_of_css(&css).as_deref(), Some("#3a86ff"));
        let with = with_import(DEFAULT_STYLE).unwrap();
        assert!(with.starts_with(DEFAULT_STYLE) && with.trim_end().ends_with("@import \"accent.css\";"));
        assert!(with_import(&with).is_none());
        // The panel of Soplos paints its orange through @orange, so redefining it is enough.
        assert!(DEFAULT_STYLE.contains("@define-color orange") && DEFAULT_STYLE.matches("@orange").count() >= 5);
    }

    #[test]
    fn the_lock_block_lives_beside_the_picture() {
        let picture = "window { background-image: url(\"file:///a.png\"); }\n";
        let both = with_block(picture, "#3a86ff");
        assert!(both.starts_with(picture) && both.contains("#window-box { border-color: #3a86ff; }"));
        assert_eq!(accent_of_lock(&both).as_deref(), Some("#3a86ff"));
        // Changed again: one block, and the picture still there.
        let again = with_block(&both, "#22cc88");
        assert_eq!(again.matches(LOCK_BEGIN).count(), 1);
        assert!(again.contains(picture) && accent_of_lock(&again).as_deref() == Some("#22cc88"));
        // Taken away: only the picture is left; with no picture, nothing.
        assert_eq!(without_block(&again), picture);
        assert_eq!(without_block(&with_block("", "#3a86ff")).trim(), "");
    }

    struct Scratch(PathBuf);
    impl Scratch {
        fn new(name: &str) -> Scratch {
            let d = std::env::temp_dir().join(format!("swr-colors-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&d);
            fs::create_dir_all(&d).unwrap();
            Scratch(d)
        }
        fn dirs(&self) -> Dirs {
            let h = self.0.join("home");
            let s = self.0.join("skel");
            Dirs {
                sway: h.join("sway"), skel_sway: s.join("sway"),
                fuzzel: h.join("fuzzel/fuzzel.ini"), skel_fuzzel: s.join("fuzzel/fuzzel.ini"),
                mako: h.join("mako/config"), skel_mako: s.join("mako/config"),
                waybar: h.join("waybar"), skel_waybar: s.join("waybar"),
                lock: h.join("soplos-sway/lock.css"),
            }
        }
    }
    impl Drop for Scratch {
        fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
    }

    #[test]
    fn writing_the_accent_changes_every_file_and_going_back_restores_the_orange() {
        let sc = Scratch::new("write");
        let d = sc.dirs();
        fs::create_dir_all(&d.sway).unwrap();
        fs::write(d.sway.join("config"), SWAY).unwrap();
        // A lock.css that has only the picture of the other page.
        fs::create_dir_all(d.lock.parent().unwrap()).unwrap();
        let picture = "window { background-image: url(\"file:///a.png\"); }\n";
        fs::write(&d.lock, picture).unwrap();

        let st = write(&d, &ColorSettings { accent: "#3a86ff".into() }, true).unwrap();
        assert_eq!(st.settings.accent, "#3a86ff");
        let seen = accents(&d);
        assert!(seen.iter().all(|a| a.as_deref() == Some("#3a86ff")), "{seen:?}");
        assert!(fs::read_to_string(d.waybar.join("style.css")).unwrap().contains("@import \"accent.css\""));
        assert!(fs::read_to_string(&d.lock).unwrap().starts_with(picture));
        // The first time, what was there is kept.
        assert_eq!(fs::read_to_string(d.sway.join("config.sway-ricing-bak")).unwrap(), SWAY);

        let back = reset(&d, true).unwrap();
        assert_eq!(back.settings.accent, SOPLOS);
        assert_eq!(fs::read_to_string(d.sway.join("config")).unwrap(), SWAY);
        assert_eq!(fs::read_to_string(&d.lock).unwrap(), picture, "the picture stays; only the accent block goes");
        assert_eq!(accents(&d)[3].as_deref(), Some(SOPLOS), "accent.css is kept, not deleted, so the import never dangles");
    }

    #[test]
    fn nothing_is_written_outside_sway_or_with_a_wild_color() {
        let sc = Scratch::new("refuse");
        let d = sc.dirs();
        fs::create_dir_all(&d.sway).unwrap();
        fs::write(d.sway.join("config"), SWAY).unwrap();
        assert!(write(&d, &ColorSettings { accent: "#3a86ff".into() }, false).is_err());
        assert!(write(&d, &ColorSettings { accent: "blue".into() }, true).is_err());
        assert_eq!(fs::read_to_string(d.sway.join("config")).unwrap(), SWAY);
        assert!(!d.fuzzel.exists() && !d.waybar.join(ACCENT_FILE).exists());
    }

    #[test]
    fn a_lock_css_with_only_the_accent_is_removed_when_it_goes() {
        let sc = Scratch::new("lock");
        let d = sc.dirs();
        fs::create_dir_all(&d.sway).unwrap();
        fs::write(d.sway.join("config"), SWAY).unwrap();
        write(&d, &ColorSettings { accent: "#3a86ff".into() }, true).unwrap();
        assert!(d.lock.exists());
        reset(&d, true).unwrap();
        assert!(!d.lock.exists());
    }
}
