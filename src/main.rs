mod entity;
mod game;
mod input;
mod menu;
mod render;

use ggez::conf::{FullscreenType, WindowMode};
use ggez::{Context, ContextBuilder, GameResult, conf};
use ggez::{event, graphics, input::keyboard::KeyInput, winit::keyboard::PhysicalKey};

use crate::entity::player::Player;
use crate::game::gamestate::GameState::{self, *};
use crate::game::level::{Level, read_file_to_level};
use crate::game::map::position::XGame;
use crate::game::map::tile_map::{print_maps};
use crate::input::input_manager::InputManager;
use crate::menu::menu_elements::COL_BG_MENU;
use crate::menu::menu_handler::MenuManager;
use crate::menu::menus_create::create_menus;
use crate::render::render::Render;

fn main() -> GameResult {
    print_maps("assets_levels/level_test.json");
    let cb = ContextBuilder::new("dont_look_back", "Team 14")
        .window_setup(conf::WindowSetup::default().title("Don't Look Back"))
        .window_mode(WindowMode {
            width: 1280.0,
            height: 720.0,
            maximized: false,
            fullscreen_type: FullscreenType::Windowed,
            borderless: false,
            min_width: 1280.0,
            max_width: 3840.0,
            min_height: 720.0,
            max_height: 2160.0,
            resizable: true,
            visible: true,
            transparent: false,
            resize_on_scale_factor_change: false,
            logical_size: None,
        })
        .add_resource_path("./assets");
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
    menu: MenuManager,
    gamestate: GameState,
    player: Player,
    pub current_level: Level,
    render: Render,
}

#[allow(unused_variables)]
impl Game {
    pub fn new(ctx: &Context) -> GameResult<Self> {
        let current_level = 
            read_file_to_level("assets_levels/level_test.json")
                .map_err(|e| ggez::GameError::ResourceLoadError(e.to_string()))?;

        let player = Player::spawn_new(
            current_level.spawn_end_point.spawn_point,
            current_level.gravity,
        );

        Ok(Game {
            input_manager: InputManager::new("input/key_bindings.ron"),
            menu: create_menus(ctx),
            gamestate: MainMenu,
            current_level,
            player,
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
        let action = match self.gamestate {
            GameState::MainMenu => self.menu.update_main_menu(ctx),

            GameState::Playing => self.update_current_level(ctx)?,

            GameState::GamePaused => self.menu.update_pause_menu(ctx),

            GameState::GameOver => self.menu.update_game_over_menu(ctx),

            GameState::WonLevel => self.menu.update_won_menu(ctx),

            GameState::CutScene => {
                // Cutscene update
                None
            }
        };
        if let Some(action) = action {
            self.handle_menu_action(ctx, action);
        }

        Ok(())
    }

    fn draw(&mut self, ctx: &mut Context) -> GameResult {
        let mut canvas = graphics::Canvas::from_frame(ctx, COL_BG_MENU);

        match self.gamestate {
            GameState::MainMenu => {
                self.menu.draw_main_menu(ctx, &mut canvas)?;
            }

            GameState::Playing => {
                self.draw_current_level(ctx, &mut canvas)?;
            }

            GameState::GamePaused => {
                self.draw_current_level(ctx, &mut canvas)?;
                self.menu.draw_pause_menu(ctx, &mut canvas)?;
            }

            GameState::GameOver => {
                self.menu.draw_game_over_menu(ctx, &mut canvas)?;
            }

            GameState::WonLevel => {
                self.menu.draw_won_menu(ctx, &mut canvas)?;
            }

            GameState::CutScene => {
                // Cutscene drawing
            }
        }
        canvas.finish(ctx)
    }
}
