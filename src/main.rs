use crate::game::map::{coordinate_system::tile_map_to_cosy, tile_map::read_file_to_tile_map};

mod game;

fn main() {
    println!("Hello, world!");
    assert!(
        std::path::Path::new("assets_maps/test_map.json").exists(),
        "Map file not found!"
    );
    let read_map = read_file_to_tile_map("assets_maps/test_map.json");
    match read_map {
        Ok(map) => tile_map_to_cosy(map),
        Err(e) => println!("error while reading map: {e:?}"),
    }
}
