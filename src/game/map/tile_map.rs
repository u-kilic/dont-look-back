use crate::{entity::{collision::{Collidable, CollisionType::{self, TileC}}, destroyable::Destroyable, hitbox::{Hitbox, Side, hbox_from}}, game::map::{position::{Position, XGame, YGame}, tile::{
    BreakableTile::MysteryLoot,
    Tile::{self, Air, Breakable, Unbreakable},
    TileDeco, UnbreakableTile,
}}, render::render::TILE_SIZE};

use serde::Deserialize;

#[derive(Deserialize)]
pub struct TileMap {
    pub width: u32, //minimum: (screen width/tile_size)
    pub height: u32,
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

pub fn print_maps(path_to_map: &str) {
    let map: TileMap = match read_file_to_tile_map(path_to_map) {
        Ok(map) => map,
        Err(e) => {
            println!("Error while reading map: {e}");
            return;
        }
    };

    println!("LEGEND of ASCII maps-test print:");
    println!(". => Air");
    println!("‾ => Bridge (part of unbreakable tiles)");
    println!("# => other unbreakable tiles");
    println!("M => MysteryLoot (part of breakable tiles)");
    println!("X => other breakable tiles");
    println!("DECO: # => Stone, V => Plant, R => Ruins, . => Air");

    println!();
    print!("TILE MAP:");
    for (i, tile) in map.tiles.iter().enumerate() {
        if i % map.width as usize == 0 {
            println!();
        }
        match tile {
            Air => print!("."),
            Breakable {
                tile_type: MysteryLoot(_loot_type),
                state: _,
            } => print!("M"),
            Breakable {
                tile_type: _,
                state: _,
            } => print!("X"),
            Unbreakable(UnbreakableTile::Bridge) => print!("‾"),
            Unbreakable(_unbreakable_type) => print!("#"),
        }
    }
    println!();
    println!();
    print!("TILE MAP DECO:");
    for (i, deco) in map.tiles_deco.iter().enumerate() {
        if i % map.width as usize == 0 {
            println!();
        }

        match deco {
            TileDeco::AirDeco => print!("."),
            TileDeco::Ruins => print!("R"),
            TileDeco::Plant => print!("V"),
            TileDeco::StoneDeco => print!("#"),
        }
    }
    println!();
}

pub fn derive_collidable_tiles(t: &TileMap) -> Vec<(Position, Tile)> {
    let mut collidable_tiles: Vec<(Position, Tile)> = Vec::new();
    for (tpos, tile) in t.tiles.iter().enumerate() {
        if let Tile::Air = tile {
            continue;
        }
        else {
            let x = tpos % t.width as usize;
            let y = tpos / t.width as usize;
            collidable_tiles.push((Position::new(x as XGame * TILE_SIZE, y as YGame * TILE_SIZE), *tile));
        }
    }
    collidable_tiles
}

// look what you made me do
// also this being a possibility is so funny to me
impl Collidable for (Position, Tile) {
    fn collision_type(&self) -> CollisionType {
        TileC(hbox_from(self.0, TILE_SIZE, TILE_SIZE))
    }

    fn get_hitbox(&self) -> Hitbox {
        hbox_from(self.0, TILE_SIZE, TILE_SIZE)
    }

    fn on_collision(&mut self, collider: CollisionType, direction: Side) {
        if let CollisionType::PlayerC = collider && let Side::Up = direction {
            self.1.destroy();
        }
    }
}