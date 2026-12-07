use ggez::graphics::Image;

use crate::{
    entity::creature::{Creature},
    game::map::{pixels::PixelMap, tile_map::TileMap},
    player::player::Player,
};
# [allow(dead_code)]
pub struct Level {
    pub player: Player,
    pub tile_map: TileMap,
    pub pixel_map: PixelMap,
    pub creatures: Vec<Creature>,
    pub specific_gravity: f32, // a multiplier on normal gravity, default 1
    pub background: Image,
}

# [allow(dead_code)]
impl Level {
    pub fn new(
        tile_map: TileMap,
        pixel_map: PixelMap,
        creatures: Vec<Creature>,
        specific_gravity: f32,
        background: Image,
    ) -> Self {
        Level {
            player: Player::new(),
            tile_map,
            pixel_map, // this will change later to an auto-generate
            creatures,
            specific_gravity,
            background,
        }
    }
}
