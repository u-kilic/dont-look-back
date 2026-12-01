mod game;
mod render;

use ggez::conf::{WindowMode, WindowSetup};
use ggez::event::{self, EventHandler};
use ggez::{Context, ContextBuilder, GameResult};


use render::render::{Render, Player};



struct AppTest {
    render: Render,
    player: Player,
}


impl EventHandler for AppTest {
    fn update(&mut self, _ctx: &mut Context) -> GameResult {
        self.player.coordinates[0]+=5.0 ;




        Ok(())
    }
 
    fn draw(&mut self, ctx: &mut Context) -> GameResult {
        self.render.draw(ctx, &self.player)
    }
}

fn main() -> GameResult {
    let (ctx, event_loop) = ContextBuilder::new("dontlookback", "Team14")
        .window_setup(WindowSetup::default().title("dontlookback").vsync(true))
        .window_mode(WindowMode::default().dimensions(1600.0, 900.0))
        .build()?;
 


    let app = AppTest {
        render : Render::new(),
        player : Player {
            coordinates: [400.0, 300.0],
        },
    };
 
    event::run(ctx, event_loop, app)
}




 

