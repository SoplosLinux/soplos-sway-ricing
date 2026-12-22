// The settings of the Waybar bar that the page "Bar" changes, and how they are read from and
// written to its files. Nothing here touches the disk or the system: the functions take text and
// give text, so they can be tested alone (commands/bar.rs does the files and the signal).
// The file can hold one bar (an object) or several (a list): a top bar and a dock, for instance.
//
// What is written, and only what the user changed:
//   ~/.config/waybar/config      the keys position, height, margin-*, modules-left, modules-center,
//                                modules-right and the modules of the group group/stats
//   ~/.config/waybar/ricing.css  the style of the bar (a bar or islands), imported by style.css
// Everything else in those files stays as the user has it.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::BTreeSet;

/// The pieces of the bar that Soplos Sway brings, in the order they are offered.
pub const PIECES: [&str; 18] = [
    "wlr/taskbar", "custom/terminal", "custom/files", "custom/browser",
    "custom/logo", "sway/workspaces", "sway/scratchpad", "sway/window", "group/stats", "clock", "custom/power",
    "sway/mode", "sway/language", "bluetooth", "backlight", "temperature", "disk", "idle_inhibitor",
];
/// The modules that can go inside the group of the system (`group/stats`).
pub const SYSTEM_MODULES: [&str; 6] = ["pulseaudio", "tray", "network", "cpu", "memory", "battery"];
pub const GROUP: &str = "group/stats";
pub const HEIGHT_MIN: u32 = 24;
pub const HEIGHT_MAX: u32 = 56;
/// The thickest a bar at the left or the right can be (its width).
pub const WIDTH_MAX: u32 = 96;
pub const MARGIN_MAX: u32 = 24;
/// The name of the file of style the bar imports.
pub const STYLE_FILE: &str = "ricing.css";
/// The most bars the page handles.
pub const BARS_MAX: usize = 4;
/// The configuration of Soplos: where a piece that the user's file does not define comes from.
pub const SOPLOS_CONFIG: &str = include_str!("../resources/soplos/waybar/config");

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct BarSettings {
    /// The "name" of the bar: Waybar adds it as a class, so each bar can have its own style.
    #[serde(default)]
    pub name: String,
    /// The place of the bar in the file, None for a bar that is not there yet.
    #[serde(default)]
    pub origin: Option<usize>,
    /// "top", "bottom", "left" or "right".
    pub position: String,
    /// "bar": one bar; "islands": no bar, each block on its own.
    pub style: String,
    /// How thick the bar is: its height at the top or the bottom, its width at the left or the right.
    pub height: u32,
    /// The distance from the bar to the edges of the screen.
    pub margin: u32,
    pub left: Vec<String>,
    pub center: Vec<String>,
    pub right: Vec<String>,
    /// The modules inside `group/stats`, in order.
    pub system: Vec<String>,
}

/// The text of a configuration of Waybar as JSON: Waybar accepts comments and a comma after the
/// last item, so they are taken out first.
pub fn strip_jsonc(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    let (mut in_string, mut escaped) = (false, false);
    while let Some(c) = chars.next() {
        if in_string {
            out.push(c);
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == '"' {
                in_string = false;
            }
            continue;
        }
        match c {
            '"' => {
                in_string = true;
                out.push(c);
            }
            '/' if chars.peek() == Some(&'/') => {
                while let Some(&n) = chars.peek() {
                    if n == '\n' {
                        break;
                    }
                    chars.next();
                }
            }
            '/' if chars.peek() == Some(&'*') => {
                chars.next();
                let mut last = ' ';
                for n in chars.by_ref() {
                    if last == '*' && n == '/' {
                        break;
                    }
                    last = n;
                }
                out.push(' ');
            }
            '}' | ']' => {
                let trimmed = out.trim_end().len();
                out.truncate(trimmed);
                if out.ends_with(',') {
                    out.pop();
                }
                out.push(c);
            }
            _ => out.push(c),
        }
    }
    out
}

/// The bars of the configuration: the object of the file, or each object of its list.
pub fn parse_bars(text: &str) -> Result<Vec<Map<String, Value>>, String> {
    let not_a_bar = || "the configuration of Waybar is not an object".to_string();
    match serde_json::from_str::<Value>(&strip_jsonc(text)) {
        Ok(Value::Object(map)) => Ok(vec![map]),
        Ok(Value::Array(list)) if !list.is_empty() => list.into_iter().map(|v| match v {
            Value::Object(map) => Ok(map),
            _ => Err(not_a_bar()),
        }).collect(),
        Ok(_) => Err(not_a_bar()),
        Err(e) => Err(format!("the configuration of Waybar cannot be read: {e}")),
    }
}

fn strings(value: Option<&Value>) -> Vec<String> {
    value.and_then(Value::as_array).map(|a| a.iter().filter_map(|v| v.as_str().map(String::from)).collect()).unwrap_or_default()
}

