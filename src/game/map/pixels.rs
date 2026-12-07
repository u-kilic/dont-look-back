use crate::{XGame, YGame};

#[allow(dead_code)]
pub struct PixelMap {
    pub pixels: Box<[GamePixel]>,
}

#[allow(dead_code)]
pub struct GamePixel {
    //this is useless and should be removed tbh (it's mine)
    x: XGame,
    y: YGame,
}
