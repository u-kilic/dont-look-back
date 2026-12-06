mod game;
mod menu;
mod sprites;
mod entity;
mod player;

use ggez::graphics::Canvas;
use ggez::*;

use crate::entity::creature::*;
use crate::game::map::tile_map::{self, TileMap};
use crate::game::map::pixels::*;
use crate::game::level::World;
use crate::player::player::Player;

fn main() {
    let cb = ContextBuilder::new("dont_look_back", "Team 14");
    let (ctx, event_loop) = cb.build().unwrap();
    let state = Game::new();
    let _ = event::run(ctx, event_loop, state);
}

type XGame = f32; // to be used with game pixels
type YGame = f32;

type XTile = u64; // to be used with tiles 
type YTile = u64;

struct Camera {
    // will camera be only sidescrolling? can it move up/down?
    // it should probably be based on GamePixels in terms of x/y

    x_offset:XGame

}


impl ggez::event::EventHandler for Game {
    fn update(&mut self, ctx: &mut Context) -> Result<(), GameError> {
        
        Ok(())
    }

    fn draw(&mut self, ctx: &mut Context) -> Result<(), GameError> {
        let mut canvas:Canvas = graphics::Canvas::from_frame(
            ctx,
            graphics::Color::from([1.0, 0.5, 1.0, 1.0]),
        );
        canvas.finish(ctx)
    }
}

struct Image {} //some image type
struct ImageSize {}