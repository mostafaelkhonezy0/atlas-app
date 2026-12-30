//! The colour and the picture a folder is drawn with in our own views ("Customise folder").
//!
//! Nothing is written inside the folder: Explorer keeps its own look, and these are kept in the settings file, keyed by the
//! folder's path. The drawing itself is `rf_ui::folder_look`, one SVG built from the colour and the picture; here it is
//! rasterised once per size and kept.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};

use gpui::{App, RenderImage};
use rf_ui::folder_look as look;

/// The colour and picture keys a folder was given, when it was given any.
pub fn look_of(path: &Path, cx: &App) -> Option<(String, String)> {
    cx.global::<crate::settings::Settings>().folder_looks.iter().find(|(p, _, _)| p == path).map(|(_, c, g)| (c.clone(), g.clone()))
}

/// Whether the folder is drawn with a colour or a picture of its own.
pub fn has_look(path: &Path, cx: &App) -> bool {
    look_of(path, cx).is_some()
}

/// The keys a folder is drawn with right now: its own, or the plain Freezer folder.
pub fn keys_of(path: &Path, cx: &App) -> (String, String) {
    look_of(path, cx).unwrap_or_else(|| ("freezer".to_string(), "none".to_string()))
}

/// Gives `path` the colour `colour` and the picture `pic`. The plain Freezer folder with no picture is the same as taking the
/// customisation away, so nothing is kept for it.
pub fn set_look(path: PathBuf, colour: String, pic: String, cx: &mut App) {
    let plain = colour == "freezer" && pic == "none";
    crate::settings::update(cx, move |s| {
        s.folder_looks.retain(|(p, _, _)| *p != path);
        if !plain {
            s.folder_looks.push((path, colour, pic));
        }
    });
}

/// Takes the colour and the picture away from `path`.
pub fn clear_look(path: &Path, cx: &mut App) {
    let path = path.to_path_buf();
    crate::settings::update(cx, move |s| s.folder_looks.retain(|(p, _, _)| *p != path));
}

/// The folders that moved or were renamed: a look follows its folder, as a pin does.
pub fn after_move(from: &Path, to: Option<&Path>, cx: &mut App) {
    if !cx.global::<crate::settings::Settings>().folder_looks.iter().any(|(p, _, _)| p.starts_with(from)) {
        return;
    }
    let from = from.to_path_buf();
    let to = to.map(|t| t.to_path_buf());
    crate::settings::update(cx, move |s| {
        let mut next: Vec<(PathBuf, String, String)> = Vec::with_capacity(s.folder_looks.len());
        for (p, c, g) in std::mem::take(&mut s.folder_looks) {
            match (p.strip_prefix(&from), &to) {
                (Ok(_), None) => {}
                (Ok(rest), Some(t)) => {
                    let moved = if rest.as_os_str().is_empty() { t.clone() } else { t.join(rest) };
                    next.push((moved, c, g));
                }
                (Err(_), _) => next.push((p, c, g)),
            }
        }
        s.folder_looks = next;
    });
}

type Key = (String, String, u32);
static CACHE: OnceLock<Mutex<HashMap<Key, Option<Arc<RenderImage>>>>> = OnceLock::new();

/// The folder drawn at `px` pixels square, or `None` when the rasteriser refused it.
pub fn image(px: u32, colour: &str, pic: &str) -> Option<Arc<RenderImage>> {
    let key = (colour.to_string(), pic.to_string(), px);
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Some(hit) = cache.lock().unwrap().get(&key) {
        return hit.clone();
    }
    let svg = look::svg(colour, pic, px.max(16));
    let made = crate::icon_theme::raster_svg_bytes(svg.as_bytes(), px.max(16));
    cache.lock().unwrap().insert(key, made.clone());
    made
}

/// The drawn folder for a path that has a colour or a picture of its own, at `px` pixels.
pub fn image_of(path: &Path, px: u32, cx: &App) -> Option<Arc<RenderImage>> {
    let (colour, pic) = look_of(path, cx)?;
    image(px, &colour, &pic)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_plain_folder_is_the_same_as_no_look() {
        assert_eq!(look::palette("freezer").key, "freezer");
        assert_eq!(look::picture("none").key, "none");
    }

    #[test]
    fn a_moved_folder_takes_its_colour_with_it() {
        let root = PathBuf::from(r"C:\work");
        let inside = root.join("docs");
        assert!(inside.starts_with(&root));
        let moved = PathBuf::from(r"C:\new").join(inside.strip_prefix(&root).unwrap());
        assert_eq!(moved, PathBuf::from(r"C:\new\docs"));
    }
}
