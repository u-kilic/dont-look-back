pub type XGame = f32; // to be used with game pixels
pub type YGame = f32;

type XTile = u32; // to be used with tiles 
type YTile = u32;

#[derive(Clone, Copy, PartialEq)]
/// use for any floating point coordinates
pub struct Position {
    x: XGame,
    y: YGame,
}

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

#[allow(dead_code)]
pub struct TilePosition {
    // can perhaps be removed as well as TileMapPosi
    // only first quadrand needed for now -> unsigned, (0,0) is in the top left corner
    x: XTile,
    y: YTile,
}

impl TilePosition {
    pub fn new(x: XTile, y: YTile) -> Self {
        Self { x, y }
    }

    pub fn x(&self) -> XTile {
        self.x
    }
}