fn number(value: Option<&Value>) -> Option<u32> {
    value.and_then(Value::as_u64).map(|n| n.min(u32::MAX as u64) as u32)
}

/// Whether a bar at this edge is a column: Waybar then takes its thickness from `width`.
pub fn is_vertical(position: &str) -> bool {
    position == "left" || position == "right"
}

fn opposite(position: &str) -> &'static str {
    match position {
        "top" => "bottom",
        "bottom" => "top",
        "left" => "right",
        _ => "left",
    }
}

/// The style the file `ricing.css` says the bar `name` has, "bar" when there is none. Its first
/// line is `(style: islands)` for a single bar, or `(islands: a, b)` for several.
pub fn style_of(css: Option<&str>, name: &str) -> &'static str {
    let Some(first) = css.and_then(|c| c.lines().next()) else { return "bar" };
    let listed = first.split_once("(islands:").and_then(|(_, r)| r.split_once(')')).map_or(false, |(l, _)| l.split(',').any(|n| n.trim() == name && !name.is_empty()));
    if listed || first.contains("style: islands") { "islands" } else { "bar" }
}

/// The settings of every bar of the file.
pub fn read_all(bars: &[Map<String, Value>], css: Option<&str>) -> Vec<BarSettings> {
    bars.iter().enumerate().map(|(i, b)| BarSettings { origin: Some(i), ..read_settings(b, css) }).collect()
}

pub fn read_settings(config: &Map<String, Value>, css: Option<&str>) -> BarSettings {
    let position = match config.get("position").and_then(Value::as_str) {
        Some("bottom") => "bottom",
        Some("left") => "left",
        Some("right") => "right",
        _ => "top",
    };
    let edge = format!("margin-{position}");
    let (thickness, fallback) = if is_vertical(position) { ("width", 44) } else { ("height", 30) };
    let name = config.get("name").and_then(Value::as_str).unwrap_or_default().to_string();
    BarSettings {
        style: style_of(css, &name).into(),
        name,
        origin: None,
        position: position.into(),
        height: number(config.get(thickness)).unwrap_or(fallback),
        margin: number(config.get(edge.as_str())).unwrap_or(0),
        left: strings(config.get("modules-left")),
        center: strings(config.get("modules-center")),
        right: strings(config.get("modules-right")),
        system: strings(config.get(GROUP).and_then(|g| g.get("modules"))),
    }
}

fn plain_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && !id.contains("..")
        && !id.starts_with(['/', '.'])
        && id.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '/' | '_' | '-' | '.' | '#'))
}

/// What the page can ask for: the values in their range and no piece twice. A piece the user
/// added by hand to their file (any name) is accepted, as long as it is a plain name.
pub fn validate(s: &BarSettings) -> Result<(), String> {
    if !["top", "bottom", "left", "right"].contains(&s.position.as_str()) {
        return Err("the position is top, bottom, left or right".into());
    }
    if s.style != "bar" && s.style != "islands" {
        return Err("the style is bar or islands".into());
    }
    let max = if is_vertical(&s.position) { WIDTH_MAX } else { HEIGHT_MAX };
    if !(HEIGHT_MIN..=max).contains(&s.height) {
        return Err(format!("the thickness is from {HEIGHT_MIN} to {max}"));
    }
    if s.margin > MARGIN_MAX {
        return Err(format!("the margin is from 0 to {MARGIN_MAX}"));
    }
    let mut seen = BTreeSet::new();
    for id in s.left.iter().chain(&s.center).chain(&s.right) {
        if !plain_id(id) {
            return Err(format!("{id:?} is not a name of a piece"));
        }
        if !seen.insert(id.as_str()) {
            return Err(format!("{id} is in the bar twice"));
        }
    }
    let mut system = BTreeSet::new();
    for id in &s.system {
        if !plain_id(id) || id == GROUP {
            return Err(format!("{id:?} is not a module of the system"));
        }
        if !system.insert(id.as_str()) {
            return Err(format!("{id} is in the group of the system twice"));
        }
    }
    Ok(())
}

