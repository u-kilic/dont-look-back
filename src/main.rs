mod game;
mod menu;
mod sprites;
mod object;
mod player;

use ggez::graphics::Canvas;
use ggez::*;

use crate::game::map::pixels::PixelMap;
use crate::game::map::tiles::*;
use crate::game::world::*;
use crate::player::player::Player;
use crate::object::creature::*;

fn main() {
    let cb = ContextBuilder::new("dont_look_back", "Team 14");
    let (ctx, event_loop) = cb.build().unwrap();
    let state = Game::new();
    let _ = event::run(ctx, event_loop, state);
}

type XGame = u64; // to be used with game pixels
type YGame = u64;

type XTile = u64; // to be used with tiles 
type YTile = u64;

struct Camera {
    // will camera be only sidescrolling? can it move up/down?
    // it should probably be based on GamePixels in terms of x/y

    x_offset:XGame

}



struct Game {
    //pub player:Player,
    //pub tile_map:TileMap,
    //pub pixel_map:PixelMap,
    //pub world:World, //specific gravity, background
    //pub creatures:Vec<Creature>
}

impl Game {
    pub fn new() -> Self {
        Game {  }
    }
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