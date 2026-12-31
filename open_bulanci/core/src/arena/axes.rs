use super::Command;

const FULL: i32 = i8::MAX as i32;

impl Command {
    pub fn direction(x: i16, y: i16) -> (i8, i8) {
        let span = i32::from(x).abs().max(i32::from(y).abs());
        if span == 0 {
            return (0, 0);
        }
        let axis = |n: i16| {
            let n = i32::from(n);
            ((n.abs() * FULL + span / 2) / span * n.signum()) as i8
        };
        let (mx, my) = (axis(x), axis(y));
        if mx == 0 || my == 0 || mx.abs() == my.abs() {
            (mx.signum(), my.signum())
        } else {
            (mx, my)
        }
    }

    pub(super) fn valid_direction(self) -> bool {
        let x = self.mx.unsigned_abs();
        let y = self.my.unsigned_abs();
        x.max(y) <= 1 || (x.max(y) == FULL as u8 && x.min(y) > 0 && x != y)
    }

    pub(super) fn common_direction(self, next: Self) -> (i8, i8) {
        let digital = |c: Self| c.mx.unsigned_abs().max(c.my.unsigned_abs()) <= 1;
        if digital(self) && digital(next) {
            let common = |x, y| if x == y { x } else { 0 };
            return (common(self.mx, next.mx), common(self.my, next.my));
        }
        let expand = |c: Self| {
            let scale = if digital(c) { FULL } else { 1 };
            (i32::from(c.mx) * scale, i32::from(c.my) * scale)
        };
        let (a, b) = expand(self);
        let (c, d) = expand(next);
        if a * c + b * d <= 0 {
            (0, 0)
        } else {
            Self::direction((a + c) as i16, (b + d) as i16)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn movement(x: i16, y: i16) -> Command {
        let (mx, my) = Command::direction(x, y);
        Command {
            mx,
            my,
            ..Command::default()
        }
    }

    #[test]
    fn accepted_axis_pairs_are_canonical_and_fit_the_same_packet() {
        let size = |c: Command| postcard::to_allocvec(&c).unwrap().len();
        let original = size(Command::default());
        for mx in i8::MIN..=i8::MAX {
            for my in i8::MIN..=i8::MAX {
                let c = Command {
                    mx,
                    my,
                    ..Command::default()
                };
                let encoded = movement(mx.into(), my.into());
                assert_eq!(c.valid(), c == encoded);
                if c.valid() {
                    assert_eq!(size(c), original);
                }
            }
        }
        for x in -1..=1 {
            for y in -1..=1 {
                let c = movement(x, y);
                assert_eq!((c.mx, c.my), (x as i8, y as i8));
            }
        }
    }

    #[test]
    fn missing_ticks_preserve_steering_and_stop_on_a_reversal() {
        let shared = |a: Command, b: Command| a.common_direction(b);
        let heading = movement(127, 42);
        assert_eq!(shared(heading, heading), (127, 42));
        assert_eq!(shared(heading, movement(127, 48)), (127, 45));
        assert_eq!(shared(heading, movement(1, 0)), (127, 21));
        assert_eq!(shared(heading, movement(127, -42)), (1, 0));
        assert_eq!(shared(heading, movement(0, 0)), (0, 0));
        assert_eq!(shared(heading, movement(-127, -42)), (0, 0));
        assert_eq!(shared(movement(1, 1), movement(-1, 1)), (0, 1));
    }
}
