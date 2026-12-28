use std::iter::successors;

use jiff::civil::Date;
use rune::{Color, El, Shape, el, memo, oklch_mapped};

use crate::logo::CABIN;
use crate::theme::Palette;

const WIDTH: f32 = 1400.0;
const HEIGHT: f32 = 230.0;
const SKY: f32 = 216.0;
const CABIN_AT: [f32; 2] = [966.0, 125.0];
const CABIN_SCALE: f32 = 0.19;
const CABIN_SIZE: f32 = 512.0;
const GLOW: f32 = 340.0;
const GLOW_AT: [f32; 2] = [256.0, 360.0];
const SEED: i64 = 80;

const FAR_HILLS: &str = "M430 230L560 160l40 14 58-86 98 76 66-36 120-74 134 96 72-34 252 130v-16z";
const PEAKS: &str = "M658 88l34 26-16 3-13-9-14 13-18-7zM942 54l42 30-18 4-15-10-17 14-22-10z";
const MIDDLE_HILLS: &str =
    "M330 230c120-34 200-52 290-46 110 6 160-36 260-28 150 10 250-34 520-8v82z";
const NEAR_HILL: &str = "M0 206c180-14 330 10 520 4 190-7 300-16 470-8 160 8 270-10 410-3v31H0z";
const DOOR: &str = "M200 432V300l56-46 56 46v132z";

struct Month {
    zenith: f32,
    horizon: f32,
    hills: f32,
    sun: f32,
    snow: bool,
}

const fn month(zenith: f32, horizon: f32, hills: f32, sun: f32, snow: bool) -> Month {
    Month {
        zenith,
        horizon,
        hills,
        sun,
        snow,
    }
}

const fn of_month(number: i8) -> Month {
    match number {
        2 => month(232.0, 20.0, 235.0, 104.0, true),
        3 => month(225.0, 55.0, 205.0, 88.0, true),
        4 => month(222.0, 95.0, 150.0, 72.0, false),
        5 => month(228.0, 105.0, 140.0, 56.0, false),
        6 => month(232.0, 90.0, 146.0, 44.0, false),
        7 => month(236.0, 75.0, 150.0, 48.0, false),
        8 => month(242.0, 62.0, 118.0, 62.0, false),
        9 => month(248.0, 50.0, 75.0, 82.0, false),
        10 => month(255.0, 42.0, 48.0, 100.0, false),
        11 => month(262.0, 25.0, 300.0, 116.0, true),
        12 => month(258.0, 30.0, 262.0, 122.0, true),
        _ => month(238.0, 340.0, 245.0, 118.0, true),
    }
}

struct Colors {
    zenith: Color,
    horizon: Color,
    far: Color,
    middle: Color,
    peak: Color,
    near_tree: Color,
    far_tree: Color,
    sun: Color,
    cabin: Color,
    lamp: Color,
    flake: Color,
}

impl Colors {
    fn new(
        dark: bool,
        Month {
            zenith,
            horizon,
            hills,
            snow,
            ..
        }: &Month,
    ) -> Self {
        let pick = |light: [f32; 3], night: [f32; 3]| {
            let [lightness, chroma, hue] = if dark { night } else { light };
            oklch_mapped(lightness, chroma, hue)
        };
        let (day_tree, night_tree) = if *snow {
            (218.0, 263.0)
        } else {
            (152.0, 202.0)
        };
        Self {
            zenith: pick([0.8, 0.085, *zenith], [0.2, 0.055, *zenith]),
            horizon: pick([0.93, 0.075, *horizon], [0.5, 0.12, *horizon]),
            far: pick([0.8, 0.06, *hills], [0.33, 0.06, *hills]),
            middle: pick([0.7, 0.075, *hills], [0.265, 0.05, *hills]),
            peak: pick([0.97, 0.012, 240.0], [0.62, 0.04, *hills]),
            near_tree: pick([0.45, 0.07, day_tree], [0.15, 0.03, night_tree]),
            far_tree: pick([0.56, 0.07, day_tree], [0.2, 0.035, night_tree]),
            sun: pick([0.95, 0.12, 88.0], [0.94, 0.045, 88.0]),
            cabin: pick([0.52, 0.19, 31.0], [0.5, 0.16, 33.0]),
            lamp: oklch_mapped(0.86, 0.16, 84.0),
            flake: if dark {
                Color::srgb(0x00EB_F0FF).alpha(0.55)
            } else {
                Color::WHITE.alpha(0.7)
            },
        }
    }
}

struct Spot {
    x: f32,
    y: f32,
    size: f32,
}

struct Tree {
    spot: Spot,
    near: bool,
}

struct Scenery {
    trees: Vec<Tree>,
    snowflakes: Vec<Spot>,
    stars: Vec<Spot>,
}

