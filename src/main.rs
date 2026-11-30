mod game;
mod input;

use crate::input::input_manager::{
    Action::{Crouch, Jump, Left, LookBack, Pause, Right, Shoot}, InputManager,
};

use ggez::{
    Context, ContextBuilder, GameResult,
    event::{self, EventHandler},
    graphics::{self, Color},
    input::keyboard::KeyInput,
    winit::keyboard::PhysicalKey,
};


struct Game {
    input_manager: InputManager,
}

pub fn main() -> GameResult {

    //are we gonna change ctx in the future?
    let (mut ctx, event_loop) = ContextBuilder::new("Don't look back, tRust", "Gruppe 14").build()?;

    let game = Game {
        input_manager: InputManager::new(&ctx),
    };

    event::run(ctx, event_loop, game)
}


//a trait describes the behavior of a data type hihi
impl EventHandler for Game {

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

    //Turn off VSync or do some stuff with mailboxing for faster rendering

    //game logic
    fn update(&mut self, _ctx: &mut Context) -> Result<(), ggez::GameError> {
        
        //this will be put into a whole function not in main
        if self.input_manager.is_just_pressed(Jump) {
            println!("JUMP");
        }
        if self.input_manager.is_down(Left) {
            println!("LEFT")
        }
        if self.input_manager.is_down(Right) {
            println!("RIGHT")
        }
        if self.input_manager.is_just_pressed(Crouch) {
            println!("CROUCH")
        }
        if self.input_manager.is_just_pressed(Shoot) {
            println!("SHOOT")
        }
        if self.input_manager.is_just_pressed(LookBack) {
            println!("LOOKBACK")
        }
         if self.input_manager.is_just_pressed(Pause) {
            println!("PAUSE")
        }


        self.input_manager.end_update();
        Ok(())
    }

    //rendering
    fn draw(&mut self, ctx: &mut Context) -> Result<(), ggez::GameError> {
        let canvas = graphics::Canvas::from_frame(ctx, Color::MAGENTA);
        canvas.finish(ctx)?;
        Ok(())
    }
}