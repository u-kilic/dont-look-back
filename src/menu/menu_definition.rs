use ggez::graphics::{Color, DrawMode, DrawParam, Mesh, Rect};
use ggez::input::mouse::MouseButton;

use ggez::input::keyboard::Key;
use ggez::winit::keyboard::NamedKey;

use ggez::{Context, GameResult, graphics::Canvas};

use crate::menu::action::BtnAction;
use crate::menu::menu_elements::{
    COL_BG_MENU, COL_BG_MENU_GAME_OVER, COL_BG_MENU_PAUSE, COL_TITEL_GREYISH, COL_TITEL_REDISH,
    RelativeRect,
};
use crate::menu::menu_handler::MenuManager;
use crate::menu::text::{SIZE_SUB_SUB_TITLE, SIZE_SUB_TITLE, SIZE_TEXT, SIZE_TITLE};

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

    pub fn iterate_buttons_to_key_bindings(&mut self) {
        let bindings: Vec<(Key, BtnAction)> = self
            .buttons
            .iter()
            .map(|btn| (btn.associated_key.clone(), btn.action.clone()))
            .collect();

        self.key_bindings.extend(bindings);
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

        // Detect only the initial click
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

pub fn create_menus(ctx: &Context) -> MenuManager {
    let mut menus = MenuManager::new();

    menus.pause_menu.set_bg_color(COL_BG_MENU_PAUSE);
    menus.main_menu.set_bg_color(COL_BG_MENU);
    menus.won_menu.set_bg_color(COL_BG_MENU);
    menus.game_over_menu.set_bg_color(COL_BG_MENU_GAME_OVER);

    // MAIN MENU

    menus.main_menu.add_text(MenuText::new_col_scale(
        "A TRust Game",
        RelativeRect::center(0.5, 0.2, 0.7, 0.2),
        COL_TITEL_REDISH,
        SIZE_SUB_SUB_TITLE,
    ));

    // menus.main_menu.add_text(MenuText::new_col_scale(
    //     "________________",
    //     RelativeRect::center(0.5, 0.16, 0.7, 0.2).translate(ctx, -0.005, 0.005),
    //     COL_TITEL_GREYISH,
    //     SIZE_TITLE,
    // ));

    // menus.main_menu.add_text(MenuText::new_col_scale(
    //     "________________",
    //     RelativeRect::center(0.5, 0.16, 0.7, 0.2),
    //     COL_TITEL_REDISH,
    //     SIZE_TITLE,
    // ));

    menus.main_menu.add_text(MenuText::new_col_scale(
        "Don't look back!",
        RelativeRect::center(0.5, 0.3, 0.7, 0.2).translate(ctx, -0.005, 0.005),
        COL_TITEL_GREYISH,
        SIZE_TITLE,
    ));

    menus.main_menu.add_text(MenuText::new_col_scale(
        "Don't look back!",
        RelativeRect::center(0.5, 0.3, 0.7, 0.2),
        COL_TITEL_REDISH,
        SIZE_TITLE,
    ));

    // menus.main_menu.add_text(MenuText::new_col_scale(
    //     "________________",
    //     RelativeRect::center(0.5, 0.33, 0.7, 0.2).translate(ctx, -0.005, 0.005),
    //     COL_TITEL_GREYISH,
    //     SIZE_TITLE,
    // ));

    // menus.main_menu.add_text(MenuText::new_col_scale(
    //     "________________",
    //     RelativeRect::center(0.5, 0.33, 0.7, 0.2),
    //     COL_TITEL_REDISH,
    //     SIZE_TITLE,
    // ));

    menus.main_menu.add_text(MenuText::new(
        "Welcome to your journey through the underworld...",
        RelativeRect::center(0.5, 0.5, 0.5, 0.1),
    ));

    menus.main_menu.add_button(Button::new(
        "[1] Show the way",
        RelativeRect::center(0.5, 0.6, 0.3, 0.1),
        BtnAction::StartGame,
        Key::Character("1".into()),
    ));

    menus.main_menu.add_button(Button::new(
        "[2] Close/open heart to music",
        RelativeRect::center(0.5, 0.73, 0.3, 0.1),
        BtnAction::MuteUnmuteAudio,
        Key::Character("2".into()),
    ));

    menus.main_menu.add_button(Button::new(
        "[ESC] Leave Euridice",
        RelativeRect::center(0.5, 0.86, 0.3, 0.1),
        BtnAction::QuitGame,
        Key::Named(NamedKey::Escape),
    ));

    // PAUSE MENU

    menus.pause_menu.add_text(MenuText::new_col_scale(
        "PAUSED",
        RelativeRect::center(0.5, 0.2, 0.2, 0.1),
        COL_TITEL_GREYISH,
        SIZE_TITLE,
    ));

    menus.pause_menu.add_text(MenuText::new_col_scale(
        "Fancy a break by the river Lethe?",
        RelativeRect::center(0.5, 0.3, 0.5, 0.1),
        COL_TITEL_REDISH,
        SIZE_SUB_SUB_TITLE,
    ));

    menus.pause_menu.add_button(Button::new(
        "[1} Continue journey",
        RelativeRect::center(0.5, 0.5, 0.3, 0.1),
        BtnAction::ResumeGame,
        Key::Character("1".into()),
    ));

    menus.pause_menu.add_button(Button::new(
        "[2] Close/open heart to music",
        RelativeRect::center(0.5, 0.65, 0.3, 0.1),
        BtnAction::MuteUnmuteAudio,
        Key::Character("2".into()),
    ));

    menus.pause_menu.add_button(Button::new(
        "[ESC] Main Menu",
        RelativeRect::center(0.5, 0.8, 0.3, 0.1),
        BtnAction::BackToMainMenu,
        Key::Named(NamedKey::Escape),
    ));

    // WON MENU

    menus.won_menu.add_text(MenuText::new_col_scale(
        "GODLY CHALLENGE COMPLETED!",
        RelativeRect::center(0.5, 0.35, 0.6, 0.1),
        COL_TITEL_GREYISH,
        SIZE_SUB_TITLE,
    ));

    menus.won_menu.add_text(MenuText::new_col_scale(
        "Congratulations, heros!",
        RelativeRect::center(0.5, 0.45, 0.6, 0.1),
        COL_TITEL_REDISH,
        SIZE_SUB_SUB_TITLE,
    ));

    menus.won_menu.add_button(Button::new(
        "[1] Next Challenge",
        RelativeRect::center(0.5, 0.62, 0.3, 0.1),
        BtnAction::NextLevel,
        Key::Character("1".into()),
    ));

    menus.won_menu.add_button(Button::new(
        "[ESC] Main Menu",
        RelativeRect::center(0.5, 0.75, 0.3, 0.1),
        BtnAction::BackToMainMenu,
        Key::Named(NamedKey::Escape),
    ));

    // GAME OVER MENU

    menus.game_over_menu.add_text(MenuText::new_col_scale(
        "GAME OVER!",
        RelativeRect::center(0.5, 0.2, 0.5, 0.1),
        COL_TITEL_GREYISH,
        SIZE_TITLE,
    ));

    menus.game_over_menu.add_text(MenuText::new_col_scale(
        "For this is the path to paradise and likewise the road to ruin.",
        RelativeRect::center(0.5, 0.28, 0.5, 0.1),
        COL_TITEL_GREYISH,
        SIZE_TEXT,
    ));

    menus.game_over_menu.add_button(Button::new(
        "[1] Retry",
        RelativeRect::center(0.5, 0.45, 0.3, 0.1),
        BtnAction::RestartLevel,
        Key::Character("1".into()),
    ));

    menus.game_over_menu.add_button(Button::new(
        "[ESC] Main Menu",
        RelativeRect::center(0.5, 0.58, 0.3, 0.1),
        BtnAction::BackToMainMenu,
        Key::Named(NamedKey::Escape),
    ));

    menus.game_over_menu.add_text(MenuText::new_col_scale(
        "Maybe next time, little songbird!",
        RelativeRect::center(0.5, 0.8, 0.5, 0.1),
        COL_TITEL_REDISH,
        SIZE_SUB_SUB_TITLE,
    ));

    menus.main_menu.iterate_buttons_to_key_bindings();
    menus.pause_menu.iterate_buttons_to_key_bindings();
    menus.won_menu.iterate_buttons_to_key_bindings();
    menus.game_over_menu.iterate_buttons_to_key_bindings();

    menus
}
