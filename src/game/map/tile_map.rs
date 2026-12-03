use crate::game::map::tile::{Tile, TileDeco};
use serde::Deserialize;

#[derive(Debug, thiserror::Error)]
pub enum MapError {
    #[error("File error: {0}")]
    Io(#[from] std::io::Error),

    #[error("JSON parsing error: {0}")]
    Json(#[from] serde_json::Error),
}

pub const TILE_SIZE: u32 = 16;
//13 x 20 tiles could be a good minimum window

#[allow(dead_code)] // for now, because it will be used in the future
#[derive(Deserialize)]
pub struct TileMap {
    pub width: u32,  //minimum: (screen width/tile_size)
    pub height: u32, 
    //background: BackgroundEnum
    pub tiles: Vec<Tile>,
    pub tiles_deco: Vec<TileDeco>,
}

#[derive(Deserialize)]
pub struct TileMapID {
    pub width: u32,  //minimum of screen width/tile_size
    pub height: u32, //always the same
    pub tiles: Vec<u8>,
    pub tiles_deco: Vec<u8>,
}

pub fn read_file_to_tile_map (tile_map_filename: &str) -> Result<TileMap, MapError> {    
    // Datei einlesen
    let content = std::fs::read_to_string(tile_map_filename)?;
    println!("File successfully read!");

    // JSON parsen
    let id_tile_map: TileMapID = serde_json::from_str(&content)?;
    println!("JSON successfully parsed!");
    
    let tile_map = TileMap {
        width: id_tile_map.width,
        height: id_tile_map.height,
        tiles: id_tile_map.tiles.into_iter().map(Tile::from).collect(),
        tiles_deco: id_tile_map.tiles_deco.into_iter().map(TileDeco::from).collect(),
    };
    
    Ok(tile_map)
} 