/// How Waybar draws the pieces that need a format of their own. Without one it writes its English
/// words (`activated`, `on`, `off`); with these it shows an icon (Font Awesome, as the rest of the
/// bar) and nothing that needs a language. The tooltips are off for the same reason.
pub fn default_module(id: &str) -> Option<Value> {
    use serde_json::json;
    let launcher = |icon: &str, command: &str| json!({ "format": icon, "on-click": command, "tooltip": false });
    Some(match id {
        "wlr/taskbar" => json!({ "format": "{icon}", "icon-size": 24, "on-click": "activate", "on-click-middle": "close", "tooltip-format": "{title}" }),
        "custom/terminal" => launcher("\u{f120}", "/usr/bin/soplos-terminal"),
        "custom/files" => launcher("\u{f07b}", "thunar"),
        "custom/browser" => launcher("\u{f0ac}", "firefox"),
        "idle_inhibitor" => json!({ "format": "{icon}", "format-icons": { "activated": "\u{f06e}", "deactivated": "\u{f070}" }, "tooltip": false }),
        "bluetooth" => json!({ "format": "\u{f293}", "format-disabled": "\u{f294}", "format-off": "\u{f294}", "format-connected": "\u{f293} {num_connections}", "tooltip": false }),
        "backlight" => json!({ "format": "\u{f185} {percent}%", "tooltip": false }),
        "temperature" => json!({ "format": "\u{f2c9} {temperatureC}\u{b0}C", "critical-threshold": 80, "tooltip": false }),
        "disk" => json!({ "format": "\u{f0a0} {percentage_used}%", "tooltip": false }),
        "sway/language" => json!({ "format": "\u{f11c} {short}", "tooltip": false }),
        _ => return None,
    })
}

fn list(items: &[String]) -> Value {
    Value::Array(items.iter().map(|i| Value::String(i.clone())).collect())
}

/// Puts the settings in the configuration, changing only what is different from `current`
/// (what the file says now). Whatever else the file has is left as it is.
pub fn apply(config: &mut Map<String, Value>, current: &BarSettings, wanted: &BarSettings) -> Result<(), String> {
    validate(wanted)?;
    let (vertical, was_vertical) = (is_vertical(&wanted.position), is_vertical(&current.position));
    if wanted.height != current.height || vertical != was_vertical {
        // A column has a width and takes its length from the screen; a row has a height.
        let (key, other) = if vertical { ("width", "height") } else { ("height", "width") };
        config.shift_remove(other);
        config.insert(key.into(), Value::from(wanted.height));
    }
    if wanted.position != current.position {
        config.insert("position".into(), Value::String(wanted.position.clone()));
    }
    if vertical != was_vertical {
        // The distances of the old way of lying down mean something else now: all four start again.
        for side in ["top", "bottom", "left", "right"] {
            config.shift_remove(format!("margin-{side}").as_str());
        }
        for side in ["top", "bottom", "left", "right"] {
            config.insert(format!("margin-{side}"), Value::from(wanted.margin));
        }
        config.shift_remove(format!("margin-{}", opposite(&wanted.position)).as_str());
    } else if wanted.position != current.position || wanted.margin != current.margin {
        // The distance goes to the edge the bar is on; the opposite one has none.
        let edge = format!("margin-{}", wanted.position);
        config.shift_remove(format!("margin-{}", opposite(&wanted.position)).as_str());
        config.insert(edge, Value::from(wanted.margin));
        if wanted.margin != current.margin {
            let along = if vertical { ["margin-top", "margin-bottom"] } else { ["margin-left", "margin-right"] };
            for key in along {
                config.insert(key.into(), Value::from(wanted.margin));
            }
        }
    }
    for (key, now, then) in [
        ("modules-left", &wanted.left, &current.left),
        ("modules-center", &wanted.center, &current.center),
        ("modules-right", &wanted.right, &current.right),
    ] {
        if now != then {
            config.insert(key.into(), list(now));
        }
    }
    // A piece of the page that the file has no settings for gets the ones that draw an icon.
    let soplos = parse_bars(SOPLOS_CONFIG)?.remove(0);
    for id in wanted.left.iter().chain(&wanted.center).chain(&wanted.right) {
        if !config.contains_key(id) {
            if let Some(module) = default_module(id).or_else(|| soplos.get(id).cloned()) {
                config.insert(id.clone(), module);
            }
            // The modules of the group of the system need their settings too.
            if id == GROUP {
                for module in &wanted.system {
                    if let (false, Some(v)) = (config.contains_key(module), soplos.get(module)) {
                        config.insert(module.clone(), v.clone());
                    }
                }
            }
        }
    }
    let orientation = if vertical { "vertical" } else { "horizontal" };
    if wanted.system != current.system {
        let group = config.entry(GROUP.to_string()).or_insert_with(|| Value::Object(Map::new()));
        if let Value::Object(group) = group {
            group.entry("orientation".to_string()).or_insert_with(|| Value::String(orientation.into()));
            group.insert("modules".into(), list(&wanted.system));
        }
    }
    if vertical != was_vertical {
        // The blocks of the system lie the way the bar does.
        if let Some(Value::Object(group)) = config.get_mut(GROUP) {
            group.insert("orientation".into(), Value::String(orientation.into()));
        }
    }
    Ok(())
}

