use crate::game::map::{
    tile::{
        BreakableTile::MysteryLoot,
        Tile::{self, Air, Breakable, Unbreakable},
        UnbreakableTile,
    },
    tile_map::{TILE_SIZE, TileMap},
};

#[allow(dead_code)] // for now, because it will be used in the future
pub struct Position {
    // only first quadrand needed for now, (0,0) is in the top right corner
    x: u32,
    y: u32,
}

// pub struct TilePosition{
//     pos: Position,
//     tile: Tile,
// }
pub fn tile_map_to_cosy(tile_map: TileMap) {
    print_iterate_tile_array(tile_map.tiles, tile_map.width);
    //print_iterate_tile_array(tiles_deco); // the print test is for Tiles not TileDecos
}

fn print_iterate_tile_array(tile_vec: Vec<Tile>, width: u32) {
    let mut elem_in_row_count: u32 = 0;
    let mut row_count: u32 = 0;

    println!("LEGEND of ASCII map test print (TileDeco map is not printed!):");
    println!(". => Air");
    println!("‾ => Bridge (part of unbreakable tiles)");
    println!("# => other unbreakable tiles");
    println!("M => MysteryLoot (part of breakable tiles)");
    println!("X => other breakable tiles");

    for tile in tile_vec {
        let tile_position = Position {
            x: elem_in_row_count * TILE_SIZE,
            y: row_count * TILE_SIZE,
        };

        test_print(tile, tile_position);

        if elem_in_row_count == width - 1 {
            elem_in_row_count = 0;
            row_count += 1;
        } else {
            elem_in_row_count += 1;
        }
    }
}

fn test_print(tile: Tile, pos: Position) {
    if pos.x == 0 {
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
