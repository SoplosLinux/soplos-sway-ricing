// The page "Shortcuts": the `bindsym` lines of `~/.config/sway/config`. Only the keys of a line
// are changed, never its flags or its command, so soplos-shortcuts (which reads the same file)
// keeps working. The lines inside a `mode { }` block are not listed.

use crate::textfile;
use serde::Serialize;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq)]
pub struct Bind {
    /// Index of the line in the file (from 0).
    pub line: usize,
    pub flags: Vec<String>,
    pub keys: String,
    pub command: String,
}

pub fn bind_lines(text: &str) -> Vec<Bind> {
    let mut depth = 0i32;
    let mut out = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let t = line.trim();
        if t.starts_with('#') { continue; }
        if depth == 0 {
            if let Some(rest) = t.strip_prefix("bindsym ") {
                let mut flags = Vec::new();
                let mut it = rest.split_whitespace().peekable();
                while let Some(w) = it.peek() { if w.starts_with("--") { flags.push(it.next().unwrap().to_string()); } else { break; } }
                if let Some(keys) = it.next() {
                    let command = it.collect::<Vec<_>>().join(" ");
                    if !command.is_empty() { out.push(Bind { line: i, flags, keys: keys.to_string(), command }); }
                }
            }
        }
        if t.ends_with('{') { depth += 1; }
        if t == "}" { depth -= 1; }
    }
    out
}

#[derive(Serialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Shortcut {
    pub line: usize,
    pub keys: String,
    pub command: String,
    /// The keys Soplos gives this command, when they are not the ones it has now.
    pub default_keys: Option<String>,
}

#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ShortcutState {
    pub shortcuts: Vec<Shortcut>,
    pub can_apply: bool,
}

const MODIFIERS: [&str; 7] = ["$mod", "mod4", "mod1", "shift", "ctrl", "control", "alt"];
fn is_mod(s: &str) -> bool { MODIFIERS.contains(&s.to_lowercase().as_str()) }

/// `$mod+Shift+q`: modifiers, then one key made of letters, digits or `_`.
pub fn valid_keys(keys: &str) -> bool {
    let parts: Vec<&str> = keys.split('+').collect();
    let Some((last, mods)) = parts.split_last() else { return false };
    if last.is_empty() || is_mod(last) || !last.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') { return false; }
    if !mods.iter().all(|m| is_mod(m)) { return false; }
    // Without a modifier only the keys that have no letter on them (Print, F5, the media keys).
    !mods.is_empty() || last.starts_with("XF86") || *last == "Print" || (last.starts_with('F') && last[1..].parse::<u8>().is_ok())
}

fn norm(keys: &str) -> String {
    let mut p: Vec<String> = keys.split('+').map(|s| s.to_lowercase().replace("mod4", "$mod").replace("control", "ctrl")).collect();
    let last = p.pop().unwrap_or_default();
    p.sort();
    p.push(last);
    p.join("+")
}

/// The variables of the file (`set $left h`), so the page shows the key and not its name. `$mod` stays
/// as it is: the page writes it as Super.
fn variables(text: &str) -> Vec<(String, String)> {
    text.lines()
        .filter_map(|l| {
            let w: Vec<&str> = l.split_whitespace().collect();
            (w.len() == 3 && w[0] == "set" && w[1].starts_with('$') && w[1] != "$mod").then(|| (w[1].to_string(), w[2].to_string()))
        })
        .collect()
}

fn resolve(keys: &str, vars: &[(String, String)]) -> String {
    keys.split('+').map(|k| vars.iter().find(|(n, _)| n == k).map_or(k.to_string(), |(_, v)| v.clone())).collect::<Vec<_>>().join("+")
}

