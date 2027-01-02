use ggez::Context;

use crate::{Game, game::gamestate::GameState};

#[derive(Clone)]
pub enum BtnAction {
    StartGame,
    FinishLevel,
    PauseGame,
    ResumeGame,
    RestartLevel,
    NextLevel,
    BackToMainMenu,
    QuitGame,
    MuteUnmuteAudio,
}

impl Game {
    pub fn handle_menu_action(&mut self, ctx: &mut Context, action: BtnAction) {
        match action {
            BtnAction::StartGame => {
                self.gamestate = GameState::Playing;
            }

            BtnAction::FinishLevel => {
                self.gamestate = GameState::WonLevel;
            }

            BtnAction::PauseGame => {
                self.gamestate = GameState::GamePaused;
            }

            BtnAction::ResumeGame => {
                self.gamestate = GameState::Playing;
            }

            BtnAction::RestartLevel => {
                //unimplemented!
                //self.restart_level();
                self.gamestate = GameState::Playing;
            }

            BtnAction::NextLevel => {
                //unimplemented!
                //self.load_next_level();
                self.gamestate = GameState::Playing;
            }

            BtnAction::BackToMainMenu => {
                self.gamestate = GameState::MainMenu;
            }

            BtnAction::MuteUnmuteAudio => {}

            BtnAction::QuitGame => {
                ctx.request_quit();
            }
        }
    }
}
