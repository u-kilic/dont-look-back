use serde::Deserialize;

pub type XGame = f32; // to be used with game pixels
pub type YGame = f32;

#[derive(Clone, Copy, PartialEq, Deserialize)]
/// use for any floating point coordinates
pub struct Position {
    x: XGame,
    y: YGame,
}

pub type RelativePosition = Position; // from 0.0 to 1.0

#[allow(dead_code)]
impl Position {
    pub fn new(x: XGame, y: YGame) -> Self {
        Self { x, y }
    }

    pub fn x(&self) -> XGame {
        self.x
    }

    pub fn y(&self) -> YGame {
        self.y
    }

    pub fn pos_arr(&self) -> [f32; 2] {
        [self.x, self.y]
    }

    pub fn set_x(&mut self, x: XGame) {
        self.x = x;
    }

    pub fn set_y(&mut self, y: YGame) {
        self.y = y;
    }

    /// Sets the position to new coordinates
    pub fn set_position(&mut self, x: XGame, y: YGame) {
        self.x = x;
        self.y = y;
    }

    /// Changes the position by the given offsets
    pub fn move_by(&mut self, dx: XGame, dy: YGame) {
        self.x += dx;
        self.y += dy;
    }
}
