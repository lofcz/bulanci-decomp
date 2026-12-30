use crate::gfx::{Canvas, Color};
use bulanci_core::arena::{map::Theme, Mode};

fn stroke(d: &mut Canvas, x: i32, y: i32, points: &[(i32, i32)], color: Color) {
    for pair in points.windows(2) {
        let (u, v) = pair[0];
        let (s, t) = pair[1];
        d.line(
            (x + u) as f32,
            (y + v) as f32,
            (s - u) as f32,
            (t - v) as f32,
            2.,
            color,
        );
    }
}

pub(super) fn role(d: &mut Canvas, x: i32, y: i32, watch: bool, color: Color) {
    if watch {
        stroke(
            d,
            x,
            y,
            &[
                (-10, 0),
                (-5, -5),
                (0, -6),
                (5, -5),
                (10, 0),
                (5, 5),
                (0, 6),
                (-5, 5),
                (-10, 0),
            ],
            color,
        );
        d.draw_circle(x, y, 3., color);
    } else {
        for i in 0..11 {
            let h = 7 - i * 2 / 3;
            d.draw_rectangle(x + i - 4, y - h, 1, 1 + 2 * h, color);
        }
    }
}

pub(super) fn mode(d: &mut Canvas, x: i32, y: i32, mode: Mode, color: Color) {
    match mode {
        Mode::Tdm => {
            for (dx, dy) in [(-1, -1), (1, -1), (1, 1), (-1, 1)] {
                stroke(
                    d,
                    x,
                    y,
                    &[(dx * 8, dy * 4), (dx * 8, dy * 8), (dx * 4, dy * 8)],
                    color,
                );
            }
            d.draw_circle(x, y, 3., color);
        }
        Mode::Ctf => {
            d.draw_rectangle(x - 7, y - 9, 2, 19, color);
            stroke(d, x, y, &[(-5, -7), (7, -4), (-5, 1)], color);
            d.draw_rectangle(x - 10, y + 8, 8, 2, color);
        }
        Mode::Competitive => {
            stroke(
                d,
                x,
                y,
                &[
                    (-8, 1),
                    (-2, -5),
                    (4, -5),
                    (7, -2),
                    (7, 4),
                    (2, 9),
                    (-4, 9),
                    (-8, 5),
                    (-8, 1),
                ],
                color,
            );
            stroke(d, x, y, &[(0, -5), (2, -9), (6, -9)], color);
            d.draw_rectangle(x - 4, y, 2, 3, color);
        }
        Mode::Lives => stroke(
            d,
            x,
            y,
            &[
                (0, 8),
                (-9, -1),
                (-9, -5),
                (-6, -8),
                (-3, -8),
                (0, -5),
                (3, -8),
                (6, -8),
                (9, -5),
                (9, -1),
                (0, 8),
            ],
            color,
        ),
        Mode::BattleRoyale => {
            stroke(d, x, y, &[(0, -9), (9, 7), (-9, 7), (0, -9)], color);
            d.draw_rectangle(x - 1, y - 2, 2, 5, color);
        }
    }
}

pub(super) fn map(d: &mut Canvas, x: i32, y: i32, theme: Theme, color: Color) {
    match theme {
        Theme::Mill => {
            stroke(d, x, y, &[(-13, -1), (0, -10), (13, -1)], color);
            stroke(d, x, y, &[(-10, -2), (-10, 9), (10, 9), (10, -2)], color);
            d.draw_rectangle_lines(x - 5, y, 10, 9, color);
            d.draw_rectangle(x - 5, y + 4, 10, 1, color);
        }
        Theme::Grove => {
            stroke(
                d,
                x,
                y,
                &[
                    (-12, 1),
                    (-7, -8),
                    (-2, -10),
                    (2, -10),
                    (7, -8),
                    (12, 1),
                    (-12, 1),
                ],
                color,
            );
            stroke(d, x, y, &[(-4, 1), (-5, 9), (5, 9), (4, 1)], color);
            d.draw_circle(x - 3, y - 4, 2., color);
            d.draw_circle(x + 4, y - 2, 1.5, color);
        }
        Theme::Fair => {
            stroke(
                d,
                x,
                y,
                &[(-12, -1), (-7, -9), (7, -9), (12, -1), (-12, -1)],
                color,
            );
            stroke(d, x, y, &[(-9, 0), (-9, 9), (9, 9), (9, 0)], color);
            stroke(d, x, y, &[(-9, 5), (9, 5)], color);
            for dir in [-1, 1] {
                stroke(d, x, y, &[(3 * dir, -9), (4 * dir, -1)], color);
            }
        }
        Theme::Castle => {
            stroke(d, x, y, &[(-10, -5), (10, -5)], color);
            for dir in [-1, 1] {
                stroke(
                    d,
                    x,
                    y,
                    &[
                        (10 * dir, -10),
                        (10 * dir, 9),
                        (3 * dir, 9),
                        (3 * dir, 4),
                        (0, 1),
                    ],
                    color,
                );
                d.draw_rectangle(x + 5 * dir - 1, y - 10, 2, 5, color);
            }
            d.draw_rectangle(x - 1, y - 10, 2, 5, color);
        }
    }
}
