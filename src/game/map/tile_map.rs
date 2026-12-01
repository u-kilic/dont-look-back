use crate::game::map::tile::{BreakableState, MysteryLootType, BreakableTile, Tile, TileDeco, UnbreakableTile};
use serde::Deserialize;

pub const TILE_SIZE: u32 = 16;
//13 x 20 tiles could be a good window

#[derive(Deserialize)]
pub struct TileMap {
    pub width: u32,  //minimum of screen width/tile_size
    pub height: u32, //always the same
    //background: BackgroundEnum
    pub tiles: Vec<Tile>,
    pub tiles_deco: Vec<Tile>,
}

#[derive(Deserialize)]
pub struct TileMapID {
    pub width: u32,  //minimum of screen width/tile_size
    pub height: u32, //always the same
    pub tiles: Vec<u8>,
    pub tiles_deco: Vec<u8>,
}

//pub fn ReadMapToTileMap (tile_map_id: TileMapID) -> TileMap {} // todo
