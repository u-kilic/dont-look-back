mod input;
mod menu;
mod object;
mod player;
mod sprites;

use ggez::*;
use ggez::{
    event::{self},
    graphics::{self, Canvas},
    input::keyboard::KeyInput,
    winit::keyboard::PhysicalKey,
};

use crate::input::input_manager::*;
use crate::player::player::Player;

fn main() {
    let cb = ContextBuilder::new("dont_look_back", "Team 14");
    let (ctx, event_loop) = cb.build().unwrap();
    let state = Game {
        input_manager: InputManager::new("path"),
        player: Player::new(),
    };
    let _ = event::run(ctx, event_loop, state);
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
    input_manager: InputManager,
    player: Player,
    //pub tile_map:TileMap,
    //pub pixel_map:PixelMap,
    //pub world:World, //specific gravity, background
    //pub creatures:Vec<Creature>
}

impl Game {
    pub fn new() -> Self {
        Game {
            //define this as a constant later?
            //rather not as a constant because it shouldnt be accessed by everybody
            //rather make it json
            input_manager: InputManager::new("input/key_bindings.ron"),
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
        let (window_width, window_height) = ctx.gfx.drawable_size();

        self.player.update(window_height, window_width, &self.input_manager);

        //has to stand at the end of update
        self.input_manager.end_update();
        Ok(())
    }

    fn draw(&mut self, ctx: &mut Context) -> Result<(), GameError> {
        let mut canvas: Canvas =
            graphics::Canvas::from_frame(ctx, graphics::Color::from([1.0, 0.5, 1.0, 1.0]));
        let _ = self.player.draw(ctx, &mut canvas);
        canvas.finish(ctx)
    }
}

struct Image {} //some image type
struct ImageSize {}
