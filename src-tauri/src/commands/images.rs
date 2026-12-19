// The pictures the pages Wallpapers and Login and lock show: the folder (the system one, or the one
// the user chooses), and a small copy of each picture made once and kept in the cache, so the
// window does not decode pictures of several megabytes for every card each time. The window loads
// the pictures from their files through the asset protocol, and only the folder that was scanned
// and the cache are opened to it.

use crate::wallpapers_files;
use std::fs;
use std::path::{Path, PathBuf};
use tauri::Manager;

// The width of the small copies.
const THUMB_WIDTH: i32 = 400;

fn home() -> PathBuf {
    std::env::var_os("HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("/"))
}

fn cache_dir() -> PathBuf {
    home().join(".cache/soplos-sway-ricing/thumbs")
}

/// The folder a page opens on: the one of the wallpapers of the system, else the Pictures of the user.
#[tauri::command(async)]
pub fn default_image_folder() -> Option<String> {
    [PathBuf::from("/usr/share/backgrounds"), home().join("Pictures"), home().join("Imágenes")]
        .into_iter()
        .find(|d| d.is_dir())
        .map(|d| d.to_string_lossy().to_string())
}

#[tauri::command(async)]
pub fn scan_images(app: tauri::AppHandle, folder: String) -> Result<Vec<String>, String> {
    let root = Path::new(&folder).canonicalize().map_err(|e| e.to_string())?;
    if !root.is_dir() {
        return Err("it is not a folder".into());
    }
    app.asset_protocol_scope().allow_directory(&root, true).map_err(|e| e.to_string())?;
    Ok(wallpapers_files::scan(&root))
}

/// The path of the small copy of a picture, or nothing if it cannot be made. The name of the copy
/// changes when the picture does.
#[tauri::command(async)]
pub fn make_thumbnail(app: tauri::AppHandle, path: String) -> Option<String> {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};

    let source = fs::canonicalize(&path).ok()?;
    wallpapers_files::check_image(source.to_str()?).ok()?;
    let meta = fs::metadata(&source).ok()?;
    let mut hasher = DefaultHasher::new();
    "thumbnail-1".hash(&mut hasher);
    source.hash(&mut hasher);
    meta.len().hash(&mut hasher);
    meta.modified().ok().hash(&mut hasher);
    let dir = cache_dir();
    let dest = dir.join(format!("{:016x}.jpg", hasher.finish()));
    if !dest.is_file() {
        fs::create_dir_all(&dir).ok()?;
        let mut picture = gdk_pixbuf::Pixbuf::from_file_at_scale(&source, THUMB_WIDTH, -1, true).ok()?;
        // A picture with transparency is put on a flat dark background first: gdk-pixbuf would save it grey.
        if picture.has_alpha() {
            let (w, h) = (picture.width(), picture.height());
            let flat = gdk_pixbuf::Pixbuf::new(gdk_pixbuf::Colorspace::Rgb, false, 8, w, h)?;
            picture.composite_color(&flat, 0, 0, w, h, 0.0, 0.0, 1.0, 1.0, gdk_pixbuf::InterpType::Bilinear, 255, 0, 0, 16, 0x1a1a1a, 0x1a1a1a);
            picture = flat;
        }
        // Written under another name first: two requests for one picture never leave a half written file.
        let part = dir.join(format!("{:016x}.{}.part", hasher.finish(), std::process::id()));
        picture.savev(&part, "jpeg", &[("quality", "85")]).ok()?;
        fs::rename(&part, &dest).ok()?;
    }
    app.asset_protocol_scope().allow_directory(&dir, false).ok()?;
    Some(dest.to_string_lossy().to_string())
}
