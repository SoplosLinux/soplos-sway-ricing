// The key pressed in the dialog that changes a shortcut, with the name Sway gives it in the
// keyboard layout of the user: the key at the right of the L is `ntilde` in Spanish and `m` in
// French. The page cannot tell: WebKitGTK gives the place of the key in an American keyboard, and
// nothing at all for a dead key (the accents).

use gtk::gdk::{self, ModifierType};
use gtk::glib::Propagation;
use gtk::prelude::*;
use std::sync::atomic::{AtomicBool, Ordering};
use tauri::{Emitter, Manager};

/// Whether the dialog is open. Only then the keys are read, and the page does not get them.
static CAPTURING: AtomicBool = AtomicBool::new(false);

#[tauri::command]
pub fn capture_keys(on: bool) {
    CAPTURING.store(on, Ordering::Relaxed);
}

/// The name of a key as Sway writes it. GDK leaves out the XF86 of the media keys.
fn sway_name(keyval: u32) -> Option<String> {
    let name = gdk::keys::Key::from(keyval).name()?.to_string();
    let media = (0x1008_0000..=0x1008_ffff).contains(&keyval) && !name.starts_with("XF86") && !name.starts_with("0x");
    Some(if media { format!("XF86{name}") } else { name })
}

/// Called once, from the main thread.
pub fn watch(app: &tauri::App) {
    let Some(window) = app.get_webview_window("main") else { return };
    let Ok(gtk_window) = window.gtk_window() else { return };
    gtk_window.connect_key_press_event(move |widget, event| {
        if !CAPTURING.load(Ordering::Relaxed) || event.is_modifier() {
            return Propagation::Proceed;
        }
        // Without Shift or Caps Lock: Sway looks for the key as it is without them.
        let key = gdk::Keymap::for_display(&widget.display())
            .and_then(|map| map.translate_keyboard_state(event.hardware_keycode().into(), ModifierType::empty(), event.group().into()))
            .map(|(keyval, ..)| keyval);
        match key.and_then(sway_name) {
            // It closes the dialog.
            Some(name) if name == "Escape" => Propagation::Proceed,
            Some(name) => {
                let _ = window.emit("shortcut-key", name);
                Propagation::Stop
            }
            None => Propagation::Stop,
        }
    });
}

#[cfg(test)]
mod tests {
    use super::sway_name;

    #[test]
    fn keys_have_the_names_of_sway() {
        for (keyval, name) in [(0x61, "a"), (0xf1, "ntilde"), (0xfe51, "dead_acute"), (0x26, "ampersand"), (0x6ca, "Cyrillic_shorti"), (0xff0d, "Return"), (0xffc2, "F5"), (0x1008_ff12, "XF86AudioMute")] {
            assert_eq!(sway_name(keyval).as_deref(), Some(name));
            assert!(crate::shortcuts_files::valid_keys(&format!("$mod+{name}")), "{name}");
        }
    }
}
