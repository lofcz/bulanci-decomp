use egui::Color32 as C;

pub const GROUND: C = C::from_rgb(17, 18, 21);
pub const INPUT: C = C::from_rgb(20, 21, 25);
pub const PANEL: C = C::from_rgb(29, 30, 35);
pub const STRIPE: C = C::from_rgb(33, 34, 40);
pub const RAISED: C = C::from_rgb(41, 43, 50);
pub const HOVER: C = C::from_rgb(53, 55, 64);
pub const LINE: C = C::from_rgb(55, 57, 66);

pub const TEXT: C = C::from_rgb(230, 231, 236);
pub const MUTED: C = C::from_rgb(164, 166, 179);
pub const FAINT: C = C::from_rgb(120, 122, 136);

pub const ACCENT: C = C::from_rgb(255, 161, 107);
pub const CHOSEN: C = C::from_rgb(83, 54, 38);
pub const ON_ACCENT: C = C::from_rgb(38, 20, 10);
pub const CHANGED: C = C::from_rgb(122, 178, 255);
pub const LIVE: C = C::from_rgb(120, 214, 186);
pub const WARNING: C = C::from_rgb(243, 209, 96);
pub const ERROR: C = C::from_rgb(255, 128, 131);

pub const X: C = C::from_rgb(241, 111, 111);
pub const Y: C = C::from_rgb(146, 208, 108);

pub fn contrast(a: C, b: C) -> f32 {
    let light = |c: C| {
        let one = |v: u8| {
            let v = v as f32 / 255.;
            if v <= 0.04045 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * one(c.r()) + 0.7152 * one(c.g()) + 0.0722 * one(c.b())
    };
    let (a, b) = (light(a), light(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_can_be_read_where_it_stands() {
        for back in [GROUND, INPUT, PANEL, STRIPE, RAISED] {
            for front in [TEXT, MUTED, ACCENT, CHANGED, LIVE, WARNING, ERROR] {
                let c = contrast(front, back);
                assert!(c >= 4.5, "{front:?} on {back:?}: {c}");
            }
            assert!(contrast(FAINT, back) >= 3., "{back:?}");
        }
        assert!(contrast(TEXT, CHOSEN) >= 4.5 && contrast(TEXT, HOVER) >= 4.5);
        assert!(contrast(ON_ACCENT, ACCENT) >= 4.5);
    }
}