/// The bars the page asks for, from the ones of the file. A bar keeps what its object has; a new
/// one starts from the first bar (so the modules are set as the user has them). With several bars
/// each gets a name of its own, to be styled apart. Gives the new objects and the final settings.
pub fn apply_all(
    bars: &[Map<String, Value>],
    css: Option<&str>,
    wanted: &[BarSettings],
) -> Result<(Vec<Map<String, Value>>, Vec<BarSettings>), String> {
    if wanted.is_empty() || wanted.len() > BARS_MAX {
        return Err(format!("from 1 to {BARS_MAX} bars"));
    }
    let mut used = BTreeSet::new();
    for w in wanted {
        validate(w)?;
        if let Some(i) = w.origin {
            if i >= bars.len() || !used.insert(i) {
                return Err("the bars changed on disk: open the page again".into());
            }
        }
    }
    let mut names: BTreeSet<String> = wanted.iter().filter(|w| w.origin.is_some()).map(|w| w.name.clone()).collect();
    let (mut out, mut settings) = (Vec::new(), Vec::new());
    for w in wanted {
        let mut w = w.clone();
        let mut config = bars[w.origin.unwrap_or(0)].clone();
        let mut current = read_settings(&config, css);
        if w.origin.is_none() {
            // Nothing of the bar it starts from is taken as already set.
            config.shift_remove("name");
            current = BarSettings { name: String::new(), origin: None, position: String::new(), style: w.style.clone(), height: 0, margin: u32::MAX, left: vec!["\0".into()], center: vec!["\0".into()], right: vec!["\0".into()], system: current.system };
        }
        if wanted.len() > 1 && (w.origin.is_none() || w.name.is_empty()) {
            let base: String = w.name.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-').collect();
            let base = if base.starts_with(|c: char| c.is_ascii_alphabetic()) { base } else { "panel".into() };
            let mut name = base.clone();
            let mut n = 2;
            while !names.insert(name.clone()) {
                name = format!("{base}-{n}");
                n += 1;
            }
            config.insert("name".into(), Value::String(name.clone()));
            w.name = name;
        }
        apply(&mut config, &current, &w)?;
        out.push(config);
        settings.push(w);
    }
    Ok((out, settings))
}

/// The configuration as text, with the indent of four spaces the Soplos file has: an object for
/// one bar, a list for several.
pub fn to_text(bars: &[Map<String, Value>]) -> Result<String, String> {
    let mut out = Vec::new();
    let formatter = serde_json::ser::PrettyFormatter::with_indent(b"    ");
    let mut serializer = serde_json::Serializer::with_formatter(&mut out, formatter);
    let value = match bars {
        [one] => Value::Object(one.clone()),
        _ => Value::Array(bars.iter().cloned().map(Value::Object).collect()),
    };
    value.serialize(&mut serializer).map_err(|e| e.to_string())?;
    let mut text = String::from_utf8(out).map_err(|e| e.to_string())?;
    text.push('\n');
    Ok(text)
}

/// The workspaces the bar always shows, empty or not: 1..=n, in the module `sway/workspaces`.
/// Returns whether something changed. A configuration without that module is left alone.
pub fn set_persistent_workspaces(config: &mut Map<String, Value>, n: u32) -> bool {
    let Some(Value::Object(module)) = config.get_mut("sway/workspaces") else { return false };
    let mut wanted = Map::new();
    for k in 1..=n { wanted.insert(k.to_string(), Value::Array(Vec::new())); }
    let wanted = Value::Object(wanted);
    if module.get("persistent-workspaces") == Some(&wanted) { return false; }
    module.insert("persistent-workspaces".into(), wanted);
    true
}

/// How many workspaces the bars always show (the highest number), None when they say nothing.
pub fn persistent_workspaces(bars: &[Map<String, Value>]) -> Option<u32> {
    bars.iter()
        .filter_map(|b| b.get("sway/workspaces")?.get("persistent-workspaces")?.as_object())
        .flat_map(|m| m.keys().filter_map(|k| k.parse::<u32>().ok()))
        .max()
}

