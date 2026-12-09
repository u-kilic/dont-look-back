mod input;
mod menu;
mod object;
mod player;
mod sprites;

use ggez::*;
use ggez::{
    event::{self, EventHandler},
    graphics::{self, Canvas, Color},
    input::keyboard::KeyInput,
    winit::keyboard::PhysicalKey,
};

use crate::input::input_manager::Action::*;
use crate::input::input_manager::*;
use crate::object::creature::*;
use crate::player::player::Player;

fn main() {
    let cb = ContextBuilder::new("dont_look_back", "Team 14");
    let (ctx, event_loop) = cb.build().unwrap();
    let state = Game {
        input_manager: InputManager::new(&ctx),
        player: Player::new(),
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
    x_offset: XGame,
}

struct Game {
    input_manager: InputManager,
    player: Player,
    //pub tile_map:TileMap,
    //pub pixel_map:PixelMap,
    //pub world:World, //specific gravity, background
    //pub creatures:Vec<Creature>
}

impl Game {
    pub fn new(ctx: &Context) -> Self {
        Game {
            input_manager: InputManager::new(ctx),
            player: Player::new(),
        }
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

    fn update(&mut self, ctx: &mut Context) -> Result<(), GameError> {
        
        let (_window_width, window_height) = ctx.gfx.drawable_size();
        

        self.player.update(window_height, &self.input_manager);


        //has to stand at the end of update
        self.input_manager.end_update();
        Ok(())
    }

    fn draw(&mut self, ctx: &mut Context) -> Result<(), GameError> {
        let mut canvas: Canvas =
            graphics::Canvas::from_frame(ctx, graphics::Color::from([1.0, 0.5, 1.0, 1.0]));
        self.player.draw(ctx, &mut canvas);
        canvas.finish(ctx)
    }
}

struct Image {} //some image type
struct ImageSize {}
