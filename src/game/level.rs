use ggez::{Context, GameResult, graphics::Canvas};

use crate::{entity::player::Player, game::map::spawn_end_point::PositionSpawnEnd};

#[allow(dead_code)]
const DEFAULT_GRAVITY: f32 = 1.0;

#[allow(dead_code)]
pub struct Level {
    pub player: Player,
    //pub tile_map: TileMap,
    //pub pixel_map: PixelMap,
    //pub creatures: Vec<Creature>,
    pub gravity: f32, // a multiplier on normal gravity, default 1
    //pub background: Image,
    pub spawn_end_point: PositionSpawnEnd,
}

// #[allow(dead_code)]
// /// way simpler Level struct for early stages of the game
// pub struct TestLevel {
//     pub player: Player,
//     pub gravity: f32, // a multiplier on normal gravity, default 1
//     pub spawn_end_point: PositionSpawnEnd,
// }

// impl TestLevel {
//     pub fn new(gravity: f32, spawn_end_point: PositionSpawnEnd) -> Self {
//         TestLevel {
//             player: Player::spawn_new(spawn_end_point.spawn_point, gravity),
//             gravity,
//             spawn_end_point,
//         }
//     }
// }

#[allow(dead_code)]
impl Level {
    pub fn new(
        //tile_map: TileMap,
        //pixel_map: PixelMap,
        //creatures: Vec<Creature>,
        gravity: f32,
        //background: Image,
        spawn_end_point: PositionSpawnEnd,
    ) -> Self {
        Level {
            player: Player::spawn_new(spawn_end_point.spawn_point, gravity),
            //tile_map,
            //pixel_map, // this will change later to an auto-generate
            //creatures,
            gravity,
            //background,
            spawn_end_point,
        }
    }

    #[allow(unused_variables)]
    /// Updates the current level and handles user interactions
    pub fn update(&mut self, cxt: &mut Context) -> GameResult {
        Ok(())
    }

    #[allow(unused_variables)]
    /// Renders the current level
    pub fn draw(&mut self, cxt: &mut Context, canvas: &mut Canvas) -> GameResult {
        Ok(())
    }
}
