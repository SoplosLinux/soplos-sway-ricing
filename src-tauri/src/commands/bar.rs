// The commands of the page "Bar": they give the folders to bar_files.rs and, when something was
// written, ask Waybar to read its files again.

use crate::bar_files::{self, BarState, Dirs};
use crate::bar_model::BarSettings;
use std::path::PathBuf;
use std::process::{Command, Stdio};

/// `~/.config`, or the folder in SWAY_RICING_CONFIG_DIR: it lets the program be tried on a
/// folder that is not the real one (`SWAY_RICING_CONFIG_DIR=/tmp/try sway-ricing`).
pub(crate) fn config_home() -> PathBuf {
    if let Some(dir) = std::env::var_os("SWAY_RICING_CONFIG_DIR").filter(|d| !d.is_empty()) {
        return PathBuf::from(dir);
    }
    std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
        .unwrap_or_else(|| PathBuf::from(".config"))
}

fn dirs() -> Dirs {
    Dirs { waybar: config_home().join("waybar"), skel: PathBuf::from("/etc/skel/.config/waybar") }
}

/// Changes are written in a session of Sway, or anywhere with SWAY_RICING_FORCE=1 (to try the
/// program on another desktop, together with SWAY_RICING_CONFIG_DIR).
pub(crate) fn can_apply() -> bool {
    let sway = std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default().to_lowercase().contains("sway") || std::env::var_os("SWAYSOCK").is_some();
    sway || std::env::var("SWAY_RICING_FORCE").as_deref() == Ok("1")
}

/// Waybar reads its configuration and its style again when it gets SIGUSR2.
pub(crate) fn reload_waybar() {
    let _ = Command::new("pkill").args(["-USR2", "-x", "waybar"]).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status();
}

#[tauri::command(async)]
pub fn read_bar() -> BarState {
    bar_files::read_state(&dirs(), can_apply())
}

#[tauri::command(async)]
pub fn apply_bar(bars: Vec<BarSettings>) -> Result<BarState, String> {
    let _change = crate::textfile::one_at_a_time();
    let state = bar_files::apply(&dirs(), &bars, can_apply())?;
    reload_waybar();
    Ok(state)
}

#[tauri::command(async)]
pub fn reset_bar() -> Result<BarState, String> {
    let _change = crate::textfile::one_at_a_time();
    let state = bar_files::reset(&dirs(), can_apply())?;
    reload_waybar();
    Ok(state)
}
