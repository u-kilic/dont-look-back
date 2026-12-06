mod menu;
mod sprites;
mod object;
mod player;
mod input;
mod game;
mod render;


use ggez::*;
use ggez::conf::{WindowMode, WindowSetup};
use ggez::{
    event::{self, EventHandler},
    graphics::{self, Canvas, Color},
    input::keyboard::KeyInput,
    winit::keyboard::PhysicalKey,
};

use ggez::{Context, ContextBuilder, GameResult};

use crate::object::creature::*;
use crate::input::input_manager::Action::*;
use crate::input::input_manager::*;
use render::render::{Render, Player};

fn main() {
    let cb = ContextBuilder::new("dont_look_back", "Team 14")
        .window_setup(WindowSetup::default().title("dontlookback").vsync(true))
        .window_mode(WindowMode::default().dimensions(1600.0, 900.0));
       
    let (ctx, event_loop) = cb.build().unwrap();
    let state = Game {
        input_manager: InputManager::new(&ctx),
        render : Render::new(),
        player : Player {
            coordinates: [400.0, 300.0],
        },
    };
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
    input_manager: InputManager,
    render: Render,
    player: Player,   //player for merging with render.rs might be CHANGED
    //pub player:Player,
    //pub tile_map:TileMap,
    //pub pixel_map:PixelMap,
    //pub world:World, //specific gravity, background
    //pub creatures:Vec<Creature>
}

impl Game {
    pub fn new(ctx: &Context) -> Self {
        Game {  
            input_manager: InputManager::new(ctx),
            render: Render::new(),
            player: Player {
                coordinates: [400.0, 300.0],
            },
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


        //render test 
         //self.player.coordinates[0]+=5.0 ;
        

        //has to stand at the end of update
        self.input_manager.end_update();
        Ok(())
    }

    fn draw(&mut self, ctx: &mut Context) -> GameResult {
        
        let mut canvas = Canvas::from_frame(ctx, Color::new(0.0, 0.0, 0.0, 1.0)); //black background for the canvas
        self.render.draw(ctx, &mut canvas, &self.player)?;
        canvas.finish(ctx)
    }
}

struct Image {} //some image type
struct ImageSize {}

