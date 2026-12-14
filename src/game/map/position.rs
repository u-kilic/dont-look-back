pub type XGame = f32; // to be used with game pixels
pub type YGame = f32;

type XTile = u32; // to be used with tiles 
type YTile = u32;

#[derive(Clone, Copy)]
/// use for any floating point coordinates
pub struct Position {
    x: XGame,
    y: YGame,
}

#[allow(dead_code)]
pub struct TilePosition {
    // only first quadrand needed for now -> unsigned, (0,0) is in the top left corner
    x: XTile,
    y: YTile,
}

#[allow(dead_code)]
impl Position {
    pub fn new(x: XGame, y: YGame) -> Self {
        Self { x, y }
    }

    pub fn get_x(&self) -> XGame {
        self.x
    }

    pub fn get_y(&self) -> YGame {
        self.y
    }

    /// Returns both coordinates
    pub fn get_position(&self) -> (XGame, YGame) {
        (self.x, self.y)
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
    pub fn move_by(&mut self, dx: f32, dy: f32) {
        self.x += dx;
        self.y += dy;
    }

    pub fn reached_finish_line(position_current: Self, finish_line: XGame) -> bool {
        Self::get_x(&position_current) >= finish_line
    }
}

impl TilePosition {
    pub fn new(x: XTile, y: YTile) -> Self {
        Self { x, y }
    }

    pub fn get_x(&self) -> XTile {
        self.x
    }
}
