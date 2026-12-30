use super::SimTunables;
use crate::{MapObstacle, Player, Position, UP};

const WALK_DELTAS: [[(i32, i32); 8]; 8] = [
    [
        (-6, 0),
        (-10, 0),
        (-7, 1),
        (-8, -3),
        (-5, -2),
        (-8, -1),
        (-9, 3),
        (-6, 2),
    ],
    [
        (7, 0),
        (10, 0),
        (6, 1),
        (8, -3),
        (5, -2),
        (9, -1),
        (8, 3),
        (6, 2),
    ],
    [
        (1, -4),
        (2, -10),
        (-1, -8),
        (-2, -4),
        (-1, -4),
        (-2, -10),
        (1, -8),
        (2, -4),
    ],
    [
        (-1, 11),
        (-2, 6),
        (1, 2),
        (2, 7),
        (1, 11),
        (2, 6),
        (-1, 2),
        (-2, 7),
    ],
    [
        (-7, 0),
        (-10, 0),
        (-7, 1),
        (-7, -3),
        (-5, -2),
        (-10, -1),
        (-8, 3),
        (-5, 2),
    ],
    [
        (7, 0),
        (10, 0),
        (6, 1),
        (8, -3),
        (5, -2),
        (9, -1),
        (8, 3),
        (6, 2),
    ],
    [
        (1, -4),
        (2, -10),
        (-1, -8),
        (-2, -4),
        (-1, -4),
        (-2, -10),
        (1, -8),
        (2, -4),
    ],
    [
        (0, 11),
        (-4, 6),
        (2, 2),
        (2, 7),
        (2, 11),
        (0, 6),
        (0, 2),
        (-2, 7),
    ],
];

const BODY_ANCHORS: [[(i32, i32); 8]; 8] = [
    [
        (28, 49),
        (30, 49),
        (31, 49),
        (32, 49),
        (29, 49),
        (26, 50),
        (25, 51),
        (29, 52),
    ],
    [
        (26, 49),
        (23, 49),
        (22, 49),
        (22, 49),
        (25, 49),
        (28, 50),
        (27, 51),
        (25, 52),
    ],
    [
        (17, 42),
        (17, 40),
        (17, 40),
        (17, 45),
        (17, 42),
        (17, 39),
        (17, 39),
        (16, 44),
    ],
    [
        (39, 48),
        (39, 43),
        (39, 46),
        (39, 49),
        (39, 48),
        (39, 43),
        (39, 45),
        (39, 49),
    ],
    [
        (27, 49),
        (30, 49),
        (31, 49),
        (32, 49),
        (28, 49),
        (25, 50),
        (26, 51),
        (29, 52),
    ],
    [
        (26, 49),
        (23, 49),
        (22, 49),
        (22, 49),
        (25, 49),
        (28, 50),
        (27, 51),
        (25, 52),
    ],
    [
        (14, 42),
        (14, 40),
        (14, 40),
        (14, 45),
        (14, 42),
        (14, 39),
        (14, 39),
        (13, 44),
    ],
    [
        (41, 48),
        (40, 43),
        (42, 46),
        (41, 49),
        (41, 48),
        (40, 43),
        (42, 45),
        (41, 49),
    ],
];

const WEAPON_GEOMETRY: [[(i32, i32, i32, i32); 4]; 6] = [
    [
        (36, 26, 41, 34),
        (3, 26, 41, 34),
        (4, 34, 37, 39),
        (28, 3, 37, 39),
    ],
    [
        (52, 11, 56, 23),
        (8, 22, 56, 23),
        (7, 39, 33, 45),
        (24, 1, 33, 45),
    ],
    [
        (14, 26, 18, 40),
        (3, 32, 18, 40),
        (14, 13, 46, 21),
        (27, 3, 46, 21),
    ],
    [
        (13, 26, 17, 38),
        (3, 30, 17, 38),
        (7, 6, 39, 13),
        (27, 2, 39, 13),
    ],
    [
        (48, 8, 54, 20),
        (11, 19, 54, 20),
        (7, 39, 33, 45),
        (24, 3, 33, 45),
    ],
    [
        (49, 15, 53, 27),
        (8, 26, 53, 27),
        (7, 38, 33, 44),
        (24, 1, 33, 44),
    ],
];

