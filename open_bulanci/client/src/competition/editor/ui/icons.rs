use super::{Canvas, Cmd, Color, Tool};

fn stroke(c: &mut Canvas, [x, y]: [i32; 2], color: Color, points: &[[i32; 2]]) {
    for pair in points.windows(2) {
        let [[a, b], [d, e]] = [pair[0], pair[1]];
        c.line(
            (x + a) as f32,
            (y + b) as f32,
            (d - a) as f32,
            (e - b) as f32,
            1.65,
            color,
        );
    }
}

pub(super) fn stack(c: &mut Canvas, at: [i32; 2], color: Color) {
    for path in [
        &[[-11, -5], [0, -11], [11, -5], [0, 1], [-11, -5]][..],
        &[[-11, 0], [0, 6], [11, 0]],
        &[[-11, 5], [0, 11], [11, 5]],
    ] {
        stroke(c, at, color, path);
    }
}

pub(super) fn draw(c: &mut Canvas, cmd: Cmd, at: [i32; 2], color: Color) {
    let mut path = |pts: &[[i32; 2]]| stroke(c, at, color, pts);
    match cmd {
        Cmd::Probe(_) => {
            path(&[[-10, 0], [-4, 0]]);
            path(&[[10, 0], [4, 0]]);
            path(&[[0, -10], [0, -4]]);
            path(&[[0, 10], [0, 4]]);
            path(&[
                [-7, 0],
                [-5, -5],
                [0, -7],
                [5, -5],
                [7, 0],
                [5, 5],
                [0, 7],
                [-5, 5],
                [-7, 0],
            ]);
            c.draw_circle(at[0], at[1], 1.6, color);
        }
        Cmd::Tool(Tool::Select) => path(&[
            [-7, -9],
            [-6, 7],
            [-2, 3],
            [2, 9],
            [5, 7],
            [1, 1],
            [7, 0],
            [-7, -9],
        ]),
        Cmd::Tool(Tool::Pan) => {
            path(&[[-9, 0], [9, 0]]);
            path(&[[0, -9], [0, 9]]);
            for s in [-1, 1] {
                path(&[[-3, 6 * s], [0, 9 * s], [3, 6 * s]]);
                path(&[[6 * s, -3], [9 * s, 0], [6 * s, 3]]);
            }
        }
        Cmd::Tool(Tool::Orbit) => {
            path(&[[-9, -3], [-9, -7], [-5, -7]]);
            path(&[
                [-9, -7],
                [-6, -4],
                [2, -3],
                [7, 0],
                [9, 3],
                [7, 6],
                [2, 7],
                [-4, 6],
                [-8, 4],
                [-9, 1],
            ]);
            c.draw_circle(at[0], at[1] + 1, 2.4, color);
        }
        Cmd::Tool(Tool::Block) => {
            path(&[
                [-8, -5],
                [0, -9],
                [8, -5],
                [8, 5],
                [0, 9],
                [-8, 5],
                [-8, -5],
                [0, -1],
                [8, -5],
            ]);
            path(&[[0, -1], [0, 9]]);
        }
        Cmd::Tool(Tool::Ramp) => {
            path(&[[-9, 3], [2, -9], [9, -5], [9, 4], [-2, 7], [-9, 3]]);
            path(&[[-2, 7], [9, -5]]);
        }
        Cmd::Tool(Tool::Deck) => stack(c, at, color),
        Cmd::Tool(Tool::Breakable) => {
            path(&[[-1, -8], [-8, -8], [-8, 8], [0, 8]]);
            path(&[[3, -8], [8, -8], [8, 8], [3, 8]]);
            path(&[[2, -9], [-3, 0], [3, -1], [-1, 9]]);
        }
        Cmd::Tool(Tool::Mesh) => {
            path(&[
                [-9, 4],
                [-4, -7],
                [6, -8],
                [9, 4],
                [1, 9],
                [-9, 4],
                [6, -8],
                [1, 9],
                [-4, -7],
            ]);
            path(&[[-9, 4], [9, 4]]);
        }
        Cmd::Tool(Tool::Light) => {
            path(&[
                [-3, 5],
                [-3, 3],
                [-6, -1],
                [-6, -5],
                [-3, -8],
                [3, -8],
                [6, -5],
                [6, -1],
                [3, 3],
                [3, 5],
                [-3, 5],
            ]);
            path(&[[-3, 8], [3, 8]]);
            path(&[[-2, -1], [0, 2], [2, -1]]);
        }
        Cmd::Tool(Tool::Supply) => {
            path(&[[-8, -6], [8, -6], [8, 7], [-8, 7], [-8, -6]]);
            path(&[[-3, -6], [-3, -9], [3, -9], [3, -6]]);
            path(&[[-4, 0], [4, 0]]);
            path(&[[0, -4], [0, 4]]);
        }
        Cmd::Undo | Cmd::Redo => {
            let s = if cmd == Cmd::Undo { 1 } else { -1 };
            path(&[[-3 * s, -9], [-8 * s, -4], [-3 * s, 1]]);
            path(&[
                [-8 * s, -4],
                [4 * s, -4],
                [8 * s, 0],
                [8 * s, 4],
                [5 * s, 7],
                [-3 * s, 7],
            ]);
        }
        _ => {}
    }
}
