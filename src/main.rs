mod entity;
mod game;
mod input;
mod menu;
mod render;

use ggez::{Context, ContextBuilder, GameResult, conf};
use ggez::{event, graphics, input::keyboard::KeyInput, winit::keyboard::PhysicalKey};

use crate::game::gamestate::GameState::{self, *};
use crate::game::level::{DEFAULT_GRAVITY, Level};
use crate::game::map::coordinate_system::print_maps;
use crate::game::map::position::{Position, XGame};
use crate::game::map::spawn_end_point::PositionSpawnEnd;
use crate::game::map::tile_map::read_file_to_tile_map;
use crate::input::input_manager::InputManager;
use crate::render::render::Render;

fn main() -> GameResult {
    print_maps("assets_maps/test_map.json");
    let cb = ContextBuilder::new("dont_look_back", "Team 14")
        .window_setup(conf::WindowSetup::default().title("Don't Look Back"))
        .window_mode(
            conf::WindowMode::default()
                .dimensions(1280.0, 720.0)
                .resizable(true),
        );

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
    gamestate: GameState,
    current_level: Level,
    render: Render,
}

#[allow(unused_variables)]
impl Game {
    pub fn new(ctx: &Context) -> GameResult<Self> {
        Ok(Game {
            input_manager: InputManager::new("input/key_bindings.ron"),
            gamestate: Playing,
            current_level: Level::new(
                read_file_to_tile_map("assets_maps/test_map.json")
                    .map_err(|e| ggez::GameError::ResourceLoadError(e.to_string()))?,
                DEFAULT_GRAVITY,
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
    fn update(&mut self, ctx: &mut Context) -> GameResult {
        match self.gamestate {
            GameState::MainMenu => {
                self.update_main_menu(ctx)?;
            }

            GameState::Playing => {
                self.update_current_level(ctx)?;
            }

            GameState::GamePaused => {
                self.update_game_paused(ctx)?;
            }

            GameState::GameOver => {
                self.update_game_over(ctx)?;
            }

            GameState::WonLevel => {
                self.update_won_level(ctx)?;
            }

            GameState::CutScene => {
                // Cutscene update
            }
        }

        Ok(())
    }

    fn draw(&mut self, ctx: &mut Context) -> GameResult {
        let mut canvas = graphics::Canvas::from_frame(ctx, graphics::Color::BLACK);

        match self.gamestate {
            GameState::MainMenu => {
                self.draw_main_menu(ctx, &mut canvas)?;
            }

            GameState::Playing => {
                self.draw_current_level(ctx, &mut canvas)?;
            }

            GameState::GamePaused => {
                self.draw_current_level(ctx, &mut canvas)?;
                self.draw_game_paused(ctx, &mut canvas)?;
            }

            GameState::GameOver => {
                self.draw_game_over(ctx, &mut canvas)?;
            }

            GameState::WonLevel => {
                self.draw_won_level(ctx, &mut canvas)?;
            }

            GameState::CutScene => {
                // Cutscene drawing
            }
        }
        canvas.finish(ctx)
    }
}
