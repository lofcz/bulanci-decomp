use super::{
    aim_at, indices, scale, Actor, Combat, Frame, Point, HEIGHT, LIGHT_RADIUS, MAX_REWIND, RADIUS,
};

pub(super) const SCALE: i64 = 1 << 20;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Target {
    Wall,
    Player(usize),
    Patrol(usize),
    Light(usize),
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Hit {
    pub pos: Point,
    pub normal: Point,
    pub target: Target,
}

pub(super) struct Segment {
    from: Point,
    change: Point,
    fraction: i64,
    hit: Option<Hit>,
}

impl Segment {
    pub(super) fn sweep(from: Point, to: Point, stop: Option<i64>) -> Self {
        Self {
            from,
            change: to - from,
            fraction: stop.unwrap_or(SCALE + 1),
            hit: None,
        }
    }

    pub(super) fn first(self) -> Option<(Hit, i64)> {
        self.hit.map(|hit| (hit, self.fraction))
    }

    fn new<const HULL: i32>(frame: &Frame, from: Point, to: Point) -> Self {
        let hit = frame
            .terrain()
            .trace_box::<HULL>(from, to)
            .map(|surface| Hit {
                pos: surface.pos,
                normal: surface.normal,
                target: Target::Wall,
            });
        Self {
            from,
            change: hit.map_or(to, |wall| wall.pos) - from,
            fraction: if hit.is_some() { SCALE } else { SCALE + 1 },
            hit,
        }
    }

    pub(super) fn intersect<const HULL: i32>(
        &mut self,
        center: Point,
        radius: i32,
        half_height: i32,
        target: Target,
    ) {
        let rel = self.from - center;
        let mut enter = -1;
        let mut exit = SCALE;
        let mut normal = Point::default();
        for (origin, movement, extent, axis) in [
            (rel.x, self.change.x, radius, Point::new(1, 0, 0)),
            (rel.y, self.change.y, radius, Point::new(0, 1, 0)),
            (rel.z, self.change.z, half_height, Point::new(0, 0, 1)),
        ] {
            let extent = extent + HULL;
            if movement == 0 {
                if origin.abs() > extent {
                    return;
                }
                continue;
            }
            let offset = origin * movement.signum();
            let step = i64::from(movement.abs());
            let start = -((i64::from(offset + extent) * SCALE).div_euclid(step));
            let end = (i64::from(extent - offset) * SCALE).div_euclid(step);
            if start > enter {
                enter = start;
                normal = scale(axis, -i64::from(movement.signum()), 1);
            }
            exit = exit.min(end);
            if enter > exit || enter >= self.fraction || exit < 0 {
                return;
            }
        }
        if HULL > 0 && enter < 0 {
            return;
        }
        let fraction = enter.max(0);
        if fraction < self.fraction {
            self.fraction = fraction;
            self.hit = Some(Hit {
                pos: self.from + scale(self.change, fraction, SCALE),
                normal,
                target,
            });
        }
    }
}

pub fn friendly_blocker(frame: &Frame, shooter: &Actor, aim: Point) -> bool {
    if !frame.mode.team_play() || !shooter.alive() || shooter.flash_until > frame.tick {
        return false;
    }
    let eye = aim_at(shooter);
    let mut segment = Segment::sweep(eye, aim, None);
    for (i, p) in frame.players.iter().enumerate() {
        if p.id != shooter.id && p.visible && p.alive() {
            segment.intersect::<0>(aim_at(p), RADIUS, HEIGHT / 2, Target::Player(i));
        }
    }
    matches!(segment.hit, Some(Hit {target:Target::Player(i),..}) if shooter.allied(&frame.players[i]))
}

impl Combat {
    pub(super) fn impact(
        &self,
        frame: &Frame,
        owner: u8,
        from: Point,
        to: Point,
        rewind: u8,
    ) -> Option<Hit> {
        self.trace::<0>(frame, owner, from, to, rewind)
    }

    pub(super) fn trace<const HULL: i32>(
        &self,
        frame: &Frame,
        owner: u8,
        from: Point,
        to: Point,
        rewind: u8,
    ) -> Option<Hit> {
        let mut segment = Segment::new::<HULL>(frame, from, to);
        let end = segment.from + segment.change;
        let current = self.history.back().unwrap();
        let age = usize::from(rewind.min(MAX_REWIND)).min(self.history.len() - 1);
        let past = &self.history[self.history.len() - 1 - age];
        let rewind = age > 0 && current.feet_at(past, usize::from(owner)).is_some();
        let mut candidates = past.actors.along(from, end);
        if age > 0 {
            candidates |= current.actors.along(from, end);
        }
        let source = frame.player(owner);
        for i in indices(candidates & !(1 << owner)) {
            let player = &frame.players[i];
            if !current.solid(i) {
                continue;
            }
            let feet = if !rewind || source.is_some_and(|s| s.allied(player)) {
                player.pos
            } else if let Some(pos) = current.feet_at(past, i) {
                if past.saw(frame.map(), owner, pos) {
                    pos
                } else {
                    player.pos
                }
            } else {
                continue;
            };
            let center = feet + Point::new(0, 0, HEIGHT / 2);
            segment.intersect::<HULL>(center, RADIUS, HEIGHT / 2, Target::Player(i));
        }
        if source.is_some() {
            for (i, patrol) in frame.interactions.patrols.iter().enumerate() {
                if !patrol.alive() {
                    continue;
                }
                let center = if rewind {
                    let Some(&(_, _, pos)) = past
                        .patrols
                        .iter()
                        .find(|&&(id, born, _)| id == patrol.id && born == patrol.spawned)
                    else {
                        continue;
                    };
                    if past.saw_patrol(frame.map(), owner, pos) {
                        pos + Point::new(0, 0, HEIGHT / 2)
                    } else {
                        patrol.center()
                    }
                } else {
                    patrol.center()
                };
                segment.intersect::<HULL>(center, RADIUS, HEIGHT / 2, Target::Patrol(i));
            }
        }
        let lamps = self.lamps.along(from, end) & !frame.broken_lights;
        for i in indices(lamps.into()) {
            let light = frame.map().lights[i].pos;
            segment.intersect::<HULL>(light, LIGHT_RADIUS, LIGHT_RADIUS, Target::Light(i));
        }
        segment.hit
    }
}
