mod entity;
mod game;
mod input;
mod menu;
mod render;
mod sprites;

use std::slice::from_mut;

use ggez::*;
use ggez::{
    event::{self},
    graphics::{self, Canvas},
    input::keyboard::KeyInput,
    winit::keyboard::PhysicalKey,
};

use crate::entity::collision::{CollisionData, CollisionType};
use crate::entity::item::Item;
use crate::entity::player::Player;
use crate::game::gamestate::GameState::{self, *};
use crate::game::level::Level;
use crate::game::map::coordinate_system::print_maps;
use crate::game::map::position::XGame;
use crate::game::user_info::UserInfo;
use crate::input::input_manager::*;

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
    gamestate: GameState,
    current_level: Option<Level>,
    user_info: UserInfo,
}

impl Game {
    pub fn new(ctx: &Context) -> GameResult<Self> {
        let _ = ctx;
        Ok(Game {
            input_manager: InputManager::new("input/key_bindings.ron"),
            gamestate: Playing,
            current_level: None,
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
    fn update(&mut self, ctx: &mut Context) -> Result<(), GameError> {
        if self.gamestate == Playing {
            let level: &mut Level = self.current_level.as_mut().expect("Level missing");
            let player_ref: &mut [Player] = from_mut(&mut level.player); // me when I get transformed into a slice of myself

            //movement goes here
        }

        //has to stand at the end of update
        self.input_manager.end_update();
        Ok(())
    }

    fn draw(&mut self, ctx: &mut Context) -> Result<(), GameError> {
        let level = self.current_level.as_mut().expect("Level missing");
        let _ = level;
        match self.gamestate {
            Playing => {
                let mut canvas: Canvas =
                    graphics::Canvas::from_frame(ctx, graphics::Color::from([1.0, 0.5, 1.0, 1.0]));
                // tiles first (bottom layer), then the player on top
                // self.render.draw(&mut canvas, &self.current_level.tile_map);
                let a = self.current_level.as_mut().unwrap();
                let _ = a.player.draw(ctx, &mut canvas);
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
