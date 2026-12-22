use ggez::{Context, GameResult, graphics::Canvas};

use crate::{Game, game::gamestate::GameState};

#[allow(dead_code)]
pub struct Menu {
    was_mouse_down: bool,
}

impl Menu {
    pub fn new() -> Self {
        Self {
            was_mouse_down: false,
        }
    }
}

impl Game {
    /// Updates the main menu and handles user interactions
    pub fn update_main_menu(&mut self, ctx: &mut Context) -> GameResult {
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
            self.gamestate = GameState::WonLevel;
        }

        Ok(())
    }

    #[allow(unused_variables)]
    /// Updates the pause menu and handles user interactions
    pub fn update_game_paused(&mut self, cxt: &mut Context) -> GameResult {
        Ok(())
    }

    #[allow(unused_variables)]
    /// Updates the won level screen and handles user interactions
    pub fn update_won_level(&mut self, cxt: &mut Context) -> GameResult {
        Ok(())
    }

    #[allow(unused_variables)]
    /// Updates the game over menu and handles user interactions
    pub fn update_game_over(&mut self, cxt: &mut Context) -> GameResult {
        Ok(())
    }

    #[allow(unused_variables)]
    /// Renders the main menu
    pub fn draw_main_menu(&mut self, cxt: &mut Context, canvas: &mut Canvas) -> GameResult {
        Ok(())
    }

    #[allow(unused_variables)]
    /// Renders the game paused screen
    pub fn draw_game_paused(&mut self, cxt: &mut Context, canvas: &mut Canvas) -> GameResult {
        Ok(())
    }

    #[allow(unused_variables)]
    /// Renders the won level screen
    pub fn draw_won_level(&mut self, cxt: &mut Context, canvas: &mut Canvas) -> GameResult {
        Ok(())
    }

    #[allow(unused_variables)]
    /// Renders the game over screen
    pub fn draw_game_over(&mut self, cxt: &mut Context, canvas: &mut Canvas) -> GameResult {
        Ok(())
    }
}
