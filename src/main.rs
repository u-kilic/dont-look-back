mod entity;
mod game;
mod input;
mod menu;
mod render;
mod sprites;

use ggez::*;
use ggez::{
    event::{self},
    graphics::{self, Canvas},
    input::keyboard::KeyInput,
    winit::keyboard::PhysicalKey,
};

use crate::game::gamestate::GameState::{self, *};
use crate::game::level::TestLevel;
use crate::game::map::coordinate_system::print_maps;
use crate::game::map::position::{Position, XGame};
use crate::game::map::spawn_end_point::PositionSpawnEnd;
use crate::input::input_manager::*;
use crate::render::render::Render;

fn main() -> GameResult {
    print_maps("assets_maps/test_map.json");
    let cb = ContextBuilder::new("dont_look_back", "Team 14");
    let (ctx, event_loop) = cb.build()?;
    let state = Game::new(&ctx)?;
    event::run(ctx, event_loop, state)
}

#[allow(dead_code)]
struct Camera {
    // will camera be only sidescrolling? can it move up/down?
    // it should probably be based on GamePixels in terms of x/y
    x_offset: XGame,
}

struct Game {
    input_manager: InputManager,
    current_level: TestLevel,
    gamestate: GameState,
    #[allow(dead_code)] // for now, until the level has a tile map
    render: Render,
}

impl Game {
    pub fn new(ctx: &Context) -> GameResult<Self> {
        Ok(Game {
            input_manager: InputManager::new("input/key_bindings.ron"),
            gamestate: Playing,
            current_level: TestLevel::new(
                1.0,
                PositionSpawnEnd {
                    spawn_point: Position::new(100.0, 50.0),
                    finish_line: 500.0,
                },
            ),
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
        let (window_width, window_height) = ctx.gfx.drawable_size();

        self.current_level
            .player
            .update(window_height, window_width, &self.input_manager);

        //has to stand at the end of update
        self.input_manager.end_update();

        if self
            .current_level
            .spawn_end_point
            .reached_finish_line(self.current_level.player.position())
        {
            self.gamestate = WonLevel;
        }

        Ok(())
    }

    fn draw(&mut self, ctx: &mut Context) -> Result<(), GameError> {
        match self.gamestate {
            Playing => {
                let mut canvas: Canvas =
                    graphics::Canvas::from_frame(ctx, graphics::Color::from([1.0, 0.5, 1.0, 1.0]));
                // tiles first (bottom layer), then the player on top
                // self.render.draw(&mut canvas, &self.current_level.tile_map);
                let _ = self.current_level.player.draw(ctx, &mut canvas);
                canvas.finish(ctx)
            }
            _ => {
                let canvas: Canvas = graphics::Canvas::from_frame(
                    ctx,
                    graphics::Color::from([0.722, 0.922, 0.722, 1.0]),
                );
                canvas.finish(ctx)
            }
        }
    }
}