pub fn list(text: &str, skel: &str) -> Vec<Shortcut> {
    let (vars, skel_vars) = (variables(text), variables(skel));
    let defaults: Vec<Bind> = bind_lines(skel).into_iter().map(|d| Bind { keys: resolve(&d.keys, &skel_vars), ..d }).collect();
    let binds: Vec<Bind> = bind_lines(text).into_iter().map(|b| Bind { keys: resolve(&b.keys, &vars), ..b }).collect();
    binds
        .iter()
        .map(|b| {
            // The keys Soplos gives this command. Nothing to restore when the shortcut has one of them;
            // else the first of them that no other shortcut of the command has now.
            let wanted: Vec<&Bind> = defaults.iter().filter(|d| d.command == b.command).collect();
            let has = wanted.iter().any(|d| norm(&d.keys) == norm(&b.keys));
            let d = if has {
                None
            } else {
                wanted.iter().find(|d| !binds.iter().any(|o| o.command == b.command && norm(&o.keys) == norm(&d.keys))).map(|d| d.keys.clone())
            };
            Shortcut { line: b.line, keys: b.keys.clone(), command: b.command.clone(), default_keys: d }
        })
        .collect()
}

pub fn change(text: &str, line: usize, keys: &str) -> Result<String, String> {
    if !valid_keys(keys) { return Err("those keys are not valid".into()); }
    let binds = bind_lines(text);
    let me = binds.iter().find(|b| b.line == line).ok_or_else(|| "that shortcut is not there any more".to_string())?;
    let vars = variables(text);
    if let Some(other) = binds.iter().find(|b| b.line != line && norm(&resolve(&b.keys, &vars)) == norm(keys) && b.flags.contains(&"--locked".to_string()) == me.flags.contains(&"--locked".to_string())) {
        return Err(format!("taken:{}", other.command));
    }
    let mut lines: Vec<String> = text.lines().map(|l| l.to_string()).collect();
    let old = &lines[line];
    let indent: String = old.chars().take_while(|c| c.is_whitespace()).collect();
    let flags = if me.flags.is_empty() { String::new() } else { format!("{} ", me.flags.join(" ")) };
    lines[line] = format!("{indent}bindsym {flags}{keys} {}", me.command);
    let mut r = lines.join("\n");
    r.push('\n');
    Ok(r)
}

pub struct Dirs {
    pub config: PathBuf,
    pub skel: PathBuf,
}

pub fn read_state(d: &Dirs, can_apply: bool) -> ShortcutState {
    let text = textfile::read(&d.config).or_else(|| textfile::read(&d.skel)).unwrap_or_default();
    let skel = textfile::read(&d.skel).unwrap_or_default();
    ShortcutState { shortcuts: list(&text, &skel), can_apply }
}

fn base(d: &Dirs) -> Result<String, String> {
    textfile::read(&d.config).or_else(|| textfile::read(&d.skel)).ok_or_else(|| "no Sway configuration found".into())
}

/// Whether the shortcut the page showed (its keys and its command) is still at that line. Another
/// program, such as Soplos Sway Settings, may have changed the file since the page read it.
fn still_there(text: &str, line: usize, (keys, command): (&str, &str)) -> bool {
    let vars = variables(text);
    bind_lines(text).iter().any(|b| b.line == line && b.command == command && resolve(&b.keys, &vars) == keys)
}

/// `shown` is the shortcut as the page has it: its keys and its command.
pub fn write(d: &Dirs, line: usize, shown: (&str, &str), keys: &str, can_apply: bool) -> Result<ShortcutState, String> {
    if !can_apply { return Err("not a session of Sway".into()); }
    let text = base(d)?;
    if !still_there(&text, line, shown) { return Err("moved".into()); }
    let new = change(&text, line, keys)?;
    textfile::save(&d.config, &new)?;
    Ok(read_state(d, can_apply))
}

/// The same for the count of workspaces (the page "Workspaces").
pub fn write_workspaces(d: &Dirs, n: u32, can_apply: bool) -> Result<String, String> {
    if !can_apply { return Err("not a session of Sway".into()); }
    let new = crate::workspaces_files::set_count(&base(d)?, n)?;
    textfile::save(&d.config, &new)?;
    Ok(new)
}

pub fn workspace_count(d: &Dirs) -> u32 {
    crate::workspaces_files::count(&textfile::read(&d.config).or_else(|| textfile::read(&d.skel)).unwrap_or_default())
}

#[allow(dead_code)]
fn _unused(_: &Path) {}

