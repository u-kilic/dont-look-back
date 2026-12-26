use ggez::input::mouse::MouseButton;
use ggez::{Context, GameResult, graphics::Canvas};

use crate::menu::action::BtnAction;
use crate::menu::menu_elements::RelativeRect;
use crate::menu::menu_handler::MenuManager;

use super::{button::Button, text::MenuText};

pub struct Menu {
    pub texts: Vec<MenuText>,
    pub buttons: Vec<Button>,

    mouse_was_down: bool,
}

impl Menu {
    pub fn new() -> Self {
        Self {
            texts: Vec::new(),
            buttons: Vec::new(),
            mouse_was_down: false,
        }
    }

    pub fn add_text(&mut self, text: MenuText) {
        self.texts.push(text);
    }

    pub fn add_button(&mut self, button: Button) {
        self.buttons.push(button);
    }

    // Handles all button interactions
    pub fn update(&mut self, ctx: &Context) -> Option<BtnAction> {
        let mouse_down = ctx.mouse.button_pressed(MouseButton::Left);

        // Detect only the initial click.
        let just_pressed = mouse_down && !self.mouse_was_down;

        self.mouse_was_down = mouse_down;

        // Update hover states.
        for button in &mut self.buttons {
            button.update(ctx);
        }

        // Check for button clicks.
        if just_pressed {
            for button in &self.buttons {
                if let Some(action) = button.click() {
                    return Some(action);
                }
            }
        }

        None
    }

    // Renders all menu elements
    pub fn draw(&self, ctx: &mut Context, canvas: &mut Canvas) -> GameResult {
        for text in &self.texts {
            text.draw(ctx, canvas)?;
        }

        for button in &self.buttons {
            button.draw(ctx, canvas)?;
        }

        Ok(())
    }
}

pub fn create_menus() -> MenuManager {
    let mut menus = MenuManager::new();

    // MAIN MENU

    menus.main_menu.add_text(MenuText::new(
        "WELCOME TO YOUR JOURNEY THROUGH THE UNDERWORLD",
        RelativeRect::center(0.5, 0.2, 0.5, 0.1),
    ));

    menus.main_menu.add_button(Button::new(
        "Show the way",
        RelativeRect::center(0.5, 0.5, 0.3, 0.1),
        BtnAction::StartGame,
    ));

    menus.main_menu.add_button(Button::new(
        "[ESC] Leave Euridice",
        RelativeRect::center(0.5, 0.65, 0.3, 0.1),
        BtnAction::QuitGame,
    ));

    // PAUSE MENU

    menus.pause_menu.add_text(MenuText::new(
        "Fancy a break by the river Lethe?",
        RelativeRect::center(0.5, 0.25, 0.5, 0.1),
    ));

    menus.pause_menu.add_text(MenuText::new(
        "PAUSED",
        RelativeRect::center(0.35, 0.25, 0.2, 0.1),
    ));

    menus.pause_menu.add_button(Button::new(
        "Continue journey",
        RelativeRect::center(0.5, 0.5, 0.3, 0.1),
        BtnAction::ResumeGame,
    ));

    menus.pause_menu.add_button(Button::new(
        "[ESC] Main Menu",
        RelativeRect::center(0.5, 0.65, 0.3, 0.1),
        BtnAction::BackToMainMenu,
    ));

    // WON MENU

    menus.won_menu.add_text(MenuText::new(
        "GODLY CHALLANGE COMPLETED!",
        RelativeRect::center(0.5, 0.25, 0.6, 0.1),
    ));

    menus.won_menu.add_button(Button::new(
        "Next Challenge",
        RelativeRect::center(0.5, 0.5, 0.3, 0.1),
        BtnAction::NextLevel,
    ));

    menus.won_menu.add_button(Button::new(
        "[ESC] Main Menu",
        RelativeRect::center(0.5, 0.65, 0.3, 0.1),
        BtnAction::BackToMainMenu,
    ));

    // GAME OVER MENU

    menus.game_over_menu.add_text(MenuText::new(
        "GAME OVER, LITTLE SONGBIRD!",
        RelativeRect::center(0.5, 0.25, 0.5, 0.1),
    ));

    menus.game_over_menu.add_button(Button::new(
        "Retry",
        RelativeRect::center(0.5, 0.5, 0.3, 0.1),
        BtnAction::RestartLevel,
    ));

    menus.game_over_menu.add_button(Button::new(
        "[ESC] Main Menu",
        RelativeRect::center(0.5, 0.65, 0.3, 0.1),
        BtnAction::BackToMainMenu,
    ));

    menus
}
