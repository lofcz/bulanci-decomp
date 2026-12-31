use egui::{Event, InputState, MouseWheelUnit, Pos2, TouchPhase, Ui, Vec2};

pub fn anchor(input: &InputState, pointer: Pos2) -> Pos2 {
    input
        .multi_touch()
        .map_or(pointer, |t| t.center_pos - t.translation_delta)
}

pub fn pinch(input: &InputState) -> Option<(Vec2, f32)> {
    if let Some(touch) = input.multi_touch() {
        let zoom = touch.zoom_delta;
        return Some((
            touch.translation_delta,
            if zoom.is_finite() && zoom > 0. {
                zoom
            } else {
                1.
            },
        ));
    }
    let scale = input
        .events
        .iter()
        .filter_map(|event| match event {
            Event::Zoom(f) if f.is_finite() && *f > 0. => Some(*f),
            _ => None,
        })
        .reduce(|a, b| a * b)?;
    let mut pan = Vec2::ZERO;
    for event in &input.events {
        if let Event::MouseWheel {
            unit: MouseWheelUnit::Point,
            delta,
            modifiers,
            phase,
        } = event
            && *phase != TouchPhase::Cancel
            && !modifiers.ctrl
            && !modifiers.command
        {
            pan += *delta;
        }
    }
    Some((pan, scale))
}

pub fn timeline(ui: &Ui) -> (Vec2, f32, bool) {
    let options = ui.ctx().options(|o| o.input_options);
    ui.input(|input| {
        let shift = input.modifiers.shift;
        if let Some((pan, scale)) = pinch(input) {
            return (pan, scale, shift);
        }
        let mut pan = Vec2::ZERO;
        let mut zoom = 0.;
        for event in &input.events {
            let Event::MouseWheel {
                unit,
                delta,
                modifiers,
                phase,
            } = event
            else {
                continue;
            };
            if *phase == TouchPhase::Cancel {
                continue;
            }
            let points = *delta
                * match unit {
                    MouseWheelUnit::Line => options.line_scroll_speed,
                    MouseWheelUnit::Page => input.viewport_rect().height(),
                    MouseWheelUnit::Point => 1.,
                };
            if modifiers.ctrl || modifiers.command {
                zoom += points.y;
            } else if modifiers.shift {
                pan.x += points.x + points.y;
            } else {
                pan += points;
            }
        }
        (pan, (zoom * options.scroll_zoom_speed).exp(), shift)
    })
}
