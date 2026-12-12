mod entity;
mod game;
mod input;
mod menu;
mod sprites;
mod render;

use ggez::*;
use ggez::{
    event::{self},
    graphics::{self},
    input::keyboard::KeyInput,
    winit::keyboard::PhysicalKey,
};

use crate::game::gamestate::GameState::*;
use crate::game::gamestate::*;
use crate::game::level::Level;
use crate::game::map::coordinate_system::print_maps;
use crate::input::input_manager::Action::*;
use crate::input::input_manager::*;
use crate::render::render::Render;

fn main() -> GameResult {
    print_maps("assets_maps/test_map.json");
    let cb = ContextBuilder::new("dont_look_back", "Team 14");
    let (ctx, event_loop) = cb.build()?;
    let state = Game::new(&ctx)?;
    event::run(ctx, event_loop, state)
}

type XGame = f32; // to be used with game pixels
type YGame = f32;

#[allow(dead_code)]
type XTile = u64; // to be used with tiles 
#[allow(dead_code)]
type YTile = u64;

#[allow(dead_code)]
struct Camera {
    // will camera be only sidescrolling? can it move up/down?
    // it should probably be based on GamePixels in terms of x/y
    x_offset: XGame,
}

#[allow(dead_code)]
struct Game {
    input_manager: InputManager,
    current_level: Option<Level>,
    gamestate: GameState,
    render: Render,
}

impl Game {
    pub fn new(ctx: &Context) -> GameResult<Self> {
        Ok(Game {
            input_manager: InputManager::new(ctx),
            gamestate: MainMenu,
            current_level: None,
            render: Render::new(ctx)?,
    
        })
    }
}

impl ggez::event::EventHandler for Game {
    fn key_down_event(
        &mut self,
        _ctx: &mut Context,
        input: KeyInput,
        repeated: bool,
    ) -> Result<(), ggez::GameError> {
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
    #[allow(unused_variables)]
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
        let mut canvas =
            graphics::Canvas::from_frame(ctx, graphics::Color::from([1.0, 0.5, 1.0, 1.0]));


        if let Some(level) = &self.current_level {
            self.render.draw(&mut canvas, &level.tile_map);
        }

        canvas.finish(ctx)
    }
}
