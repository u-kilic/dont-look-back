use crate::game::map::tile::{Tile, TileDeco};

# [allow(dead_code)]
pub struct TileMap {
    width: u32,
    height: u32,
    tiles: Vec<Tile>,
    tiles_deco: Vec<TileDeco>,
}
