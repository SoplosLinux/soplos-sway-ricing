// Small helpers every page that edits a text file shares. Std only.

use std::fs;
use std::path::Path;

pub const BACKUP: &str = "sway-ricing-bak";

pub fn read(path: &Path) -> Option<String> {
    fs::read_to_string(path).ok()
}

/// A file is written whole or not at all (a temporary file, then a rename).
pub fn write_atomic(path: &Path, text: &str) -> Result<(), String> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("file");
    let tmp = path.with_file_name(format!(".{name}.tmp"));
    fs::write(&tmp, text).map_err(|e| format!("{}: {e}", tmp.display()))?;
    fs::rename(&tmp, path).map_err(|e| {
        let _ = fs::remove_file(&tmp);
        format!("{}: {e}", path.display())
    })
}

/// The first time a file is changed, the one that was there is kept next to it as
/// `<name>.sway-ricing-bak`. That copy is never replaced.
pub fn keep_original(path: &Path) -> Result<(), String> {
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("file");
    let copy = path.with_file_name(format!("{name}.{BACKUP}"));
    if path.exists() && !copy.exists() {
        fs::copy(path, &copy).map_err(|e| format!("{}: {e}", copy.display()))?;
    }
    Ok(())
}

/// Backup, then write.
pub fn save(path: &Path, text: &str) -> Result<(), String> {
    keep_original(path)?;
    write_atomic(path, text)
}