impl Scenery {
    fn scatter() -> Self {
        let next = |state: &i64| Some(state * 16_807 % 2_147_483_647);
        let mut states = successors(next(&SEED), next);
        let mut random = move |from: f32, to: f32| {
            let state = states.next().and_then(|state| i32::try_from(state).ok());
            let share = f64::from(state.unwrap_or_default()) / f64::from(i32::MAX);
            from + narrow(share) * (to - from)
        };
        let trees = (0_u8..21)
            .map(|index| Tree {
                spot: Spot {
                    x: 690.0 + f32::from(index) * 34.0 + random(0.0, 22.0),
                    y: 199.0 + random(0.0, 6.0),
                    size: random(9.0, 22.0),
                },
                near: random(0.0, 1.0) > 0.5,
            })
            .filter(|tree| !(950.0..=1074.0).contains(&tree.spot.x))
            .collect();
        let mut spots = |count: u8, depth: f32, smallest: f32, largest: f32| {
            (0..count)
                .map(|_| Spot {
                    x: random(0.0, WIDTH),
                    y: random(0.0, depth),
                    size: random(smallest, largest),
                })
                .collect()
        };
        Self {
            trees,
            snowflakes: spots(46, 190.0, 1.0, 2.8),
            stars: spots(34, 90.0, 0.5, 1.5),
        }
    }
}

#[expect(
    clippy::as_conversions,
    clippy::cast_possible_truncation,
    reason = "a share of one loses nothing that is visible"
)]
const fn narrow(share: f64) -> f32 {
    share as f32
}

fn dot(shape: Shape, Spot { x, y, size }: &Spot, color: Color) -> Shape {
    shape.rounded_rect([x - size, y - size, size * 2.0, size * 2.0], *size, color)
}

fn spruce(Spot { x, y, size }: &Spot) -> String {
    let branches = [
        [0.62, 1.05],
        [-0.26, 0.0],
        [0.5, 0.85],
        [-0.3, 0.0],
        [0.42, 0.8],
        [-1.96, 0.0],
        [0.42, -0.8],
        [-0.3, 0.0],
        [0.5, -0.85],
        [-0.26, 0.0],
    ]
    .iter()
    .map(|[width, height]| format!("l{} {}", size * width, size * height))
    .collect::<Vec<_>>()
    .concat();
    format!("M{x} {}{branches}z", y - size * 2.7)
}

pub fn landscape(p: &Palette, day: Date, width: f32, height: f32) -> El {
    let month = day.month();
    let version = (month, p.dark, width.to_bits(), height.to_bits());
    memo("landscape", version, || draw(p, month, width, height))
}

fn draw(p: &Palette, month: i8, width: f32, height: f32) -> El {
    let month = of_month(month);
    let colors = Colors::new(p.dark, &month);
    let Scenery {
        trees,
        snowflakes,
        stars,
    } = Scenery::scatter();
    let scale = (width / WIDTH).max(height / HEIGHT);
    let layer = |shape: Shape| {
        el().absolute(0.0, 0.0)
            .size(WIDTH * scale, HEIGHT * scale)
            .shape(shape.view_box(WIDTH, HEIGHT))
    };

    let mut behind = Shape::new();
    if p.dark {
        let star = Color::WHITE.alpha(0.6);
        behind = stars.iter().fold(behind, |sky, spot| dot(sky, spot, star));
    }
    let sun = Spot {
        x: 830.0,
        y: month.sun,
        size: 30.0,
    };
    behind = dot(behind, &sun, colors.sun).fill_svg(FAR_HILLS, colors.far);
    if month.snow {
        behind = behind.fill_svg(PEAKS, colors.peak);
    }
    behind = behind.fill_svg(MIDDLE_HILLS, colors.middle);
    behind = trees.iter().fold(behind, |hills, tree| {
        let color = if tree.near {
            colors.near_tree
        } else {
            colors.far_tree
        };
        hills.fill_svg(&spruce(&tree.spot), color)
    });

    let mut before = Shape::new().fill_svg(NEAR_HILL, p.panel);
    if month.snow {
        before = snowflakes
            .iter()
            .fold(before, |snow, spot| dot(snow, spot, colors.flake));
    }

    let cabin_scale = CABIN_SCALE * scale;
    let [cabin_x, cabin_y] = CABIN_AT.map(|at| at * scale);
    let cabin = el()
        .absolute(cabin_x, cabin_y)
        .size(CABIN_SIZE * cabin_scale, CABIN_SIZE * cabin_scale)
        .shape(
            Shape::new()
                .fill_svg(CABIN, colors.cabin)
                .fill_svg(DOOR, colors.lamp)
                .view_box(CABIN_SIZE, CABIN_SIZE),
        );
    let glow = p.dark.then(|| {
        let radius = GLOW * cabin_scale;
        let [x, y] = GLOW_AT.map(|at| at * cabin_scale - radius);
        el().absolute(cabin_x + x, cabin_y + y)
            .size(radius * 2.0, radius * 2.0)
            .radial_gradient(
                [0.5, 0.5],
                radius,
                [(0.0, colors.lamp.alpha(0.5)), (1.0, colors.lamp.alpha(0.0))],
            )
    });

    let scene = el()
        .absolute(width - WIDTH * scale, height - HEIGHT * scale)
        .size(WIDTH * scale, HEIGHT * scale)
        .child(
            el().absolute(0.0, 0.0)
                .size(WIDTH * scale, SKY * scale)
                .gradient(colors.zenith, colors.horizon),
        )
        .child(layer(behind))
        .children(glow)
        .child(cabin)
        .child(layer(before));
    el().absolute(0.0, 0.0)
        .size(width, height)
        .clip_rounded(0.0)
        .child(scene)
}
