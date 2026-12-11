mod entity;
mod game;
mod input;
mod menu;
mod sprites;

use ggez::glam::vec2;
use ggez::graphics::Color;
use ggez::*;
use ggez::{
    event::{self},
    graphics::{self, Canvas},
    input::keyboard::KeyInput,
    winit::keyboard::PhysicalKey,
    Context,
    GameResult,
};

use crate::game::gamestate::GameState::*;
use crate::game::gamestate::*;
use crate::game::level::Level;
use crate::game::map::coordinate_system::print_maps;
use crate::input::input_manager::Action::*;
use crate::input::input_manager::*;

fn main() -> GameResult {
    print_maps("assets_maps/test_map.json");
    println!("A");
    let cb = ContextBuilder::new("dont_look_back", "Team 14").window_setup(conf::WindowSetup:: default().vsync(false));
    println!("B");
    let (mut ctx, event_loop) = cb.build()?;
    println!("C");
    let state = Game::new(&mut ctx)?;
    println!("D");
    let _ = event::run(ctx, event_loop, state);
    println!("E");
    Ok(())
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
    //input_manager: InputManager,
    current_level: Option<Level>,
    gamestate: GameState,
    circle: graphics::Mesh,
}

impl Game {
    pub fn new(ctx: &mut Context) -> GameResult<Self> {
        let circle = graphics::Mesh::new_circle(
            ctx,
            graphics::DrawMode::fill(),
            vec2(0., 0.),
            100.0,
            2.0,
            Color::WHITE,
        )?;
        Ok(Game {
            //input_manager: InputManager::default(),
            //input_manager: InputManager::new(ctx),
            gamestate: MainMenu,
            current_level: None,
            circle: circle,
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
            //self.input_manager.handle_key_down(key);
        }
        Ok(())
    }

    fn key_up_event(&mut self, _ctx: &mut Context, input: KeyInput) -> Result<(), ggez::GameError> {
        if let PhysicalKey::Code(key) = input.event.physical_key {
            //self.input_manager.handle_key_up(key);
        }

        Ok(())
    }

    // fn focus_event(&mut self, _ctx: &mut Context, gained: bool) -> Result<(), ggez::GameError> {
    //     //!gained means the player has clicked outside the window
    //     //maybe has to be removed to test
    //     if !gained {
    //         self.input_manager.clear();
    //     }
    //     Ok(())
    // }
    #[allow(unused_variables)]
    fn update(&mut self, ctx: &mut Context) -> GameResult {
        println!("UPDATE");
        //examples:
        // if self.input_manager.is_just_pressed(Jump) {
        //     println!("JUMP");
        // }
        // if self.input_manager.is_down(Left) {
        //     println!("LEFT")
        // }

        // //has to stand at the end of update
        // self.input_manager.end_update();
        println!("UPDATE END");
        Ok(())
    }

    fn draw(&mut self, ctx: &mut Context) -> GameResult{
        println!("DRAW");
        let canvas: Canvas =
            graphics::Canvas::from_frame(ctx, graphics::Color::from([1.0, 0.5, 1.0, 1.0]));
        canvas.finish(ctx)?;
        Ok(())
    }
}
