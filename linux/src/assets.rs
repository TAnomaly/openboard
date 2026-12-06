//! What the app carries inside itself, so a bare binary (a release download, `cargo run`) looks the
//! same as an installed one: the Inter font (SIL OFL, `fonts/Inter-LICENSE.txt`) and the app icons.

use std::ffi::{CString, c_char, c_int, c_void};
use std::path::PathBuf;

use gtk4::glib;

const APP_ID: &str = "io.github.igorsyrbu.OpenBoard";
const INTER: &[u8] = include_bytes!("../fonts/InterVariable.ttf");

macro_rules! icons {
    ($($name:literal),* $(,)?) => {
        /// The app icons to choose from in Settings, by name.
        pub const ICONS: &[(&str, &[u8])] =
            &[$(($name, include_bytes!(concat!("../../site/shared/icons/", $name, ".png")))),*];
    };
}
icons!(
    "checklist-dark",
    "checklist-light",
    "checkmark-dark",
    "checkmark-light",
    "columns-dark",
    "columns-light",
    "cycle-dark",
    "cycle-light",
    "focus-dark",
    "focus-light",
    "forward-dark",
    "forward-light",
    "modules-dark",
    "modules-light",
    "progress-dark",
    "progress-light",
    "roadmap-dark",
    "roadmap-light",
    "stack-dark",
    "stack-light",
);
pub const DEFAULT_ICON: &str = "columns-dark";

#[link(name = "fontconfig")]
unsafe extern "C" {
    fn FcConfigAppFontAddFile(config: *mut c_void, file: *const c_char) -> c_int;
}

/// Makes Inter available to this process only (fontconfig's app fonts); nothing is installed.
/// Call before GTK starts, so Pango's font map sees it. Fails quietly: the desktop font stands in.
pub fn load_font() {
    let path = glib::user_cache_dir().join("OpenBoard/InterVariable.ttf");
    let current = std::fs::metadata(&path).is_ok_and(|m| m.len() == INTER.len() as u64);
    if !current && std::fs::create_dir_all(path.with_file_name("")).and_then(|_| std::fs::write(&path, INTER)).is_err()
    {
        return;
    }
    let Ok(file) = CString::new(path.to_string_lossy().as_bytes()) else { return };
    // Safe: a null config means the current one; the string outlives the call.
    unsafe { FcConfigAppFontAddFile(std::ptr::null_mut(), file.as_ptr().cast()) };
}

/// The app icon `name` (or the default) as a texture, for the sidebar.
pub fn icon_texture(name: &str) -> Option<gtk4::gdk::Texture> {
    let bytes = ICONS.iter().find(|(n, _)| *n == name).map_or(ICONS[4].1, |(_, b)| b);
    gtk4::gdk::Texture::from_bytes(&glib::Bytes::from_static(bytes)).ok()
}

/// Where launchers look for the app icon.
pub fn icon_path() -> PathBuf {
    glib::user_data_dir().join(format!("icons/hicolor/256x256/apps/{APP_ID}.png"))
}

/// Writes the icon `name` where launchers look for it.
pub fn set_icon(name: &str) -> std::io::Result<()> {
    let bytes = ICONS.iter().find(|(n, _)| *n == name).map_or(ICONS[4].1, |(_, b)| b);
    let path = icon_path();
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(path, bytes)
}

/// The first run of a bare binary puts the chosen (or default) icon in place; a chosen one stays.
pub fn ensure_icon(chosen: &str) {
    if !icon_path().exists() {
        let _ = set_icon(if chosen.is_empty() { DEFAULT_ICON } else { chosen });
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn carries_the_font_and_every_icon() {
        assert!(super::INTER.len() > 100_000);
        assert_eq!(super::ICONS[4].0, super::DEFAULT_ICON);
        assert!(super::ICONS.iter().all(|(_, png)| png.starts_with(b"\x89PNG")));
    }
}
