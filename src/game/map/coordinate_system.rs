use crate::game::map::{tile::Tile::{self, Breakable, Air, Unbreakable}, tile_map::{TILE_SIZE, TileMap}};

pub struct Position {
    // only first quadrand needed, (0,0) is in the top right corner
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

fn print_iterate_tile_array(tile_array: Vec<Tile>, width: u32){
    let mut elem_in_row_count: u32 = 0;
    let mut row_count: u32 = 0;

    for tile in tile_array{
        let tile_position = Position {
            x: elem_in_row_count * TILE_SIZE,
            y: row_count * TILE_SIZE,
        };

        test_print(tile, tile_position);

        if elem_in_row_count == width {
            elem_in_row_count = 0;
            row_count += 1;
        } else {
            elem_in_row_count += 1;
        }
    }
}

fn test_print(tile: Tile, pos: Position) {
    if pos.x == 0 {
        println!("");
    }
    match tile {
        Air => print!("."),
        Breakable { tile_type, state } => print!("X"),
        Unbreakable(unbreakable_type) => print!("#"),
    }
}