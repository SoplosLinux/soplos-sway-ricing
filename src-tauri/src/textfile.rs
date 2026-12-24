// Small helpers every page that edits a text file shares. Std only.

use std::fs;
use std::path::Path;
use std::sync::{Mutex, MutexGuard, PoisonError};

pub const BACKUP: &str = "sway-ricing-bak";

/// Every command that changes files holds this until it ends. The commands run apart from the
/// window, so two changes could otherwise read the same file and the last one would undo the first.
pub fn one_at_a_time() -> MutexGuard<'static, ()> {
    static CHANGES: Mutex<()> = Mutex::new(());
    CHANGES.lock().unwrap_or_else(PoisonError::into_inner)
}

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn changes_at_the_same_time_are_all_kept() {
        let d = std::env::temp_dir().join(format!("soplos-sway-ricing-textfile-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        let file = d.join("config");
        write_atomic(&file, "").unwrap();
        std::thread::scope(|s| {
            for n in 0..20 {
                let file = &file;
                s.spawn(move || {
                    let _change = one_at_a_time();
                    let text = read(file).unwrap();
                    std::thread::sleep(std::time::Duration::from_millis(2));
                    save(file, &format!("{text}line {n}\n")).unwrap();
                });
            }
        });
        assert_eq!(read(&file).unwrap().lines().count(), 20);
        let _ = fs::remove_dir_all(&d);
    }
}