/// The file of style for the bars. "bar" says nothing: the bar is the one of `style.css`.
/// "islands" takes the background of the bar away and gives a block of its own to what had none.
/// With several bars each rule names its bar. The pieces of a dock have no style in `style.css`,
/// so it goes here.
pub fn style_css(bars: &[BarSettings]) -> String {
    const ISLANDS: [&str; 9] = ["#custom-logo", "#workspaces", "#mode", "#language", "#bluetooth", "#backlight", "#temperature", "#disk", "#idle_inhibitor"];
    const DOCK: [(&str, &str); 4] = [("wlr/taskbar", "#taskbar"), ("custom/terminal", "#custom-terminal"), ("custom/files", "#custom-files"), ("custom/browser", "#custom-browser")];
    // The launchers show the icon of the icon theme (the same words every theme has), not a glyph.
    const ICONS: [(&str, &str); 3] = [("#custom-terminal", "utilities-terminal"), ("#custom-files", "system-file-manager"), ("#custom-browser", "web-browser")];
    let single = bars.len() == 1;
    let islands: Vec<&BarSettings> = bars.iter().filter(|b| b.style == "islands").collect();
    let mark = match (single, islands.is_empty()) {
        (true, false) => "style: islands".to_string(),
        (_, true) => "style: bar".to_string(),
        (false, false) => format!("islands: {}", islands.iter().map(|b| b.name.as_str()).collect::<Vec<_>>().join(", ")),
    };
    let mut css = format!("/* Written by Soplos Sway Ricing ({mark}). Delete this file to go back. */\n");
    let used: Vec<&str> = DOCK.iter().filter(|(id, _)| bars.iter().any(|b| b.left.iter().chain(&b.center).chain(&b.right).any(|p| p == id))).map(|(_, sel)| *sel).collect();
    let scope_of = |b: &BarSettings| if single || b.name.is_empty() { String::new() } else { format!(".{}", b.name) };
    if !used.is_empty() {
        css.push_str(&format!("{} {{ background-color: #2a2a2a; color: #e8e8e8; border-radius: 10px; margin: 4px 2px; padding: 0 12px; }}\n", used.join(", ")));
        css.push_str("#taskbar button { padding: 0 4px; border-radius: 8px; }\n#taskbar button.active { background: @orange; }\n");
        // The size of the launchers comes from the thickness of their own panel: every one is a
        // square of the same side (the panel less the space around it), so no piece is narrower
        // than another, and in a column they fill the width instead of hugging one side.
        for b in bars {
            let scope = scope_of(b);
            let has = |id: &str| b.left.iter().chain(&b.center).chain(&b.right).any(|p| p == id);
            let side = b.height.saturating_sub(8);
            let column = is_vertical(&b.position);
            let launchers: Vec<String> = DOCK
                .iter()
                .filter(|(id, _)| *id != "wlr/taskbar" && has(id))
                .map(|(_, sel)| format!("window#waybar{scope} {sel}"))
                .collect();
            if !launchers.is_empty() {
                let (margin, min_height) = if column { ("2px 4px", format!(" min-height: {side}px;")) } else { ("4px 2px", String::new()) };
                // The glyph the module still writes is made invisible: the icon is the background.
                let icon = side.saturating_sub(12).clamp(16, 48);
                css.push_str(&format!(
                    "{} {{ margin: {margin}; padding: 0; min-width: {side}px;{min_height} color: transparent; background-repeat: no-repeat; background-position: center; background-size: {icon}px {icon}px; }}\n",
                    launchers.join(", ")
                ));
                for (sel, name) in ICONS {
                    if launchers.iter().any(|l| l.ends_with(sel)) {
                        css.push_str(&format!("window#waybar{scope} {sel} {{ background-image: -gtk-icontheme(\"{name}\"); }}\n"));
                    }
                }
            }
            if has("wlr/taskbar") {
                if column {
                    css.push_str(&format!("window#waybar{scope} #taskbar {{ margin: 2px 4px; padding: 6px 0; min-width: {side}px; }}\n"));
                    css.push_str(&format!("window#waybar{scope} #taskbar button {{ padding: 4px 0; }}\n"));
                } else {
                    css.push_str(&format!("window#waybar{scope} #taskbar {{ padding: 0 6px; }}\n"));
                }
            }
        }
    }
    for b in islands {
        let scope = scope_of(b);
        css.push_str(&format!("window#waybar{scope} {{ background: transparent; }}\n"));
        let blocks: Vec<String> = ISLANDS.iter().map(|i| if scope.is_empty() { i.to_string() } else { format!("window#waybar{scope} {i}") }).collect();
        let (margin, padding) = if is_vertical(&b.position) { ("4px 5px", "8px 0") } else { ("5px 4px", "0 8px") };
        css.push_str(&format!("{} {{ background-color: #2a2a2a; border-radius: 10px; margin: {margin}; padding: {padding}; }}\n", blocks.join(", ")));
    }
    css
}

