// The page "Bar" over the files of Waybar. It knows folders and files, not Tauri: the commands
// (commands/bar.rs) only give it the folders and send the signal that reloads the bar.
//
// The rules, for the user who has their own files:
//   - what is not asked for is not written (bar_model::apply);
//   - the first time a file is changed, the one that was there is kept next to it, as
//     `<name>.sway-ricing-bak`, and that copy is never replaced;
//   - nothing is written if this is not a session of Sway (the page can still be seen);
//   - a file is written whole or not at all (a temporary file, then a rename).

use crate::bar_model::{self, BarSettings};
use serde::Serialize;
use serde_json::{Map, Value};
use std::fs;
use std::path::{Path, PathBuf};

/// The configuration and the style of Soplos Sway, for a machine that has no file of its own
/// and as the last resort of "back to the look of Soplos".
pub const DEFAULT_CONFIG: &str = include_str!("../resources/soplos/waybar/config");
pub const DEFAULT_STYLE: &str = include_str!("../resources/soplos/waybar/style.css");
const BACKUP: &str = "sway-ricing-bak";

pub struct Dirs {
    /// `~/.config/waybar`
    pub waybar: PathBuf,
    /// `/etc/skel/.config/waybar`: the files every new user of Soplos starts with.
    pub skel: PathBuf,
}

#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct BarState {
    /// One for each bar of the file.
    pub bars: Vec<BarSettings>,
    /// How many workspaces the bar always shows.
    pub workspaces: u32,
    /// The user has a configuration of Waybar. Without it the page shows the one of Soplos.
    pub exists: bool,
    /// The changes can be written: this is a session of Sway.
    pub can_apply: bool,
    /// Why the configuration is not shown as it is (it cannot be read).
    pub error: Option<String>,
    /// The pieces the page knows, and the modules the group of the system can hold.
    pub pieces: Vec<String>,
    pub system_modules: Vec<String>,
}

fn catalog() -> (Vec<String>, Vec<String>) {
    (bar_model::PIECES.iter().map(|s| s.to_string()).collect(), bar_model::SYSTEM_MODULES.iter().map(|s| s.to_string()).collect())
}

fn read(path: &Path) -> Option<String> {
    fs::read_to_string(path).ok()
}

fn write_atomic(path: &Path, text: &str) -> Result<(), String> {
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("file");
    let tmp = path.with_file_name(format!(".{name}.tmp"));
    fs::write(&tmp, text).map_err(|e| format!("{}: {e}", tmp.display()))?;
    fs::rename(&tmp, path).map_err(|e| {
        let _ = fs::remove_file(&tmp);
        format!("{}: {e}", path.display())
    })
}

/// Keeps the file that is there, once.
fn keep_original(path: &Path) -> Result<(), String> {
    let backup = path.with_file_name(format!("{}.{BACKUP}", path.file_name().and_then(|n| n.to_str()).unwrap_or("file")));
    if path.is_file() && !backup.exists() {
        fs::copy(path, &backup).map_err(|e| format!("{}: {e}", backup.display()))?;
    }
    Ok(())
}

/// The configuration Waybar reads: `config`, else `config.jsonc`.
fn config_path(dirs: &Dirs) -> PathBuf {
    let plain = dirs.waybar.join("config");
    let jsonc = dirs.waybar.join("config.jsonc");
    if !plain.exists() && jsonc.exists() { jsonc } else { plain }
}

fn soplos() -> Vec<Map<String, Value>> {
    bar_model::parse_bars(DEFAULT_CONFIG).expect("the configuration of Soplos is valid")
}

pub fn read_state(dirs: &Dirs, can_apply: bool) -> BarState {
    let file = read(&config_path(dirs));
    let css = read(&dirs.waybar.join(bar_model::STYLE_FILE));
    let exists = file.is_some();
    // What cannot be read is shown as the bar of Soplos, and nothing can be applied over it.
    let (bars, css, error) = match bar_model::parse_bars(file.as_deref().unwrap_or(DEFAULT_CONFIG)) {
        Ok(bars) => (bars, css, None),
        Err(error) => (soplos(), None, Some(error)),
    };
    let (pieces, system_modules) = catalog();
    BarState {
        workspaces: bar_model::persistent_workspaces(&bars).unwrap_or(0),
        bars: bar_model::read_all(&bars, css.as_deref()),
        exists,
        can_apply: can_apply && error.is_none(),
        error,
        pieces,
        system_modules,
    }
}

/// The workspaces the bar shows: the ones of the user's file (of Soplos without a file).
pub fn workspaces(dirs: &Dirs) -> Result<Option<u32>, String> {
    let text = read(&config_path(dirs));
    Ok(bar_model::persistent_workspaces(&bar_model::parse_bars(text.as_deref().unwrap_or(DEFAULT_CONFIG))?))
}

