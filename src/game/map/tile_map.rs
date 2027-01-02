use crate::game::{
    level::{Level, read_file_to_level},
    map::tile::{
        BreakableTile::MysteryLoot,
        Tile::{self, Air, Breakable, Unbreakable},
        TileDeco, UnbreakableTile,
    },
};

use serde::Deserialize;

#[derive(Deserialize)]
pub struct TileMap {
    pub width: u32, //minimum: (screen width/tile_size)
    pub height: u32,
    pub tiles: Vec<Tile>,
    pub tiles_deco: Vec<TileDeco>,
}

pub fn print_maps(path_to_map: &str) {
    let level: Level = match read_file_to_level(path_to_map) {
        Ok(level) => level,
        Err(e) => {
            println!("Error while reading map: {e}");
            return;
        }
    };

    let map = level.tile_map;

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
