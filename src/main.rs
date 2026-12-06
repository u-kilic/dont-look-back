mod entity;
mod game;
mod menu;
mod player;
mod sprites;

use ggez::graphics::Canvas;
use ggez::*;

use crate::entity::creature::*;
use crate::game::gamestate::GameState::*;
use crate::game::gamestate::*;
use crate::game::level::*;
use crate::game::map::tile_map::{self, TileMap};
use crate::player::player::Player;

fn main() {
    let cb = ContextBuilder::new("dont_look_back", "Team 14");
    let (ctx, event_loop) = cb.build().unwrap();
    let game = Game::new();
    let _ = event::run(ctx, event_loop, game);
}

type XGame = f32; // to be used with game pixels
type YGame = f32;

type XTile = u64; // to be used with tiles 
type YTile = u64;

struct Camera {
    // will camera be only sidescrolling? can it move up/down?
    // it should probably be based on GamePixels in terms of x/y
    x_offset: XGame,
}

struct Game {
    current_level: Option<Level>,
    gamestate: GameState,
}

impl Game {
    fn new() -> Self {
        Game {
            current_level: Option::None,
            gamestate: MainMenu,
        }
    }
}

impl ggez::event::EventHandler for Game {
    fn update(&mut self, ctx: &mut Context) -> Result<(), GameError> {
        Ok(())
    }

    fn draw(&mut self, ctx: &mut Context) -> Result<(), GameError> {
        let mut canvas: Canvas =
            graphics::Canvas::from_frame(ctx, graphics::Color::from([1.0, 0.5, 1.0, 1.0]));
        canvas.finish(ctx)
    }
}
