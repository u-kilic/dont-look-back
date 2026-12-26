use ggez::{Context, GameResult, graphics::Canvas};

use crate::{
    Game,
    entity::player::Player,
    game::{
        gamestate::GameState,
        map::{spawn_end_point::PositionSpawnEnd, tile_map::TileMap},
    },
};

#[allow(dead_code)]
const DEFAULT_GRAVITY: f32 = 1.0;

#[allow(dead_code)]
pub struct Level {
    pub player: Player,
    pub tile_map: TileMap,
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
        tile_map: TileMap,
        //pixel_map: PixelMap,
        //creatures: Vec<Creature>,
        gravity: f32,
        //background: Image,
        spawn_end_point: PositionSpawnEnd,
    ) -> Self {
        Level {
            player: Player::spawn_new(spawn_end_point.spawn_point, gravity),
            tile_map,
            //pixel_map, // this will change later to an auto-generate
            //creatures,
            gravity,
            //background,
            spawn_end_point,
        }
    }
}

impl Game {
    #[allow(unused_variables)]
    /// Updates the current level and handles user interactions
    pub fn update_current_level(&mut self, ctx: &mut Context) -> GameResult {
        let (window_width, window_height) = ctx.gfx.drawable_size();

        self.current_level
            .player
            .update(window_height, window_width, &self.input_manager);

        //has to stand at the end of update
        self.input_manager.end_update();

        if self
            .current_level
            .spawn_end_point
            .reached_finish_line(self.current_level.player.position())
        {
            self.gamestate = GameState::WonLevel;
        }
        Ok(())
    }

    #[allow(unused_variables)]
    /// Renders the current levelS
    pub fn draw_current_level(&mut self, ctx: &mut Context, canvas: &mut Canvas) -> GameResult {
        // tiles first (bottom layer), then the player on top
        // self.render.draw(canvas, &self.current_level.tile_map);
        let _ = self.current_level.player.draw(ctx, canvas);
        Ok(())
    }
}
