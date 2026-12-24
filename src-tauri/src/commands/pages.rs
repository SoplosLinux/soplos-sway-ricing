// The commands of the pages Wallpapers, Launcher and notices, Appearance, Login and lock,
// Shortcuts and Workspaces: they give the folders to the *_files modules and, when something was
// written, tell the program that shows it to read its files again.

use crate::appearance_files::{self as app, AppearanceState, Look};
use crate::commands::bar::{can_apply, config_home};
use crate::launcher_files::{self, LauncherSettings, LauncherState};
use crate::lock_files::{self, LockState};
use crate::shortcuts_files::{self, ShortcutState};
use crate::textfile;
use crate::wallpapers_files::{self, WallpaperState};
use serde::Serialize;
use std::path::PathBuf;
use std::process::{Command, Stdio};

fn home() -> PathBuf {
    std::env::var_os("HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("/"))
}

/// Run a program and say whether it worked. Nothing is passed through a shell.
fn run(program: &str, args: &[&str]) -> bool {
    Command::new(program).args(args).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status().map_or(false, |s| s.success())
}

fn output(program: &str, args: &[&str]) -> Option<String> {
    let o = Command::new(program).args(args).stdin(Stdio::null()).stderr(Stdio::null()).output().ok()?;
    o.status.success().then(|| String::from_utf8_lossy(&o.stdout).to_string())
}

fn in_sway() -> bool { std::env::var_os("SWAYSOCK").is_some() }

fn reload_sway() { if in_sway() { run("swaymsg", &["reload"]); } }

// ---------------------------------------------------------------- wallpapers

fn wallpaper_conf() -> PathBuf { config_home().join("sway/wallpaper.conf") }

#[tauri::command(async)]
pub fn read_wallpapers() -> WallpaperState {
    wallpapers_files::read_state(&wallpaper_conf(), can_apply())
}

#[tauri::command(async)]
pub fn apply_wallpaper(path: String, mode: String) -> Result<WallpaperState, String> {
    let _change = crate::textfile::one_at_a_time();
    let state = wallpapers_files::write(&wallpaper_conf(), &path, &mode, can_apply())?;
    if in_sway() { run("swaymsg", &["output", "*", "bg", &path, &mode]); }
    Ok(state)
}

// ------------------------------------------------------------------ launcher

fn launcher_dirs() -> launcher_files::Dirs {
    let c = config_home();
    launcher_files::Dirs { fuzzel: c.join("fuzzel/fuzzel.ini"), mako: c.join("mako/config"), skel_fuzzel: PathBuf::from("/etc/skel/.config/fuzzel/fuzzel.ini"), skel_mako: PathBuf::from("/etc/skel/.config/mako/config") }
}

#[tauri::command(async)]
pub fn read_launcher() -> LauncherState { launcher_files::read_state(&launcher_dirs(), can_apply()) }

#[tauri::command(async)]
pub fn apply_launcher(settings: LauncherSettings) -> Result<LauncherState, String> {
    let _change = crate::textfile::one_at_a_time();
    let s = launcher_files::write(&launcher_dirs(), &settings, can_apply())?;
    run("makoctl", &["reload"]);
    Ok(s)
}

#[tauri::command(async)]
pub fn reset_launcher() -> Result<LauncherState, String> {
    let _change = crate::textfile::one_at_a_time();
    let s = launcher_files::reset(&launcher_dirs(), can_apply())?;
    run("makoctl", &["reload"]);
    Ok(s)
}

// ---------------------------------------------------------------- appearance

fn sway_files() -> shortcuts_files::Dirs {
    shortcuts_files::Dirs { config: config_home().join("sway/config"), skel: PathBuf::from("/etc/skel/.config/sway/config") }
}

fn gs_get(key: &str) -> Option<String> {
    output("gsettings", &["get", "org.gnome.desktop.interface", key]).map(|s| app::unquote(&s))
}

fn read_look() -> Look {
    let (font, font_size) = app::split_font(&gs_get("font-name").unwrap_or_else(|| "Ubuntu 11".into()));
    Look {
        icons: gs_get("icon-theme").unwrap_or_default(),
        cursor: gs_get("cursor-theme").unwrap_or_default(),
        cursor_size: gs_get("cursor-size").and_then(|s| s.parse().ok()).unwrap_or(24),
        gtk: gs_get("gtk-theme").unwrap_or_default(),
        font,
        font_size,
    }
}

fn appearance_state() -> AppearanceState {
    let data = |sub: &str| vec![PathBuf::from("/usr/share").join(sub), home().join(".local/share").join(sub)];
    let mut icon_dirs = data("icons");
    icon_dirs.push(home().join(".icons"));
    let fonts = output("fc-list", &[":", "family"]).map(|t| app::font_families(&t)).unwrap_or_default();
    AppearanceState {
        look: read_look(),
        lists: app::Lists { icons: app::icon_themes(&icon_dirs), cursors: app::cursor_themes(&icon_dirs), gtk: app::gtk_themes(&data("themes")), fonts },
        can_apply: can_apply(),
    }
}

#[tauri::command(async)]
pub fn read_appearance() -> AppearanceState { appearance_state() }

#[tauri::command(async)]
pub fn apply_appearance(look: Look) -> Result<AppearanceState, String> {
    let _change = crate::textfile::one_at_a_time();
    app::validate(&look)?;
    if !can_apply() { return Err("not a session of Sway".into()); }
    // The line of the cursor in the file of Sway, always (also when trying the program on another folder).
    let d = sway_files();
    let base = textfile::read(&d.config).or_else(|| textfile::read(&d.skel)).ok_or("no Sway configuration found")?;
    let new = app::set_cursor_line(&base, &look.cursor, look.cursor_size);
    if new != base { textfile::save(&d.config, &new)?; }
    // dconf is the real one of the user: it is not touched while the program is tried on another folder.
    if std::env::var_os("SWAY_RICING_CONFIG_DIR").is_none() {
        let schema = "org.gnome.desktop.interface";
        let font = format!("{} {}", look.font, look.font_size);
        let size = look.cursor_size.to_string();
        let mut failed = Vec::new();
        // The programs that follow the desktop ask for the scheme, not for the name of the theme. It
        // goes first, so they find it when the name changes. Without a new theme it stays as it is.
        if gs_get("gtk-theme").as_deref() != Some(look.gtk.as_str()) && !run("gsettings", &["set", schema, "color-scheme", app::color_scheme(&look.gtk)]) {
            failed.push("color-scheme");
        }
        for (key, value) in [("icon-theme", &look.icons), ("cursor-theme", &look.cursor), ("cursor-size", &size), ("gtk-theme", &look.gtk), ("font-name", &font)] {
            if !run("gsettings", &["set", schema, key, value]) { failed.push(key); }
        }
        if !failed.is_empty() { return Err(format!("gsettings: {}", failed.join(", "))); }
    }
    if in_sway() { run("swaymsg", &["seat", "*", "xcursor_theme", &look.cursor, &look.cursor_size.to_string()]); }
    Ok(appearance_state())
}

// ------------------------------------------------------------------ shortcuts

#[tauri::command(async)]
pub fn read_shortcuts() -> ShortcutState { shortcuts_files::read_state(&sway_files(), can_apply()) }

#[tauri::command(async)]
pub fn change_shortcut(line: usize, was: String, command: String, keys: String) -> Result<ShortcutState, String> {
    let _change = crate::textfile::one_at_a_time();
    let s = shortcuts_files::write(&sway_files(), line, (&was, &command), &keys, can_apply())?;
    reload_sway();
    Ok(s)
}

// ----------------------------------------------------------------- workspaces

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceState {
    pub count: u32,
    pub max: u32,
    /// The workspaces Sway has now (with windows, or on screen).
    pub active: Vec<u32>,
    pub can_apply: bool,
}

fn waybar_dirs() -> crate::bar_files::Dirs {
    crate::bar_files::Dirs { waybar: config_home().join("waybar"), skel: PathBuf::from("/etc/skel/.config/waybar") }
}

fn active_workspaces() -> Vec<u32> {
    if !in_sway() { return Vec::new(); }
    output("swaymsg", &["-r", "-t", "get_workspaces"]).map(|t| crate::workspaces_files::active(&t)).unwrap_or_default()
}

fn workspace_state() -> WorkspaceState {
    // What the bar shows is what the user sees; the keys only when the bar says nothing.
    let count = crate::bar_files::workspaces(&waybar_dirs()).ok().flatten().filter(|n| *n > 0)
        .map(|n| n.min(crate::workspaces_files::MAX))
        .unwrap_or_else(|| shortcuts_files::workspace_count(&sway_files()));
    WorkspaceState { count, max: crate::workspaces_files::MAX, active: active_workspaces(), can_apply: can_apply() }
}

#[tauri::command(async)]
pub fn read_workspaces() -> WorkspaceState { workspace_state() }

#[tauri::command(async)]
pub fn apply_workspaces(count: u32) -> Result<WorkspaceState, String> {
    let _change = crate::textfile::one_at_a_time();
    // A bar that cannot be read stops the change before Sway's file is touched.
    let waybar = waybar_dirs();
    crate::bar_files::workspaces(&waybar)?;
    shortcuts_files::write_workspaces(&sway_files(), count, can_apply())?;
    reload_sway();
    // The bar shows as many as there are.
    if crate::bar_files::set_workspaces(&waybar, count, can_apply())? {
        crate::commands::bar::reload_waybar();
    }
    Ok(workspace_state())
}

// ------------------------------------------------------------------ lock screen

fn lock_file() -> PathBuf { config_home().join("soplos-sway/lock.css") }

#[tauri::command(async)]
pub fn read_lock() -> LockState { lock_files::read_state(&lock_file()) }

#[tauri::command(async)]
pub fn apply_lock(path: String) -> Result<LockState, String> {
    let _change = crate::textfile::one_at_a_time();
    lock_files::write(&lock_file(), &path)
}

#[tauri::command(async)]
pub fn reset_lock() -> Result<LockState, String> {
    let _change = crate::textfile::one_at_a_time();
    lock_files::reset(&lock_file())
}
