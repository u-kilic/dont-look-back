use crate::Image;

pub struct TileMap {
    pub tiles:Box<[Option<Tile>]>,
    pub size:u64
}

pub struct Tile {
    breakable:bool,
    phase_up:bool, //does the block let you jump up through it
    image:Image
}