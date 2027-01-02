use serde::{Deserialize, Serialize};

use crate::game::map::position::{Position, XGame, YGame};

#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
pub struct Hitbox {
    pub x_min: XGame,
    pub y_min: YGame,
    pub x_max: XGame,
    pub y_max: YGame,
}

//TODO: once movement gets implemented, edit collision checkers to check before the collision? or fix after?
impl Hitbox {
    pub fn new(x_min: XGame, x_max: XGame, y_min: YGame, y_max: YGame) -> Self {
        Hitbox {
            x_min,
            y_min,
            x_max,
            y_max,
        }
    }

    fn collides_with(self: &Hitbox, h: &Hitbox) -> bool {
        self.x_min < h.x_max && self.x_max > h.x_min && self.y_min < h.y_max && self.y_max > h.y_min
    }

    pub fn collision_from(self: &Hitbox, h: &Hitbox) -> Option<Side> {
        if !self.collides_with(h) {
            return None;
        } else {
            let distances: [(Side, f32); 4] = [
                (Side::Left, self.x_max - h.x_min),
                (Side::Right, h.x_max - self.x_min),
                (Side::Down, self.y_max - h.y_min),
                (Side::Up, h.y_max - self.y_min),
            ];
            distances.into_iter().min_by(|a, b| a.1.total_cmp(&b.1)); // returns the Side with the lowest distance from the "surface"
        }
        None
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Left,
    Right,
    Up,
    Down,
}

impl Side {
    pub fn reverse(self) -> Side {
        match self {
            Self::Down => Self::Up,
            Self::Up => Self::Down,
            Self::Left => Self::Right,
            Self::Right => Self::Left,
        }
    }
}

pub fn hbox_from(p: Position, w: XGame, h: YGame) -> Hitbox {
    Hitbox {
        x_min: p.x(),
        y_min: p.y(),
        x_max: p.x() + w,
        y_max: p.y() + h,
    }
}
