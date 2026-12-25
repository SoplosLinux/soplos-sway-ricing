mod bar_files;
mod bar_model;
mod colors_files;
mod windows_files;
mod appearance_files;
mod ini;
mod launcher_files;
mod lock_files;
mod pressed_key;
mod shortcuts_files;
mod textfile;
mod wallpapers_files;
mod workspaces_files;
mod commands;
mod system_theme;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        // Must be the first plugin registered: it needs to intercept and
        // exit a second launch before anything else runs.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            use tauri::Manager;
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.unminimize();
                let _ = window.set_focus();
            }
        }))
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            system_theme::watch_gtk_theme(app.handle().clone());
            pressed_key::watch(app);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            system_theme::get_system_theme,
            commands::environment::get_environment_info,
            commands::environment::get_system_language,
            commands::bar::read_bar,
            commands::bar::apply_bar,
            commands::bar::reset_bar,
            commands::colors::read_colors,
            commands::colors::apply_colors,
            commands::colors::reset_colors,
            commands::windows::read_windows,
            commands::windows::apply_windows,
            commands::windows::reset_windows,
            commands::images::default_image_folder,
            commands::images::scan_images,
            commands::images::make_thumbnail,
            commands::pages::read_wallpapers,
            commands::pages::apply_wallpaper,
            commands::pages::read_launcher,
            commands::pages::apply_launcher,
            commands::pages::reset_launcher,
            commands::pages::read_appearance,
            commands::pages::apply_appearance,
            commands::pages::read_shortcuts,
            commands::pages::change_shortcut,
            pressed_key::capture_keys,
            commands::pages::read_workspaces,
            commands::pages::apply_workspaces,
            commands::pages::read_lock,
            commands::pages::apply_lock,
            commands::pages::reset_lock,

        ])
        .run(tauri::generate_context!())
        .expect("error while running Soplos Sway Ricing");
}
