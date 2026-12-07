use crate::game::map::{
    tile::{
        BreakableTile::MysteryLoot,
        Tile::{self, Air, Breakable, Unbreakable},
        TileDeco, UnbreakableTile,
    },
    tile_map::{TILE_SIZE, TileMap, read_file_to_tile_map},
};

#[allow(dead_code)] // for now, because y will be used in the future
pub struct Position {
    // only first quadrand needed for now -> unsigned, (0,0) is in the top right corner
    x: u32,
    y: u32,
}

#[allow(dead_code)]
pub struct TileMapPosi {
    pub width: u32,
    pub height: u32,
    pub p_tiles: Vec<(Tile, Position)>,
    pub p_tiles_deco: Vec<(TileDeco, Position)>,
}

impl From<TileMap> for TileMapPosi {
    fn from(map: TileMap) -> Self {
        TileMapPosi {
            width: map.width,
            height: map.height,
            p_tiles: vec_to_position_vec(map.tiles, map.width),
            p_tiles_deco: vec_to_position_vec(map.tiles_deco, map.width),
        }
    }
}

fn vec_to_position_vec<T>(vector: Vec<T>, width: u32) -> Vec<(T, Position)> {
    let mut elem_in_row_count: u32 = 0;
    let mut row_count: u32 = 0;
    let mut posi_vec: Vec<(T, Position)> = vec![];

    for elem in vector {
        let elem_position = Position {
            x: elem_in_row_count * TILE_SIZE,
            y: row_count * TILE_SIZE,
        };

        posi_vec.push((elem, elem_position));

        if elem_in_row_count == width - 1 {
            elem_in_row_count = 0;
            row_count += 1;
        } else {
            elem_in_row_count += 1;
        }
    }
    posi_vec
}

pub fn print_maps(path_to_map: &str) {
    let posi_map = match to_map_posi(path_to_map) {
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
    for elem in posi_map.p_tiles {
        if elem.1.x == 0 {
            println!()
        }
        match elem.0 {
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
    for elem in posi_map.p_tiles_deco {
        if elem.1.x == 0 {
            println!()
        }
        match elem.0 {
            TileDeco::AirDeco => print!("."),
            TileDeco::Ruins => print!("R"),
            TileDeco::Plant => print!("V"),
            TileDeco::StoneDeco => print!("#"),
        }
    }
    println!();
}

pub fn to_map_posi(path_to_map: &str) -> Result<TileMapPosi, Box<dyn std::error::Error>> {
    assert!(
        std::path::Path::new("assets_maps/test_map.json").exists(),
        "Map file not found!"
    );
    let read_map = read_file_to_tile_map(path_to_map)?;

    Ok(TileMapPosi::from(read_map))
}
