use rune::{El, Shape, el, row, text};

use crate::theme::{Palette, poster};

pub const CABIN: &str = "M120 96a16 16 0 0 1 16-16h48a16 16 0 0 1 16 16v103l40-33a25 25 0 0 1 32 0l109 90a30 30 0 0 1 11 23v137a16 16 0 0 1-16 16h-48a16 16 0 0 1-16-16V298l-56-46-56 46v118a16 16 0 0 1-16 16h-48a16 16 0 0 1-16-16z";
const DRAWING: f32 = 512.0;
const MARK: f32 = 36.0;

pub fn mark(p: &Palette) -> El {
    let drawing = Shape::new()
        .rounded_rect([0.0, 0.0, DRAWING, DRAWING], 116.0, p.accent)
        .fill_svg(CABIN, p.on_accent)
        .rounded_rect([210.0, 334.0, 92.0, 92.0], 46.0, p.window)
        .view_box(DRAWING, DRAWING);
    el().size(MARK, MARK).shape(drawing)
}

pub fn logo(p: &Palette) -> El {
    row()
        .gap(10.0)
        .items_center()
        .child(mark(p))
        .child(text("hytte").font(poster(36.0)).color(p.ink).pb(4.0))
}
