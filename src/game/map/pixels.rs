use crate::{XGame, YGame};

pub struct PixelMap {
    pub pixels: Box<[GamePixel]>,
}

pub struct GamePixel {
    x: XGame,
    y: YGame,
}
