// The commands of the page "Colors": folders to colors_files.rs, then the programs that show the
// accent read their files again (Sway, Waybar, Mako).

use crate::colors_files::{self, ColorSettings, ColorState, Dirs};
use crate::commands::bar::{can_apply, config_home, reload_waybar};
use std::path::PathBuf;
use std::process::{Command, Stdio};

fn dirs() -> Dirs {
    let c = config_home();
    let skel = PathBuf::from("/etc/skel/.config");
    Dirs {
        sway: c.join("sway"),
        skel_sway: skel.join("sway"),
        fuzzel: c.join("fuzzel/fuzzel.ini"),
        skel_fuzzel: skel.join("fuzzel/fuzzel.ini"),
        mako: c.join("mako/config"),
        skel_mako: skel.join("mako/config"),
        waybar: c.join("waybar"),
        skel_waybar: skel.join("waybar"),
        lock: c.join("soplos-sway/lock.css"),
    }
}

/// Run a program and ignore the result: the programs are only asked to read their files again.
fn run(program: &str, args: &[&str]) {
    let _ = Command::new(program).args(args).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status();
}

fn reload() {
    if std::env::var_os("SWAYSOCK").is_some() {
        run("swaymsg", &["reload"]);
    }
    reload_waybar();
    run("makoctl", &["reload"]);
}

#[tauri::command(async)]
pub fn read_colors() -> ColorState {
    colors_files::read_state(&dirs(), can_apply())
}

#[tauri::command(async)]
pub fn apply_colors(settings: ColorSettings) -> Result<ColorState, String> {
    let _change = crate::textfile::one_at_a_time();
    let state = colors_files::write(&dirs(), &settings, can_apply())?;
    reload();
    Ok(state)
}

#[tauri::command(async)]
pub fn reset_colors() -> Result<ColorState, String> {
    let _change = crate::textfile::one_at_a_time();
    let state = colors_files::reset(&dirs(), can_apply())?;
    reload();
    Ok(state)
}