/// `style.css` with the line that imports the file of style, or None when it has it already.
pub fn with_import(style_css: &str) -> Option<String> {
    if style_css.contains(STYLE_FILE) {
        return None;
    }
    let mut text = style_css.to_string();
    if !text.is_empty() && !text.ends_with('\n') {
        text.push('\n');
    }
    text.push_str(&format!("\n/* Soplos Sway Ricing: its style goes last, so it wins. */\n@import \"{STYLE_FILE}\";\n"));
    Some(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SOPLOS: &str = SOPLOS_CONFIG;

    fn parse(text: &str) -> Result<Map<String, Value>, String> {
        parse_bars(text).map(|mut b| b.remove(0))
    }

    fn soplos() -> (Map<String, Value>, BarSettings) {
        let config = parse(SOPLOS).unwrap();
        let settings = read_settings(&config, None);
        (config, settings)
    }

    fn ids(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn the_bar_of_soplos_is_read() {
        let (_, s) = soplos();
        assert_eq!((s.position.as_str(), s.style.as_str(), s.height, s.margin), ("bottom", "bar", 36, 6));
        assert_eq!(s.left, ids(&["custom/logo", "sway/workspaces", "sway/scratchpad", "sway/window"]));
        assert!(s.center.is_empty());
        assert_eq!(s.right, ids(&["group/stats", "clock", "custom/power"]));
        assert_eq!(s.system, ids(&["pulseaudio", "tray", "cpu", "memory", "battery"]));
        assert!(validate(&s).is_ok());
        for piece in s.left.iter().chain(&s.right) {
            assert!(PIECES.contains(&piece.as_str()), "{piece}");
        }
    }

    #[test]
    fn the_bar_shows_as_many_workspaces_as_there_are() {
        let (mut config, _) = soplos();
        assert!(set_persistent_workspaces(&mut config, 10));
        assert_eq!(config["sway/workspaces"]["persistent-workspaces"].as_object().unwrap().len(), 10);
        assert!(!set_persistent_workspaces(&mut config, 10));
        assert!(set_persistent_workspaces(&mut config, 2));
        assert_eq!(config["sway/workspaces"]["persistent-workspaces"].as_object().unwrap().len(), 2);
        assert_eq!(config["sway/workspaces"]["format"], "{name}");
        let mut none = Map::new();
        assert!(!set_persistent_workspaces(&mut none, 3));
    }

    #[test]
    fn new_pieces_get_a_format_with_an_icon() {
        let (mut config, s) = soplos();
        let mut w = s.clone();
        w.center.push("idle_inhibitor".into());
        w.right.push("bluetooth".into());
        apply(&mut config, &s, &w).unwrap();
        assert_eq!(config["idle_inhibitor"]["format"], "{icon}");
        assert_eq!(config["idle_inhibitor"]["tooltip"], false);
        assert!(config.contains_key("bluetooth"));
        // What the user already has for a piece is not replaced.
        let mut own = config.clone();
        own.insert("disk".into(), serde_json::json!({ "format": "mine" }));
        let mut w2 = read_settings(&own, None);
        w2.left.push("disk".into());
        let before = read_settings(&own, None);
        apply(&mut own, &before, &w2).unwrap();
        assert_eq!(own["disk"]["format"], "mine");
    }

    #[test]
    fn nothing_changes_when_nothing_is_asked() {
        let (mut config, s) = soplos();
        let before = config.clone();
        apply(&mut config, &s, &s.clone()).unwrap();
        assert_eq!(config, before);
    }

    #[test]
    fn only_what_changed_is_written() {
        let (mut config, s) = soplos();
        let mut wanted = s.clone();
        wanted.height = 44;
        wanted.right = ids(&["clock", "group/stats", "custom/power"]);
        apply(&mut config, &s, &wanted).unwrap();
        assert_eq!(config["height"], 44);
        assert_eq!(strings(config.get("modules-right")), wanted.right);
        // The margins on the sides were not asked for: they stay as the file has them.
        assert_eq!(config["margin-left"], 10);
        assert_eq!(config["margin-bottom"], 6);
        // The keys stay where they were.
        let keys: Vec<&String> = config.keys().collect();
        assert_eq!(keys[0], "layer");
    }

    #[test]
    fn the_bar_goes_to_the_top_with_its_distance() {
        let (mut config, s) = soplos();
        let mut wanted = s.clone();
        wanted.position = "top".into();
        apply(&mut config, &s, &wanted).unwrap();
        assert_eq!(config["position"], "top");
        assert_eq!(config["margin-top"], 6);
        assert!(!config.contains_key("margin-bottom"));
        assert_eq!(config["margin-left"], 10);
        let again = read_settings(&config, None);
        assert_eq!((again.position.as_str(), again.margin), ("top", 6));
    }

    #[test]
    fn a_bar_at_the_left_has_a_width_and_its_distance_on_that_side() {
        let (mut config, s) = soplos();
        let mut wanted = s.clone();
        wanted.position = "left".into();
        wanted.height = 48;
        apply(&mut config, &s, &wanted).unwrap();
        assert_eq!(config["position"], "left");
        assert_eq!(config["width"], 48);
        assert!(!config.contains_key("height"), "a column takes its length from the screen");
        assert_eq!(config["margin-left"], 6);
        assert_eq!((config["margin-top"].clone(), config["margin-bottom"].clone()), (6.into(), 6.into()));
        assert!(!config.contains_key("margin-right"));
        assert_eq!(config[GROUP]["orientation"], "vertical");
        let again = read_settings(&config, None);
        assert_eq!((again.position.as_str(), again.height, again.margin), ("left", 48, 6));
        // And back to the bottom: a height again, the blocks lie down, no width.
        let back = BarSettings { position: "bottom".into(), height: 36, ..again.clone() };
        apply(&mut config, &again, &back).unwrap();
        assert_eq!((config["position"].clone(), config["height"].clone()), ("bottom".into(), 36.into()));
        assert!(!config.contains_key("width") && !config.contains_key("margin-top"));
        assert_eq!((config["margin-bottom"].clone(), config["margin-left"].clone(), config["margin-right"].clone()), (6.into(), 6.into(), 6.into()));
        assert_eq!(config[GROUP]["orientation"], "horizontal");
    }

    #[test]
    fn a_column_may_be_wider_than_a_row_is_high() {
        let (_, s) = soplos();
        let wide = BarSettings { position: "right".into(), height: 90, ..s.clone() };
        assert!(validate(&wide).is_ok());
        assert!(validate(&BarSettings { height: 90, ..s }).is_err());
    }

    #[test]
    fn a_dock_at_the_left_is_styled_as_a_column() {
        let (config, mut first) = soplos();
        first.origin = Some(0);
        first.position = "top".into();
        first.style = "islands".into();
        let side = BarSettings { position: "left".into(), height: 56, ..dock() };
        let (bars, settings) = apply_all(&[config], None, &[first, side]).unwrap();
        assert_eq!((bars[1]["position"].clone(), bars[1]["width"].clone()), ("left".into(), 56.into()));
        assert!(!bars[1].contains_key("height"));
        let css = style_css(&settings);
        // 56 px of width, 4 px of space on each side: launchers are squares of 48 px.
        assert!(css.contains("window#waybar.dock #custom-terminal") && css.contains("min-width: 48px; min-height: 48px; color: transparent;"), "{css}");
        assert!(css.contains("background-size: 36px 36px;"), "the icon is the square less 12 px: {css}");
        assert!(css.contains("window#waybar.dock #custom-terminal { background-image: -gtk-icontheme(\"utilities-terminal\"); }"));
        assert!(!css.contains("-gtk-icontheme(\"web-browser\")"), "only the launchers the dock has");
        assert!(css.contains("window#waybar.dock #taskbar { margin: 2px 4px; padding: 6px 0; min-width: 48px; }"));
        assert!(css.contains("padding: 8px 0") && css.contains("padding: 0 8px"), "the top bar keeps its rows: {css}");
        let read = read_all(&parse_bars(&to_text(&bars).unwrap()).unwrap(), Some(&css));
        assert_eq!((read[1].position.as_str(), read[1].height), ("left", 56));
    }

    #[test]
    fn a_new_distance_goes_to_the_three_sides() {
        let (mut config, s) = soplos();
        let mut wanted = s.clone();
        wanted.margin = 12;
        apply(&mut config, &s, &wanted).unwrap();
        assert_eq!((config["margin-bottom"].clone(), config["margin-left"].clone(), config["margin-right"].clone()), (12.into(), 12.into(), 12.into()));
    }

    #[test]
    fn the_pieces_of_the_system_group_are_changed_in_its_group() {
        let (mut config, s) = soplos();
        let mut wanted = s.clone();
        wanted.system = ids(&["pulseaudio", "network", "tray"]);
        apply(&mut config, &s, &wanted).unwrap();
        assert_eq!(strings(config[GROUP].get("modules")), wanted.system);
        assert_eq!(config[GROUP]["orientation"], "horizontal");
        assert!(config.contains_key("pulseaudio"), "the settings of a module stay");
    }

    #[test]
    fn what_is_not_valid_is_refused() {
        let (_, s) = soplos();
        let mut bad = Vec::new();
        for change in [
            |s: &mut BarSettings| s.position = "middle".into(),
            |s: &mut BarSettings| { s.position = "left".into(); s.height = 200 },
            |s: &mut BarSettings| s.style = "wild".into(),
            |s: &mut BarSettings| s.height = 5,
            |s: &mut BarSettings| s.height = 500,
            |s: &mut BarSettings| s.margin = 99,
            |s: &mut BarSettings| s.left.push("clock".into()),
            |s: &mut BarSettings| s.center = vec!["a b".into()],
            |s: &mut BarSettings| s.center = vec!["../x".into()],
            |s: &mut BarSettings| s.system = vec!["cpu".into(), "cpu".into()],
            |s: &mut BarSettings| s.system = vec![GROUP.into()],
        ] {
            let mut t = s.clone();
            change(&mut t);
            bad.push(validate(&t).is_err());
        }
        assert!(bad.iter().all(|b| *b), "{bad:?}");
    }

    #[test]
    fn comments_and_a_last_comma_are_accepted() {
        let text = "// the bar\n{\n  \"position\": \"top\", /* up */\n  \"height\": 30,\n  \"modules-left\": [\"clock\",],\n  \"x\": \"a // not a comment\",\n}\n";
        let config = parse(text).unwrap();
        assert_eq!(config["position"], "top");
        assert_eq!(strings(config.get("modules-left")), ids(&["clock"]));
        assert_eq!(config["x"], "a // not a comment");
    }

    #[test]
    fn a_file_that_is_not_bars_is_refused() {
        assert_eq!(parse_bars("[{\"position\":\"top\"},{\"position\":\"bottom\"}]").unwrap().len(), 2);
        assert!(parse_bars("not json").is_err());
        assert!(parse_bars("[]").is_err());
        assert!(parse_bars("[1]").is_err());
        assert!(parse_bars("").is_err());
    }

    fn dock() -> BarSettings {
        BarSettings { name: "dock".into(), origin: None, position: "bottom".into(), style: "islands".into(), height: 44, margin: 6, left: vec![], center: ids(&["custom/terminal", "wlr/taskbar"]), right: vec![], system: vec![] }
    }

    #[test]
    fn a_top_bar_and_a_dock() {
        let (config, mut first) = soplos();
        first.origin = Some(0);
        first.position = "top".into();
        let (bars, settings) = apply_all(&[config], None, &[first, dock()]).unwrap();
        assert_eq!((bars[0]["name"].as_str(), bars[1]["name"].as_str()), (Some("panel"), Some("dock")));
        assert_eq!(bars[1]["position"], "bottom");
        assert_eq!(bars[1]["height"], 44);
        assert!(bars[1]["modules-left"].as_array().unwrap().is_empty());
        assert_eq!(bars[1]["wlr/taskbar"]["on-click"], "activate");
        assert_eq!(bars[1]["custom/terminal"]["on-click"], "/usr/bin/soplos-terminal");
        // Written as a list and read back with each style.
        let css = style_css(&settings);
        assert!(css.contains("window#waybar.dock { background: transparent; }") && css.contains("#taskbar"));
        assert!(!css.contains("window#waybar.panel"));
        let again = parse_bars(&to_text(&bars).unwrap()).unwrap();
        let read = read_all(&again, Some(&css));
        assert_eq!((read[0].style.as_str(), read[1].style.as_str()), ("bar", "islands"));
        // Taking the first away leaves the dock, as one object.
        let (one, _) = apply_all(&again, Some(&css), &read[1..]).unwrap();
        assert_eq!(one.len(), 1);
        assert!(to_text(&one).unwrap().starts_with('{'));
        // Asked again, nothing changes.
        assert_eq!(apply_all(&again, Some(&css), &read).unwrap().0, again);
    }

    #[test]
    fn bars_that_cannot_be_are_refused() {
        let (config, first) = soplos();
        let bars = [config];
        assert!(apply_all(&bars, None, &[]).is_err());
        assert!(apply_all(&bars, None, &[BarSettings { origin: Some(3), ..first.clone() }]).is_err());
        let twice = BarSettings { origin: Some(0), ..first };
        assert!(apply_all(&bars, None, &[twice.clone(), twice]).is_err());
    }

    #[test]
    fn the_workspaces_of_the_bar_are_counted() {
        let (config, _) = soplos();
        assert_eq!(persistent_workspaces(&[config]), Some(5));
        assert_eq!(persistent_workspaces(&[Map::new()]), None);
    }

    #[test]
    fn a_piece_the_user_added_by_hand_is_kept() {
        let mut config = parse("{\"modules-left\":[\"custom/mine\",\"clock\"]}").unwrap();
        let s = read_settings(&config, None);
        let mut wanted = s.clone();
        wanted.left.reverse();
        apply(&mut config, &s, &wanted).unwrap();
        assert_eq!(strings(config.get("modules-left")), ids(&["clock", "custom/mine"]));
    }

    #[test]
    fn the_style_is_written_and_read() {
        let (config, first) = soplos();
        let islands = BarSettings { style: "islands".into(), ..first.clone() };
        assert_eq!(style_of(None, ""), "bar");
        assert_eq!(style_of(Some(&style_css(std::slice::from_ref(&first))), ""), "bar");
        let css = style_css(&[islands]);
        assert_eq!(style_of(Some(&css), ""), "islands");
        assert!(css.contains("window#waybar { background: transparent; }"));
        assert_eq!(read_settings(&config, Some(&css)).style, "islands");
    }

    #[test]
    fn the_import_is_added_once() {
        let css = include_str!("../resources/soplos/waybar/style.css");
        let with = with_import(css).unwrap();
        assert!(with.starts_with(css));
        assert!(with.trim_end().ends_with("@import \"ricing.css\";"));
        assert!(with_import(&with).is_none());
        assert_eq!(with_import("").unwrap().matches("@import").count(), 1);
    }

    #[test]
    fn the_text_has_four_spaces_and_reads_back() {
        let (config, _) = soplos();
        let text = to_text(std::slice::from_ref(&config)).unwrap();
        assert!(text.contains("\n    \"layer\": \"bottom\""));
        assert!(text.ends_with("}\n"));
        assert_eq!(parse(&text).unwrap(), config);
    }
}
