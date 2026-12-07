use crate::game::map::tile::{Tile, TileDeco};
use serde::Deserialize;

pub const TILE_SIZE: u32 = 16; // random number, we'll have to see what looks best
//13 x 20 tiles could be a good minimum window

#[allow(dead_code)] // for now, because it will be used in the future
#[derive(Deserialize)]
pub struct TileMap {
    pub width: u32, //minimum: (screen width/tile_size)
    pub height: u32,
    //background: BackgroundEnum
    pub tiles: Vec<Tile>,
    pub tiles_deco: Vec<TileDeco>,
}

pub fn read_file_to_tile_map(tile_map_filename: &str) -> Result<TileMap, MapError> {
    // read file
    let content = std::fs::read_to_string(tile_map_filename)?;

    // parse
    let tile_map: TileMap = serde_json::from_str(&content)?;

    if tile_map.width == 0 || tile_map.height == 0 {
        return Err(MapError::InvalidDimensions);
    }
    let expected_count = (tile_map.width as usize) * (tile_map.height as usize);
    if tile_map.tiles.len() != expected_count {
        return Err(MapError::InvalidTileCount);
    }

    Ok(tile_map)
}


#[derive(Debug, thiserror::Error)]
pub enum MapError {
    #[error("File error: {0}")]
    Io(#[from] std::io::Error),

    #[error("JSON parsing error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("Invalid map dimensions")]
    InvalidDimensions,

    #[error("Invalid tile count")]
    InvalidTileCount,

    #[error("Invalid tile ID: {0}")]
    InvalidTileId(u8),
}
