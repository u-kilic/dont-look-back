use crate::game::map::{coordinate_system::print_maps};

mod game;

fn main() {
    print_maps("assets_maps/test_map.json");
}