pub fn apply(dirs: &Dirs, wanted: &[BarSettings], can_apply: bool) -> Result<BarState, String> {
    if !can_apply {
        return Err("this is not a session of Sway: the changes are not written".into());
    }
    let config_path = config_path(dirs);
    let style_path = dirs.waybar.join("style.css");
    let text = read(&config_path);
    let css = read(&dirs.waybar.join(bar_model::STYLE_FILE));
    let bars = bar_model::parse_bars(text.as_deref().unwrap_or(DEFAULT_CONFIG))?;
    let (new_bars, settings) = bar_model::apply_all(&bars, css.as_deref(), wanted)?;
    if wanted == bar_model::read_all(&bars, css.as_deref()) && text.is_some() {
        return Ok(read_state(dirs, can_apply));
    }

    fs::create_dir_all(&dirs.waybar).map_err(|e| format!("{}: {e}", dirs.waybar.display()))?;
    keep_original(&config_path)?;
    keep_original(&style_path)?;
    write_atomic(&config_path, &bar_model::to_text(&new_bars)?)?;
    write_atomic(&dirs.waybar.join(bar_model::STYLE_FILE), &bar_model::style_css(&settings))?;
    let style = read(&style_path).unwrap_or_else(|| DEFAULT_STYLE.to_string());
    if let Some(with_import) = bar_model::with_import(&style) {
        write_atomic(&style_path, &with_import)?;
    }
    Ok(read_state(dirs, can_apply))
}

/// Every bar with workspaces shows `n` of them. Returns whether the file was written.
pub fn set_workspaces(dirs: &Dirs, n: u32, can_apply: bool) -> Result<bool, String> {
    if !can_apply {
        return Err("this is not a session of Sway: the changes are not written".into());
    }
    let path = config_path(dirs);
    let text = read(&path);
    let mut bars = bar_model::parse_bars(text.as_deref().unwrap_or(DEFAULT_CONFIG))?;
    let mut changed = false;
    for bar in &mut bars {
        changed |= bar_model::set_persistent_workspaces(bar, n);
    }
    if !changed {
        return Ok(false);
    }
    fs::create_dir_all(&dirs.waybar).map_err(|e| format!("{}: {e}", dirs.waybar.display()))?;
    keep_original(&path)?;
    write_atomic(&path, &bar_model::to_text(&bars)?)?;
    Ok(true)
}

