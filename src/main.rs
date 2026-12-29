mod entity;
mod game;
mod input;
mod menu;
mod render;

use std::slice::from_mut;

use ggez::*;
use ggez::{
    event::{self},
    graphics::{self, Canvas},
    input::keyboard::KeyInput,
    winit::keyboard::PhysicalKey,
};
use ggez::conf::{FullscreenType, WindowMode};
use ggez::{Context, ContextBuilder, GameResult, conf};

use crate::entity::collision::{CollisionData, CollisionType};
use crate::entity::hitbox::Hitbox;
use crate::entity::item::Item;
use crate::entity::player::Player;
use crate::game::gamestate::GameState::{self, *};
use crate::game::level::Level;
use crate::game::map::position::XGame;
use crate::game::user_info::UserInfo;
use crate::input::input_manager::*;
use crate::game::level::{DEFAULT_GRAVITY};
use crate::game::map::position::{Position};
use crate::game::map::spawn_end_point::PositionSpawnEnd;
use crate::game::map::tile_map::{print_maps, read_file_to_tile_map};
use crate::input::input_manager::InputManager;
use crate::menu::menu_definition::create_menus;
use crate::menu::menu_elements::COL_BG_MENU;
use crate::menu::menu_handler::MenuManager;
use crate::render::render::Render;

fn main() -> GameResult {
    print_maps("assets_maps/test_map.json");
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
        });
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
    current_level: Level,
    render: Render,
    user_info: UserInfo,
}

#[allow(unused_variables)]
impl Game {
    pub fn new(ctx: &Context) -> GameResult<Self> {
        let _ = ctx;
        Ok(Game {
            input_manager: InputManager::new("input/key_bindings.ron"),
            menu: create_menus(),
            gamestate: MainMenu,
            current_level: Level::new(
                read_file_to_tile_map("assets_maps/test_map.json")
                    .map_err(|e| ggez::GameError::ResourceLoadError(e.to_string()))?,
                Vec::new(), DEFAULT_GRAVITY,
                PositionSpawnEnd {
                    spawn_point: Position::new(100.0, 50.0),
                    finish_line: 700.0,
                },
                Hitbox::new(5.0, 5.0, 5.0, 5.0)
            ),
            render: Render::new(ctx)?,
            user_info: UserInfo::new(),
        })
    }

    #[allow(dead_code)]
    pub fn collect_coin_check(&mut self, player_collisions: &Vec<CollisionData>) {
        for c in player_collisions {
            if c.collided_with == CollisionType::ItemC(Item::Coin) {
                self.user_info.add_coin();
            }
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
        self.user_info.add_coin(); // temp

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

            GameState::Playing => {
                self.update_current_level(ctx)?;
                None
            }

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
