// The commands of the page "Windows": folders to windows_files.rs, and Sway reads its file again.

use crate::commands::bar::{can_apply, config_home};
use crate::windows_files::{self, Dirs, WindowSettings, WindowState};
use std::path::PathBuf;
use std::process::{Command, Stdio};

fn dirs() -> Dirs {
    Dirs { sway: config_home().join("sway"), skel: PathBuf::from("/etc/skel/.config/sway") }
}

fn reload_sway() {
    if std::env::var_os("SWAYSOCK").is_none() { return; }
    let _ = Command::new("swaymsg").arg("reload").stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status();
}

/// Sway takes the gaps of the file only for the workspaces it creates later; the open ones are told.
fn set_gaps(s: &WindowSettings) {
    if std::env::var_os("SWAYSOCK").is_none() { return; }
    let _ = Command::new("swaymsg").args(["--", &windows_files::gaps_order(s)]).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status();
}

#[tauri::command(async)]
pub fn read_windows() -> WindowState { windows_files::read_state(&dirs(), can_apply()) }

#[tauri::command(async)]
pub fn apply_windows(settings: WindowSettings) -> Result<WindowState, String> {
    let _change = crate::textfile::one_at_a_time();
    let before = windows_files::read_state(&dirs(), can_apply()).settings;
    let s = windows_files::write(&dirs(), &settings, can_apply())?;
    reload_sway();
    // Gaps of a single workspace, set by the user, are left alone when these did not change.
    if (before.gaps_inner, before.gaps_edge) != (settings.gaps_inner, settings.gaps_edge) { set_gaps(&settings); }
    Ok(s)
}

#[tauri::command(async)]
pub fn reset_windows() -> Result<WindowState, String> {
    let _change = crate::textfile::one_at_a_time();
    let s = windows_files::reset(&dirs(), can_apply())?;
    reload_sway();
    set_gaps(&s.settings);
    Ok(s)
}
