// The page "Login and lock": the picture of the lock screen. soplos-lock adds
// `~/.config/soplos-sway/lock.css` to the style of Soplos when it exists, so this file only
// holds one rule. Removing it gives back the picture of Soplos.

use crate::colors_files;
use crate::textfile;
use crate::wallpapers_files::check_image;
use serde::Serialize;
use std::fs;
use std::path::Path;

#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct LockState {
    /// None: the picture of Soplos.
    pub picture: Option<String>,
}

pub fn parse(css: &str) -> Option<String> {
    let i = css.find("url(\"file://")? + "url(\"file://".len();
    let end = css[i..].find('"')?;
    Some(css[i..i + end].to_string())
}

pub fn render(path: &str) -> String {
    format!("/* Written by Soplos Sway Ricing. Delete this file to get the picture of Soplos back. */\nwindow {{ background-image: url(\"file://{path}\"); background-size: cover; background-position: center; }}\n")
}

pub fn read_state(file: &Path) -> LockState {
    LockState { picture: textfile::read(file).and_then(|c| parse(&c)) }
}

/// The file keeps the block of the accent color of the page "Colors", which is not this page's.
pub fn write(file: &Path, path: &str) -> Result<LockState, String> {
    check_image(path)?;
    let keep = textfile::read(file).and_then(|c| colors_files::block_of(&c)).unwrap_or_default();
    textfile::save(file, &format!("{}{keep}", render(path)))?;
    Ok(read_state(file))
}

/// Takes the picture away; the accent block, if there is one, stays.
pub fn reset(file: &Path) -> Result<LockState, String> {
    match textfile::read(file).and_then(|c| colors_files::block_of(&c)) {
        Some(block) => textfile::save(file, &block)?,
        None => if file.exists() { fs::remove_file(file).map_err(|e| format!("{}: {e}", file.display()))?; },
    }
    Ok(read_state(file))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn round_trip() {
        assert_eq!(parse(&render("/a b/c.png")).as_deref(), Some("/a b/c.png"));
        assert_eq!(parse("window {}"), None);
    }
    #[test] fn writes_and_resets() {
        let d = std::env::temp_dir().join(format!("swr-lock-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d); fs::create_dir_all(&d).unwrap();
        fs::write(d.join("a.png"), b"x").unwrap();
        let f = d.join("s/lock.css");
        let st = write(&f, d.join("a.png").to_str().unwrap()).unwrap();
        assert_eq!(st.picture.as_deref(), d.join("a.png").to_str());
        assert_eq!(reset(&f).unwrap().picture, None);
        assert!(write(&f, "/nope.png").is_err());
        // The accent block of the other page survives a new picture and the taking of it away.
        textfile::save(&f, &colors_files::with_block(&fs::read_to_string(&f).unwrap_or_default(), "#3a86ff")).unwrap();
        write(&f, d.join("a.png").to_str().unwrap()).unwrap();
        assert!(fs::read_to_string(&f).unwrap().contains("#window-box { border-color: #3a86ff; }"));
        assert_eq!(reset(&f).unwrap().picture, None);
        assert!(fs::read_to_string(&f).unwrap().contains("#window-box { border-color: #3a86ff; }"));
        let _ = fs::remove_dir_all(&d);
    }
}
