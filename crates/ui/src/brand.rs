//! Aurora's logo and app icon, from one greyscale SVG (`assets/aurora.svg`):
//! the logo is that mark tinted with the theme's text color, the icon is the
//! mark on a dark rounded tile.

/// The aurora mark: greys on transparent, drawn tinted by [`crate::widgets::logo`].
pub const LOGO_SVG: &[u8] = include_bytes!("../assets/aurora.svg");

/// Steam-inspired full-color app icon used for window and system tray icons.
pub const APP_ICON_SVG: &[u8] = include_bytes!("../assets/aurora-steam.svg");

/// Image URI egui caches the logo under (`.svg`, so it's rendered sharp at
/// every size it's shown at).
pub const LOGO_URI: &str = "bytes://aurora-logo.svg";

/// RGBA pixels of the app icon at `size` × `size` (used for window and tray icons).
pub fn icon_rgba(size: u32) -> Vec<u8> {
    use resvg::tiny_skia::{Pixmap, Transform};
    let n = size as f32;
    let Some(mut pixmap) = Pixmap::new(size, size) else { return vec![0; (size * size * 4) as usize] };

    if let Ok(tree) = resvg::usvg::Tree::from_data(APP_ICON_SVG, &resvg::usvg::Options::default()) {
        let scale = n / tree.size().width().max(tree.size().height());
        resvg::render(&tree, Transform::from_scale(scale, scale), &mut pixmap.as_mut());
    }

    // Straight (not premultiplied) RGBA, as window and tray icons expect.
    pixmap.pixels().iter().flat_map(|p| {
        let c = p.demultiply();
        [c.red(), c.green(), c.blue(), c.alpha()]
    }).collect()
}

/// The app icon for a window.
pub fn window_icon(size: u32) -> egui::IconData {
    egui::IconData { rgba: icon_rgba(size), width: size, height: size }
}
