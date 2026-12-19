// What the window needs to know about the session: the desktop, the display protocol and the
// language. The theme (light or dark) is in system_theme.rs.

use serde::Serialize;

#[derive(Serialize)]
pub struct EnvironmentInfo {
    #[serde(rename = "desktopEnvironment")]
    pub desktop_environment: String,
    #[serde(rename = "displayProtocol")]
    pub display_protocol: String,
}

pub fn desktop_environment() -> String {
    let current_desktop = std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default().to_lowercase();
    if current_desktop.contains("sway") || std::env::var_os("SWAYSOCK").is_some() {
        "sway"
    } else if current_desktop.contains("gnome") {
        "gnome"
    } else if current_desktop.contains("kde") || current_desktop.contains("plasma") {
        "kde"
    } else if current_desktop.contains("xfce") {
        "xfce"
    } else {
        "unknown"
    }
    .to_string()
}

pub fn display_protocol() -> String {
    let session_type = std::env::var("XDG_SESSION_TYPE").unwrap_or_default().to_lowercase();
    if session_type == "wayland" {
        "wayland"
    } else if session_type == "x11" || std::env::var("DISPLAY").is_ok() {
        "x11"
    } else {
        "unknown"
    }
    .to_string()
}

#[tauri::command]
pub fn get_environment_info() -> EnvironmentInfo {
    EnvironmentInfo { desktop_environment: desktop_environment(), display_protocol: display_protocol() }
}

/// The language of the session, as gettext picks it: the first of LANGUAGE, then LC_ALL,
/// LC_MESSAGES and LANG. Only the language ("es" of "es_ES.UTF-8"); "" when none is set or
/// it is the C locale. The window does not trust the language WebKit reports.
pub fn session_language(get: impl Fn(&str) -> Option<String>) -> String {
    let first = |name: &str| get(name).map(|v| v.split(':').next().unwrap_or("").to_string()).filter(|v| !v.is_empty());
    let value = first("LANGUAGE").or_else(|| first("LC_ALL")).or_else(|| first("LC_MESSAGES")).or_else(|| first("LANG")).unwrap_or_default();
    let language: String = value.chars().take_while(|c| c.is_ascii_alphabetic()).collect::<String>().to_lowercase();
    if language == "c" || language == "posix" {
        String::new()
    } else {
        language
    }
}

#[tauri::command]
pub fn get_system_language() -> String {
    session_language(|name| std::env::var(name).ok())
}

#[cfg(test)]
mod tests {
    use super::session_language;

    fn with(pairs: &[(&str, &str)]) -> String {
        let pairs: Vec<(String, String)> = pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
        session_language(move |name| pairs.iter().find(|(k, _)| k == name).map(|(_, v)| v.clone()))
    }

    #[test]
    fn the_language_follows_the_order_of_gettext() {
        assert_eq!(with(&[("LANG", "en_US.UTF-8")]), "en");
        assert_eq!(with(&[("LANG", "en_US.UTF-8"), ("LC_MESSAGES", "es_ES.UTF-8")]), "es");
        assert_eq!(with(&[("LANG", "es_ES.UTF-8"), ("LC_ALL", "de_DE.UTF-8")]), "de");
        assert_eq!(with(&[("LANG", "es_ES.UTF-8"), ("LANGUAGE", "en_GB:en")]), "en");
        assert_eq!(with(&[("LANG", "C.UTF-8")]), "");
        assert_eq!(with(&[]), "");
    }
}
