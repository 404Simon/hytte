use hytte_client::types::Calendar;
use rune::tok::{Family, TextStyle};
use rune::{Color, oklch_mapped};

const POSTER: Family = Family::Named("Sofia Sans Extra Condensed");

pub const CONTROL: f32 = 40.0;
pub const FIELD: f32 = 44.0;
pub const LARGE_CONTROL: f32 = 48.0;
pub const ICON: f32 = 20.0;
pub const SMALL_ICON: f32 = 16.0;
pub const PANEL_RADIUS: f32 = 24.0;
pub const DIALOG_RADIUS: f32 = 32.0;
pub const FIELD_RADIUS: f32 = 16.0;

pub const BODY: TextStyle = figtree(16.0, 400.0, 24.0);
pub const BODY_STRONG: TextStyle = figtree(16.0, 600.0, 24.0);
pub const BODY_BOLD: TextStyle = figtree(16.0, 700.0, 24.0);
pub const SMALL: TextStyle = figtree(14.0, 400.0, 20.0);
pub const SMALL_STRONG: TextStyle = figtree(14.0, 600.0, 20.0);
pub const SMALL_BOLD: TextStyle = figtree(14.0, 700.0, 20.0);
pub const CHIP: TextStyle = figtree(13.0, 600.0, 18.0);
pub const TINY: TextStyle = figtree(12.0, 500.0, 16.0);
pub const TINY_STRONG: TextStyle = figtree(12.0, 600.0, 16.0);

const fn figtree(size: f32, weight: f32, line_height: f32) -> TextStyle {
    let mut style = TextStyle::new(size, weight);
    style.line_height = line_height;
    style
}

pub const fn tabular(mut style: TextStyle) -> TextStyle {
    style.features = "'tnum' 1";
    style
}

pub fn poster(size: f32) -> TextStyle {
    TextStyle {
        family: POSTER,
        line_height: size * 0.92,
        tracking: size * -0.005,
        ..TextStyle::new(size, 800.0)
    }
}

#[derive(Clone, Copy, PartialEq)]
pub struct Palette {
    pub dark: bool,
    pub panel: Color,
    pub side: Color,
    pub raised: Color,
    pub hover: Color,
    pub lifted: Color,
    pub ink: Color,
    pub soft: Color,
    pub faint: Color,
    pub accent: Color,
    pub on_accent: Color,
    pub accent_text: Color,
    pub window: Color,
    pub popup: Color,
    pub scrim: Color,
    pub danger: Color,
}

impl Palette {
    pub fn new(dark: bool) -> Self {
        let pick = |light: [f32; 3], night: [f32; 3]| {
            let [lightness, chroma, hue] = if dark { night } else { light };
            oklch_mapped(lightness, chroma, hue)
        };
        Self {
            dark,
            panel: pick([0.992, 0.002, 240.0], [0.185, 0.014, 268.0]),
            side: pick([0.945, 0.007, 245.0], [0.135, 0.012, 268.0]),
            raised: pick([0.965, 0.005, 245.0], [0.235, 0.016, 268.0]),
            hover: pick([0.93, 0.009, 245.0], [0.275, 0.018, 268.0]),
            lifted: pick([0.895, 0.012, 245.0], [0.325, 0.02, 268.0]),
            ink: pick([0.22, 0.02, 265.0], [0.965, 0.006, 70.0]),
            soft: pick([0.47, 0.02, 260.0], [0.75, 0.014, 265.0]),
            faint: pick([0.5, 0.016, 255.0], [0.68, 0.016, 265.0]),
            accent: pick([0.55, 0.19, 31.0], [0.72, 0.165, 37.0]),
            on_accent: pick([0.99, 0.01, 60.0], [0.2, 0.05, 35.0]),
            accent_text: pick([0.52, 0.19, 31.0], [0.77, 0.145, 40.0]),
            window: pick([0.85, 0.16, 84.0], [0.97, 0.06, 88.0]),
            popup: pick([0.992, 0.002, 240.0], [0.235, 0.016, 268.0]),
            scrim: pick([0.2, 0.03, 265.0], [0.08, 0.01, 265.0]).alpha(if dark {
                0.6
            } else {
                0.4
            }),
            danger: pick([0.48, 0.17, 12.0], [0.78, 0.13, 12.0]),
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub struct Tones {
    pub slab: Color,
    pub ink: Color,
    pub soft: Color,
    pub bar: Color,
}

impl Tones {
    pub fn new(p: &Palette, calendar: &Calendar) -> Self {
        Self::of(p, color_of(calendar))
    }

    pub fn muted(p: &Palette, calendar: &Calendar) -> Self {
        let (chroma, hue) = hue_of(color_of(calendar));
        let (lightness, most) = if p.dark { (0.25, 0.03) } else { (0.96, 0.02) };
        Self {
            slab: oklch_mapped(lightness, chroma.min(most), hue),
            ink: p.soft,
            soft: p.faint,
            bar: p.faint,
        }
    }

    pub fn of(p: &Palette, color: &str) -> Self {
        let (chroma, hue) = hue_of(color);
        let tone = |lightness, chroma| oklch_mapped(lightness, chroma, hue);
        if p.dark {
            Self {
                slab: tone(0.42, chroma.min(0.115)),
                ink: tone(0.965, chroma.min(0.02)),
                soft: tone(0.85, chroma.min(0.05)),
                bar: tone(0.74, (chroma * 1.2).min(0.15)),
            }
        } else {
            Self {
                slab: tone(0.87, chroma.min(0.09)),
                ink: tone(0.3, chroma.min(0.09)),
                soft: tone(0.42, chroma.min(0.09)),
                bar: tone(0.66, (chroma * 1.2).min(0.175)),
            }
        }
    }

    pub fn faded(self, p: &Palette) -> Self {
        Self {
            slab: p.panel.mix(self.slab, 0.45),
            ink: self.soft,
            ..self
        }
    }
}

fn color_of(calendar: &Calendar) -> &str {
    let own = calendar.preferences.color.as_ref();
    own.unwrap_or(&calendar.color)
}

fn hue_of(color: &str) -> (f32, f32) {
    let digits = color.trim_start_matches('#');
    let rgb = u32::from_str_radix(digits, 16).unwrap_or_default();
    let [_, a, b, _] = Color::srgb(rgb).to_oklab();
    (a.hypot(b), b.atan2(a).to_degrees())
}
