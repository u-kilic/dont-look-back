mod entity;
mod game;
mod menu;
mod player;
mod sprites;
mod input;


use ggez::*;
use ggez::{
    event::{self, EventHandler},
    graphics::{self, Canvas, Color},
    input::keyboard::KeyInput,
    winit::keyboard::PhysicalKey,
};

use crate::entity::creature::*;
use crate::game::gamestate::GameState::*;
use crate::game::gamestate::*;
use crate::game::level::Level;
use crate::game::map::tile_map::{self, TileMap};
use crate::player::player::Player;
use crate::entity::creature::*;
use crate::input::input_manager::Action::*;
use crate::input::input_manager::*;

fn main() {
    let cb = ContextBuilder::new("dont_look_back", "Team 14");
    let (ctx, event_loop) = cb.build().unwrap();
    let state = Game::new(&ctx);
    let _ = event::run(ctx, event_loop, state);
}

type XGame = f32; // to be used with game pixels
type YGame = f32;

# [allow(dead_code)]
type XTile = u64; // to be used with tiles 
# [allow(dead_code)]
type YTile = u64;

# [allow(dead_code)]
struct Camera {
    // will camera be only sidescrolling? can it move up/down?
    // it should probably be based on GamePixels in terms of x/y
    x_offset: XGame,
}

# [allow(dead_code)]
struct Game {
    input_manager: InputManager,
    current_level: Option<Level>,
    gamestate: GameState,
}

impl Game {
    pub fn new(ctx: &Context) -> Self {
        Game {  
            input_manager: InputManager::new(ctx),
            gamestate: MainMenu,
            current_level: None,
        }
    }
}

impl ggez::event::EventHandler for Game {

    fn key_down_event(&mut self, _ctx: &mut Context, input: KeyInput, repeated: bool) -> Result<(), ggez::GameError> {

        if !repeated && let PhysicalKey::Code(key) = input.event.physical_key {
                self.input_manager.handle_key_down(key);
        }

        Ok(())
    }

    fn key_up_event(&mut self, _ctx: &mut Context, input: KeyInput) -> Result<(), ggez::GameError> {

        if let PhysicalKey::Code(key) = input.event.physical_key {
                self.input_manager.handle_key_up(key);
        }

        Ok(())
    }

    fn focus_event(&mut self, _ctx: &mut Context, gained: bool) -> Result<(), ggez::GameError> {
        //!gained means the player has clicked outside the window
        //maybe has to be removed to test
        if !gained {
            self.input_manager.clear();
        }
        Ok(())
    }
    fn update(&mut self, ctx: &mut Context) -> Result<(), GameError> {

        
        //examples:
        if self.input_manager.is_just_pressed(Jump) {
            println!("JUMP");
        }
        if self.input_manager.is_down(Left) {
            println!("LEFT")
        }
         
        

        //has to stand at the end of update
        self.input_manager.end_update();
        Ok(())
    }

    fn draw(&mut self, ctx: &mut Context) -> Result<(), GameError> {
        let mut canvas: Canvas =
            graphics::Canvas::from_frame(ctx, graphics::Color::from([1.0, 0.5, 1.0, 1.0]));
        canvas.finish(ctx)
    }
}