impl Position {
    pub fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }

    pub fn offset(self, x: i32, y: i32) -> Self {
        Self::new(self.x.saturating_add(x), self.y.saturating_add(y))
    }

    pub fn rect(self, width: i32, height: i32) -> MapObstacle {
        let corner = self.offset(width, height);
        MapObstacle {
            x1: self.x,
            y1: self.y,
            x2: corner.x,
            y2: corner.y,
        }
    }
}

impl MapObstacle {
    pub fn contains(&self, other: Self) -> bool {
        self.x1 <= other.x1 && self.y1 <= other.y1 && self.x2 >= other.x2 && self.y2 >= other.y2
    }

    pub fn overlaps(&self, other: Self) -> bool {
        self.x1.max(other.x1) < self.x2.min(other.x2)
            && self.y1.max(other.y1) < self.y2.min(other.y2)
    }

    pub fn union(self, other: Self) -> Self {
        Self {
            x1: self.x1.min(other.x1),
            y1: self.y1.min(other.y1),
            x2: self.x2.max(other.x2),
            y2: self.y2.max(other.y2),
        }
    }

    pub fn origin(self) -> Position {
        Position::new(self.x1, self.y1)
    }

    pub fn center(self) -> Position {
        self.origin()
            .offset((self.x2 - self.x1) / 2, (self.y2 - self.y1) / 2)
    }

    pub fn expand(self, margin: i32) -> Self {
        Self {
            x1: self.x1 - margin,
            y1: self.y1 - margin,
            x2: self.x2 + margin,
            y2: self.y2 + margin,
        }
    }
}

impl Player {
    pub fn is_vampire(&self) -> bool {
        (32..36).contains(&self.id)
    }

    pub fn is_roaming(&self) -> bool {
        (32..40).contains(&self.id)
    }

    pub fn is_bot(&self) -> bool {
        self.id >= 4
    }

    pub fn quip_index(&self) -> u8 {
        match self.id & 3 {
            0 if self.is_bot() => 3,
            index => index,
        }
    }

    pub fn body_track(&self) -> u32 {
        0x100c4 + 2 * ((self.facing_dir as u32 + 1) & 3) + self.is_vampire() as u32
    }

    fn direction_index(&self) -> usize {
        (self.facing_dir & 3) as usize + 4 * (self.is_vampire() as usize)
    }

    pub(super) fn walk_delta(&self) -> (i32, i32) {
        WALK_DELTAS[self.direction_index()][(self.steps % 8) as usize]
    }

    pub fn body_origin(&self) -> Position {
        let origin = self.pos.offset(-27, -31);
        if self.facing_dir < UP {
            origin.offset(0, self.sway)
        } else {
            origin.offset(self.sway, 0)
        }
    }

    pub fn animation_anchor(&self) -> Position {
        let (x, y) = BODY_ANCHORS[self.direction_index()][(self.walk_frame & 7) as usize];
        self.body_origin().offset(x, y)
    }

    fn weapon_geometry(&self) -> (i32, i32, i32, i32) {
        WEAPON_GEOMETRY[self.weapon as usize][(self.facing_dir & 3) as usize]
    }

    pub fn weapon_origin(&self) -> Position {
        let (x, y, _, _) = self.weapon_geometry();
        self.animation_anchor().offset(-x, -y)
    }

    pub fn bounds(&self) -> MapObstacle {
        let (_, _, w, h) = self.weapon_geometry();
        self.body_origin()
            .rect(55, 62)
            .union(self.weapon_origin().rect(w, h))
    }

    pub fn hitbox(&self) -> MapObstacle {
        self.hitbox_with(SimTunables::default())
    }

    pub(crate) fn hitbox_with(&self, t: SimTunables) -> MapObstacle {
        self.pos
            .offset(-t.player_w / 2, 31 - t.player_h)
            .rect(t.player_w, t.player_h)
    }
}
