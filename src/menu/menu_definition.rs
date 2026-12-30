use ggez::graphics::{Color, DrawMode, DrawParam, Mesh, Rect};
use ggez::input::mouse::MouseButton;

use ggez::input::keyboard::Key;
use ggez::winit::keyboard::NamedKey;

use ggez::{Context, GameResult, graphics::Canvas};

use crate::menu::action::BtnAction;
use crate::menu::menu_elements::{
    COL_BG_MENU, COL_BG_MENU_GAME_OVER, COL_BG_MENU_PAUSE, COL_TITEL_REDISH, RelativeRect,
};
use crate::menu::menu_handler::MenuManager;

use super::{button::Button, text::MenuText};

pub struct Menu {
    pub texts: Vec<MenuText>,
    pub buttons: Vec<Button>,

    mouse_was_down: bool,

    key_bindings: Vec<(Key, BtnAction)>,

    bg_color: Color,
}

impl Menu {
    pub fn new() -> Self {
        Self {
            texts: Vec::new(),
            buttons: Vec::new(),
            mouse_was_down: false,
            key_bindings: Vec::new(),
            bg_color: Color::BLACK,
        }
    }

    pub fn bind_key(&mut self, key: Key, action: BtnAction) {
        self.key_bindings.push((key, action));
    }

    pub fn set_bg_color(&mut self, new_color: Color) {
        self.bg_color = new_color;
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

        // Mouse Input: Check for button clicks
        if just_pressed {
            for button in &self.buttons {
                if let Some(action) = button.click() {
                    return Some(action);
                }
            }
        }

        // Keyboard input
        for (key, action) in &self.key_bindings {
            if ctx.keyboard.is_logical_key_just_pressed(key) {
                return Some(action.clone());
            }
        }

        None
    }

    // Renders all menu elements
    pub fn draw(&self, ctx: &mut Context, canvas: &mut Canvas) -> GameResult {
        let (window_width, window_height) = ctx.gfx.drawable_size();
        let screen_rect = Rect::new(0.0, 0.0, window_width, window_height);

        // Button background
        let background = Mesh::new_rectangle(ctx, DrawMode::fill(), screen_rect, self.bg_color)?;

        canvas.draw(&background, DrawParam::default());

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

    menus
        .main_menu
        .bind_key(Key::Character("1".into()), BtnAction::StartGame);
    menus
        .main_menu
        .bind_key(Key::Character("2".into()), BtnAction::MuteUnmuteAudio);
    menus
        .main_menu
        .bind_key(Key::Named(NamedKey::Escape), BtnAction::QuitGame);

    menus
        .won_menu
        .bind_key(Key::Character("1".into()), BtnAction::NextLevel);
    menus
        .won_menu
        .bind_key(Key::Named(NamedKey::Escape), BtnAction::BackToMainMenu);

    menus
        .pause_menu
        .bind_key(Key::Character("1".into()), BtnAction::ResumeGame);
    menus
        .pause_menu
        .bind_key(Key::Character("2".into()), BtnAction::MuteUnmuteAudio);
    menus
        .pause_menu
        .bind_key(Key::Named(NamedKey::Escape), BtnAction::BackToMainMenu);

    menus
        .game_over_menu
        .bind_key(Key::Character("1".into()), BtnAction::RestartLevel);
    menus
        .game_over_menu
        .bind_key(Key::Named(NamedKey::Escape), BtnAction::BackToMainMenu);

    menus.pause_menu.set_bg_color(COL_BG_MENU_PAUSE);
    menus.main_menu.set_bg_color(COL_BG_MENU);
    menus.won_menu.set_bg_color(COL_BG_MENU);
    menus.game_over_menu.set_bg_color(COL_BG_MENU_GAME_OVER);

    // MAIN MENU

    menus.main_menu.add_text(MenuText::new_with_col(
        "Don't look back! TRust!",
        RelativeRect::center(0.5, 0.2, 0.7, 0.2),
        COL_TITEL_REDISH,
    ));

    menus.main_menu.add_text(MenuText::new(
        "WELCOME TO YOUR JOURNEY THROUGH THE UNDERWORLD",
        RelativeRect::center(0.5, 0.4, 0.5, 0.1),
    ));

    menus.main_menu.add_button(Button::new(
        "[1] Show the way",
        RelativeRect::center(0.5, 0.55, 0.3, 0.1),
        BtnAction::StartGame,
    ));

    menus.main_menu.add_button(Button::new(
        "[2] Close/open heart to music",
        RelativeRect::center(0.5, 0.7, 0.3, 0.1),
        BtnAction::MuteUnmuteAudio,
    ));

    menus.main_menu.add_button(Button::new(
        "[ESC] Leave Euridice",
        RelativeRect::center(0.5, 0.85, 0.3, 0.1),
        BtnAction::QuitGame,
    ));

    // PAUSE MENU

    menus.pause_menu.add_text(MenuText::new(
        "Fancy a break by the river Lethe?",
        RelativeRect::center(0.5, 0.25, 0.5, 0.1),
    ));

    menus.pause_menu.add_text(MenuText::new(
        "PAUSED",
        RelativeRect::center(0.5, 0.15, 0.2, 0.1),
    ));

    menus.pause_menu.add_button(Button::new(
        "[1} Continue journey",
        RelativeRect::center(0.5, 0.45, 0.3, 0.1),
        BtnAction::ResumeGame,
    ));

    menus.pause_menu.add_button(Button::new(
        "[2] Close/open heart to music",
        RelativeRect::center(0.5, 0.6, 0.3, 0.1),
        BtnAction::MuteUnmuteAudio,
    ));

    menus.pause_menu.add_button(Button::new(
        "[ESC] Main Menu",
        RelativeRect::center(0.5, 0.75, 0.3, 0.1),
        BtnAction::BackToMainMenu,
    ));

    // WON MENU

    menus.won_menu.add_text(MenuText::new(
        "GODLY CHALLANGE COMPLETED!",
        RelativeRect::center(0.5, 0.25, 0.6, 0.1),
    ));

    menus.won_menu.add_button(Button::new(
        "[1] Next Challenge",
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
        "[1] Retry",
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