#[cfg(test)]
mod tests {
    use super::*;
    const S: &str = "set $mod Mod4\nbindsym $mod+Return exec term\nbindsym --locked XF86AudioMute exec mute\nmode \"resize\" {\n    bindsym h resize shrink width 10px\n}\nbindsym $mod+Shift+q kill\n# bindsym $mod+z nothing\n";
    #[test] fn lists_outside_modes_only() {
        let b = bind_lines(S);
        assert_eq!(b.len(), 3);
        assert_eq!(b[1].flags, vec!["--locked"]);
        assert_eq!(b[2].command, "kill");
    }
    #[test] fn keys_rules() {
        assert!(valid_keys("$mod+Shift+q") && valid_keys("$mod+Ctrl+0") && valid_keys("XF86AudioMute"));
        assert!(!valid_keys("q") && valid_keys("Print") && !valid_keys("$mod+") && !valid_keys("$mod+Shift") && !valid_keys("$mod+a b") && !valid_keys("x$mod+a;"));
    }
    #[test] fn changes_only_the_keys() {
        let r = change(S, 1, "$mod+t").unwrap();
        assert!(r.contains("bindsym $mod+t exec term\n") && r.contains("    bindsym h resize shrink width 10px"));
        let r = change(S, 2, "$mod+m").unwrap();
        assert!(r.contains("bindsym --locked $mod+m exec mute\n"));
    }
    #[test] fn refuses_a_taken_key() {
        let e = change(S, 1, "$mod+shift+Q").unwrap_err();
        assert_eq!(e, "taken:kill");
        assert!(change(S, 99, "$mod+t").is_err());
    }
    #[test] fn a_key_taken_through_a_variable_is_refused() {
        let t = "set $left h\nbindsym $mod+$left focus left\nbindsym $mod+t exec x\n";
        assert_eq!(change(t, 2, "$mod+h").unwrap_err(), "taken:focus left");
    }
    #[test] fn offers_the_default() {
        let l = list(&change(S, 1, "$mod+t").unwrap(), S);
        assert_eq!(l[0].default_keys.as_deref(), Some("$mod+Return"));
        assert_eq!(l[1].default_keys, None);
    }
    #[test] fn shows_the_keys_of_the_variables() {
        let t = "set $mod Mod4\nset $left h\nbindsym $mod+$left focus left\nbindsym $mod+Left focus left\n";
        let l = list(t, t);
        assert_eq!(l[0].keys, "$mod+h");
        assert_eq!((l[0].default_keys.clone(), l[1].default_keys.clone()), (None, None));
    }
    #[test] fn restores_to_the_key_nobody_has() {
        let skel = "set $left h\nbindsym $mod+$left focus left\nbindsym $mod+Left focus left\n";
        let mine = "set $left h\nbindsym $mod+x focus left\nbindsym $mod+Left focus left\n";
        let l = list(mine, skel);
        assert_eq!(l[0].default_keys.as_deref(), Some("$mod+h"));
        assert_eq!(l[1].default_keys, None);
    }
    #[test] fn writes_with_backup() {
        let d = std::env::temp_dir().join(format!("swr-keys-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d); std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("config"), S).unwrap();
        let dirs = Dirs { config: d.join("config"), skel: d.join("none") };
        write(&dirs, 1, ("$mod+Return", "exec term"), "$mod+t", true).unwrap();
        assert_eq!(std::fs::read_to_string(d.join("config.sway-ricing-bak")).unwrap(), S);
        assert!(write(&dirs, 1, ("$mod+t", "exec term"), "$mod+y", false).is_err());
        let _ = std::fs::remove_dir_all(&d);
    }
    #[test] fn a_file_changed_by_another_program_is_not_written() {
        let d = std::env::temp_dir().join(format!("swayricing-moved-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let dirs = Dirs { config: d.join("config"), skel: d.join("none") };
        // Two lines more at the top: the line of the terminal is now another shortcut's or nothing.
        let moved = format!("bindsym $mod+x exec other\nbindsym $mod+y exec another\n{S}");
        std::fs::write(&dirs.config, &moved).unwrap();
        assert_eq!(write(&dirs, 1, ("$mod+Return", "exec term"), "$mod+t", true).unwrap_err(), "moved");
        assert_eq!(std::fs::read_to_string(&dirs.config).unwrap(), moved);
        assert!(write(&dirs, 3, ("$mod+Return", "exec term"), "$mod+t", true).is_ok());
        assert!(std::fs::read_to_string(&dirs.config).unwrap().contains("bindsym $mod+t exec term\n"));
        let _ = std::fs::remove_dir_all(&d);
    }
}