/// Back to the look of Soplos: the files of the skel (or the ones the program carries) take the
/// place of the user's, which are kept as a copy the first time. The number of workspaces the
/// user had stays: it goes with their keys.
pub fn reset(dirs: &Dirs, can_apply: bool) -> Result<BarState, String> {
    if !can_apply {
        return Err("this is not a session of Sway: the changes are not written".into());
    }
    let count = workspaces(dirs).ok().flatten();
    fs::create_dir_all(&dirs.waybar).map_err(|e| format!("{}: {e}", dirs.waybar.display()))?;
    let used = config_path(dirs);
    let style = dirs.waybar.join("style.css");
    for (path, name, default) in [(&used, "config", DEFAULT_CONFIG), (&style, "style.css", DEFAULT_STYLE)] {
        keep_original(path)?;
        let text = read(&dirs.skel.join(name)).unwrap_or_else(|| default.to_string());
        write_atomic(path, &text)?;
    }
    let css = dirs.waybar.join(bar_model::STYLE_FILE);
    if css.exists() {
        fs::remove_file(&css).map_err(|e| format!("{}: {e}", css.display()))?;
    }
    if let Some(n) = count {
        set_workspaces(dirs, n, can_apply)?;
    }
    Ok(read_state(dirs, can_apply))
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Scratch(PathBuf);
    impl Scratch {
        fn new(name: &str) -> Scratch {
            let dir = std::env::temp_dir().join(format!("sway-ricing-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(&dir).unwrap();
            Scratch(dir)
        }
        fn dirs(&self) -> Dirs {
            Dirs { waybar: self.0.join("home/waybar"), skel: self.0.join("skel") }
        }
    }
    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn first(dirs: &Dirs) -> BarSettings {
        read_state(dirs, true).bars.remove(0)
    }

    fn one(dirs: &Dirs, s: &BarSettings, can_apply: bool) -> Result<BarState, String> {
        apply(dirs, std::slice::from_ref(s), can_apply)
    }

    fn wanted(dirs: &Dirs) -> BarSettings {
        let mut s = first(dirs);
        s.position = "top".into();
        s.style = "islands".into();
        s.height = 40;
        s
    }

    #[test]
    fn without_files_the_page_shows_the_bar_of_soplos() {
        let t = Scratch::new("none");
        let state = read_state(&t.dirs(), true);
        assert!(!state.exists && state.error.is_none());
        assert_eq!((state.bars[0].position.as_str(), state.bars[0].height), ("bottom", 36));
    }

    #[test]
    fn what_is_applied_is_read_back_and_the_style_is_imported() {
        let t = Scratch::new("apply");
        let d = t.dirs();
        let w = wanted(&d);
        let state = one(&d, &w, true).unwrap();
        assert!(state.exists);
        assert_eq!(state.bars[0], BarSettings { origin: Some(0), ..w.clone() });
        let style = fs::read_to_string(d.waybar.join("style.css")).unwrap();
        assert!(style.contains(DEFAULT_STYLE) && style.contains("@import \"ricing.css\""));
        // There was nothing of the user's: no copy to keep.
        assert!(!d.waybar.join("config.sway-ricing-bak").exists());
        // The same again changes nothing and does not stack the import.
        one(&d, &w, true).unwrap();
        assert_eq!(fs::read_to_string(d.waybar.join("style.css")).unwrap().matches("@import").count(), 1);
    }

    #[test]
    fn the_file_of_the_user_is_kept_once_and_the_rest_of_it_stays() {
        let t = Scratch::new("keep");
        let d = t.dirs();
        fs::create_dir_all(&d.waybar).unwrap();
        let mine = "// mine\n{ \"position\": \"bottom\", \"height\": 30, \"modules-left\": [\"clock\"], \"custom/own\": { \"format\": \"x\" } }\n";
        fs::write(d.waybar.join("config"), mine).unwrap();
        fs::write(d.waybar.join("style.css"), "* { color: red; }\n").unwrap();
        let mut w = first(&d);
        w.height = 44;
        one(&d, &w, true).unwrap();
        assert_eq!(fs::read_to_string(d.waybar.join("config.sway-ricing-bak")).unwrap(), mine);
        let config = bar_model::parse_bars(&fs::read_to_string(d.waybar.join("config")).unwrap()).unwrap().remove(0);
        assert_eq!(config["height"], 44);
        assert_eq!(config["custom/own"]["format"], "x");
        let style = fs::read_to_string(d.waybar.join("style.css")).unwrap();
        assert!(style.starts_with("* { color: red; }\n"));
        // A second change does not replace the copy of the original.
        w.height = 50;
        one(&d, &w, true).unwrap();
        assert_eq!(fs::read_to_string(d.waybar.join("config.sway-ricing-bak")).unwrap(), mine);
    }

    #[test]
    fn a_config_jsonc_is_the_one_used() {
        let t = Scratch::new("jsonc");
        let d = t.dirs();
        fs::create_dir_all(&d.waybar).unwrap();
        fs::write(d.waybar.join("config.jsonc"), "{ \"height\": 30 }").unwrap();
        let mut w = first(&d);
        assert_eq!(w.height, 30);
        w.height = 40;
        one(&d, &w, true).unwrap();
        assert!(!d.waybar.join("config").exists());
        assert_eq!(first(&d).height, 40);
    }

    #[test]
    fn the_workspaces_stay_after_going_back_to_soplos() {
        let t = Scratch::new("count");
        let d = t.dirs();
        assert_eq!(read_state(&d, true).workspaces, 5);
        set_workspaces(&d, 8, true).unwrap();
        assert_eq!(reset(&d, true).unwrap().workspaces, 8);
    }

    #[test]
    fn nothing_is_written_outside_sway() {
        let t = Scratch::new("outside");
        let d = t.dirs();
        let w = wanted(&d);
        assert!(one(&d, &w, false).is_err());
        assert!(reset(&d, false).is_err());
        assert!(!d.waybar.exists());
    }

    #[test]
    fn a_wrong_value_is_refused_and_nothing_is_written() {
        let t = Scratch::new("wrong");
        let d = t.dirs();
        let mut w = wanted(&d);
        w.height = 3;
        assert!(one(&d, &w, true).is_err());
        assert!(!d.waybar.join("config").exists());
    }

    #[test]
    fn back_to_soplos_uses_the_skel_and_takes_the_style_away() {
        let t = Scratch::new("reset");
        let d = t.dirs();
        let w = wanted(&d);
        one(&d, &w, true).unwrap();
        fs::create_dir_all(&d.skel).unwrap();
        fs::write(d.skel.join("config"), "{ \"position\": \"bottom\", \"height\": 31 }\n").unwrap();
        fs::write(d.skel.join("style.css"), "/* skel */\n").unwrap();
        let state = reset(&d, true).unwrap();
        assert_eq!((state.bars[0].height, state.bars[0].style.as_str()), (31, "bar"));
        assert!(!d.waybar.join("ricing.css").exists());
        assert_eq!(fs::read_to_string(d.waybar.join("style.css")).unwrap(), "/* skel */\n");
        // Without a skel the one the program carries is used.
        fs::remove_dir_all(&d.skel).unwrap();
        assert_eq!(reset(&d, true).unwrap().bars[0].height, 36);
    }

    #[test]
    fn a_file_that_cannot_be_read_is_shown_and_not_changed() {
        let t = Scratch::new("broken");
        let d = t.dirs();
        fs::create_dir_all(&d.waybar).unwrap();
        fs::write(d.waybar.join("config"), "{ this is not json").unwrap();
        let state = read_state(&d, true);
        assert!(state.error.is_some() && !state.can_apply);
        let w = wanted(&d);
        assert!(one(&d, &w, true).is_err());
        assert_eq!(fs::read_to_string(d.waybar.join("config")).unwrap(), "{ this is not json");
    }
}
